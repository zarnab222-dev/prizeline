//! M6a generic primitive regressions.

use super::*;

// --- M6a generic primitives ---------------------------------------------------------

#[test]
fn m7c_sealed_hand_and_common_attachment_commit_before_reveal() {
    for hand in [true, false] {
        let actor = Seat::P0;
        let src = if hand { PickZone::Hand } else { PickZone::Deck };
        let dest = if hand {
            PickDest::RevealInHand
        } else {
            PickDest::AttachAllToOneChosenSlot(BoardFilter::BenchOnly)
        };
        let spec = expansion_spec(vec![Instr::PickFromZone {
            zone_owner: RelSeat::Actor,
            src,
            filter: CardFilter::BasicEnergy,
            min: 0,
            max: 2,
            distinct_elements: false,
            dest,
            reveal_public: true,
        }]);
        let mut start = ready_main_state(&spec, 3);
        let bench = move_def_deck_to_bench(&mut start, &spec, actor, CardDefId(1));
        if hand {
            for _ in 0..2 {
                move_def_deck_to_hand(&mut start, &spec, actor, CardDefId(2));
            }
        }
        run_main_program(&mut start, &spec);
        let mut picked = start.snapshot();
        let choose = Action::ChooseCardDef {
            def_id: CardDefId(2),
        };
        selection_step(&mut picked, &spec, choose);
        selection_step(&mut start, &spec, Action::Done);
        assert_eq!(
            picked.player_view(&spec, Seat::P1),
            start.player_view(&spec, Seat::P1)
        );
        assert_eq!(
            picked.player_view(&spec, actor).group_selection,
            [CardDefId(2)]
        );
        assert!(
            picked.legal_actions(&spec).contains(&choose),
            "hand {hand}: {:?}, {:?}",
            picked.prompt_kind(),
            picked.legal_actions(&spec).as_slice()
        );
        selection_step(&mut picked, &spec, choose);
        if hand {
            assert_eq!(
                picked.player_view(&spec, Seat::P1).opp_revealed_hand,
                [CardDefId(2); 2]
            );
            assert_eq!(picked.piles[hand_pile(actor)].len, 2);
        } else {
            assert_eq!(
                picked.player_view(&spec, Seat::P1).group_selection,
                [CardDefId(2); 2]
            );
            assert_eq!(
                picked.legal_actions(&spec).as_slice(),
                [Action::ChooseSlot { slot: bench as u8 }]
            );
            selection_step(&mut picked, &spec, Action::ChooseSlot { slot: bench as u8 });
            m7c_flip(&mut picked, &spec, ChanceKind::ShuffleDeck, 0);
            assert_eq!(picked.attachments(bench).count(), 2);
        }
        assert_eq!(picked.player_view(&spec, Seat::P1).public_events.len(), 2);
    }
}

#[test]
fn m7c_public_top_slice_benches_for_owner_and_only_reveals_slice() {
    let spec = expansion_spec(vec![Instr::RevealTopToBench {
        seat: RelSeat::Opponent,
        look: 3,
        max: 2,
        filter: CardFilter::BasicCreature { max_hp: None },
    }]);
    let mut st = ready_main_state(&spec, 3);
    let owner = Seat::P1;
    for card in [1, 2, 1].map(|id| take_from_deck(&mut st, &spec, owner, id)) {
        st.push_pile_front(deck_pile(owner), card, Zone::Deck, 0);
    }
    let len = st.piles[deck_pile(owner)].len;
    run_main_program(&mut st, &spec);
    for who in [Seat::P0, Seat::P1] {
        assert_eq!(
            st.player_view(&spec, who).own_revealed,
            [CardDefId(1), CardDefId(1), CardDefId(2)]
        );
        assert!(!st.deck_multiset_known(who));
    }
    selection_step(
        &mut st,
        &spec,
        Action::ChooseCardDef {
            def_id: CardDefId(1),
        },
    );
    selection_step(&mut st, &spec, Action::Done);
    m7c_flip(&mut st, &spec, ChanceKind::ShuffleDeck, 0);
    assert_eq!(st.piles[deck_pile(owner)].len, len - 1);
    assert_eq!(st.bench_count(owner), 1);
    assert_eq!(st.bench_count(owner.opponent()), 0);
}

#[test]
fn m7c_slot_operations_bounce_and_scaled_draw() {
    use crate::bytecode::{SlotAction::*, SlotTarget::OppActive};
    let spec = expansion_spec(vec![
        Instr::SlotOp {
            target: OppActive,
            action: Heal(30),
        },
        Instr::SlotOp {
            target: OppActive,
            action: ClearConditions,
        },
        Instr::SlotOp {
            target: OppActive,
            action: DiscardTool,
        },
        Instr::SlotOp {
            target: OppActive,
            action: DiscardEnergy { special_only: true },
        },
        Instr::DrawUntilScaledHandSize {
            base: 1,
            scale: DamageScale::BoardEnergy {
                seat: RelSeat::Opponent,
                filter: BoardFilter::ActiveOnly,
                element: Some(Element::Fire),
            },
        },
        Instr::BounceSlots {
            seat: RelSeat::Opponent,
            filter: BoardFilter::BenchOnly,
            count: 2,
            all_except_chosen: false,
            to_deck: true,
        },
    ]);
    let mut st = ready_main_state(&spec, 3);
    let owner = Seat::P1;
    let bench = move_def_deck_to_bench(&mut st, &spec, owner, CardDefId(1));
    for id in [2, 4, 5] {
        attach_from_deck(&mut st, &spec, owner, id, 9);
    }
    st.board[9].damage = 60;
    st.board[9].special_conditions = crate::COND_POISONED;
    run_main_program(&mut st, &spec);
    assert_eq!(
        (
            st.board[9].damage,
            st.board[9].special_conditions,
            st.attachments(9).count()
        ),
        (30, 0, 1)
    );
    assert_eq!(st.piles[hand_pile(Seat::P0)].len, 2);
    selection_step(&mut st, &spec, Action::ChooseSlot { slot: bench as u8 });
    m7c_flip(&mut st, &spec, ChanceKind::ShuffleDeck, 0);
    assert_eq!(st.bench_count(owner), 0);
}

#[test]
fn m7c_returning_an_active_promotes_without_a_prize() {
    let actor = Seat::P0;
    let spec = expansion_spec(vec![Instr::BounceSlots {
        seat: RelSeat::Actor,
        filter: BoardFilter::ActiveOnly,
        count: 1,
        all_except_chosen: false,
        to_deck: false,
    }]);
    for replacement in [false, true] {
        let mut st = ready_main_state(&spec, 3);
        if replacement {
            move_def_deck_to_bench(&mut st, &spec, actor, CardDefId(1));
        }
        let prizes = st.piles[prize_pile(actor.opponent())].len;
        run_main_program(&mut st, &spec);
        selection_step(&mut st, &spec, Action::ChooseSlot { slot: 0 });
        assert_eq!(st.piles[prize_pile(actor.opponent())].len, prizes);
        if replacement {
            assert_eq!(st.prompt_kind(), PromptKind::PromoteBenched);
            let option = st.legal_actions(&spec).as_slice()[0];
            selection_step(&mut st, &spec, option);
            assert!(st.board[0].is_occupied());
        } else {
            assert_eq!(
                st.player_view(&spec, actor).outcome,
                Some(MatchOutcome::Winner(actor.opponent()))
            );
        }
    }
}

#[test]
fn m7c_ordered_end_effect_can_read_newly_discarded_card() {
    let spec_prog = Instr::PickFromZone {
        zone_owner: RelSeat::Actor,
        src: PickZone::Discard,
        filter: CardFilter::AnyEnergy,
        min: 0,
        max: 1,
        distinct_elements: false,
        dest: PickDest::ActorHand,
        reveal_public: true,
    };
    let mut spec = expansion_spec(vec![spec_prog]);
    spec.card_defs[4].energy_provision =
        crate::spec::EnergyProvision::EvolutionTripleColorlessEndOfTurnDiscard;
    spec.card_defs[5].trigger = Some(crate::TriggerDef {
        kind: TriggerKind::OnOwnerEndOfTurn,
        optional: false,
        named_group_bit: None,
        program: ProgramId(0),
    });
    let mut start = ready_main_state(&spec, 3);
    for id in [4, 5] {
        attach_from_deck(&mut start, &spec, Seat::P0, id, 0);
    }
    start.board[0].special_conditions = crate::COND_POISONED;
    selection_step(&mut start, &spec, Action::EndTurn);
    assert_eq!(start.prompt_kind(), PromptKind::ChooseEndEffect);
    for discard in [true, false] {
        let mut st = start.snapshot();
        selection_step(
            &mut st,
            &spec,
            Action::ResolveEndEffect {
                slot: 0,
                def_id: CardDefId(if discard { 4 } else { 5 }),
                discard,
            },
        );
        if discard {
            assert_eq!(st.board[0].damage, 0);
            selection_step(
                &mut st,
                &spec,
                Action::ChooseCardDef {
                    def_id: CardDefId(4),
                },
            );
        }
        st.advance(&spec);
        assert_eq!(st.piles[hand_pile(Seat::P0)].len, u8::from(discard));
        assert_eq!(st.board[0].damage, 10);
    }
}

#[test]
fn m7c_movement_and_hand_attachment_triggers_follow_their_subjects() {
    let mut spec = expansion_spec(vec![Instr::SlotOp {
        target: crate::bytecode::SlotTarget::TriggerSubject,
        action: crate::bytecode::SlotAction::Heal(20),
    }]);
    spec.card_defs[0].trigger = Some(crate::TriggerDef {
        kind: TriggerKind::OnOwnerAttachEnergyFromHand,
        optional: false,
        named_group_bit: None,
        program: ProgramId(0),
    });
    let mut st = ready_main_state(&spec, 3);
    let b = move_def_deck_to_bench(&mut st, &spec, Seat::P0, CardDefId(1));
    st.board[b].damage = 50;
    st.board[0].damage = 50;
    move_def_deck_to_hand(&mut st, &spec, Seat::P0, CardDefId(2));
    selection_step(
        &mut st,
        &spec,
        Action::AttachEnergy {
            def_id: CardDefId(2),
            slot: b as u8,
        },
    );
    assert_eq!((st.board[b].damage, st.board[0].damage), (30, 50));
    spec.card_defs[0].trigger.as_mut().unwrap().kind = TriggerKind::OnMoveActiveToBench;
    spec.programs[0].instrs[0] = Instr::SlotOp {
        target: crate::bytecode::SlotTarget::Host,
        action: crate::bytecode::SlotAction::Heal(20),
    };
    st.switch_in_play(&spec, Seat::P0, b);
    st.finish_vm_or_triggers(&spec, VmContext::Main);
    assert_eq!((st.board[0].damage, st.board[b].damage), (30, 30));
    assert!(st.eval_condition(
        &spec,
        Seat::P0,
        Some(0),
        0,
        Condition::HostMovedToActiveThisTurn
    ));
    selection_step(&mut st, &spec, Action::EndTurn);
    assert!(!st.eval_condition(
        &spec,
        Seat::P0,
        Some(0),
        0,
        Condition::HostMovedToActiveThisTurn
    ));
}

#[test]
fn m7c_attachment_triggers_choose_order_within_the_same_event() {
    let mut spec = expansion_spec(vec![Instr::SlotOp {
        target: crate::bytecode::SlotTarget::Host,
        action: crate::bytecode::SlotAction::Heal(20),
    }]);
    for (id, kind) in [
        (0, TriggerKind::OnOwnerAttachEnergyFromHand),
        (1, TriggerKind::OnOwnerAttachEnergyFromHand),
        (2, TriggerKind::OnAttachFromHand),
    ] {
        spec.card_defs[id].trigger = Some(crate::TriggerDef {
            kind,
            optional: true,
            named_group_bit: None,
            program: ProgramId(0),
        });
    }
    let mut start = ready_main_state(&spec, 3);
    move_def_deck_to_bench(&mut start, &spec, Seat::P0, CardDefId(1));
    move_def_deck_to_hand(&mut start, &spec, Seat::P0, CardDefId(2));
    selection_step(
        &mut start,
        &spec,
        Action::AttachEnergy {
            def_id: CardDefId(2),
            slot: 0,
        },
    );
    assert_eq!(start.prompt_kind(), PromptKind::ChooseTrigger);
    let first = start.legal_actions(&spec);
    assert_eq!(first.as_slice().len(), 3);
    for pick in first.as_slice() {
        let mut st = start.snapshot();
        selection_step(&mut st, &spec, *pick);
        let Action::ResolveTrigger { def_id, .. } = *pick else {
            unreachable!()
        };
        assert_eq!(
            spec.def_id_of(CardId(st.top_frame().unwrap().source_card)),
            def_id
        );
        selection_step(&mut st, &spec, Action::ChooseCount { count: 0 });
        assert_eq!(st.legal_actions(&spec).as_slice().len(), 2);
        assert!(!st.legal_actions(&spec).contains(pick));
        let second = st.legal_actions(&spec).as_slice()[0];
        selection_step(&mut st, &spec, second);
        selection_step(&mut st, &spec, Action::ChooseCount { count: 0 });
        selection_step(&mut st, &spec, Action::ChooseCount { count: 0 });
        assert_eq!(st.prompt_kind(), PromptKind::MainAction);
    }
}

#[test]
fn m7c_program_attachment_heals_after_resolution_and_deck_can_bench_an_evolution() {
    let actor = Seat::P0;
    let mut spec = expansion_spec(vec![
        Instr::PickFromZone {
            zone_owner: RelSeat::Actor,
            src: PickZone::Hand,
            filter: CardFilter::AnyEnergy,
            min: 1,
            max: 1,
            distinct_elements: false,
            dest: PickDest::AttachToHost,
            reveal_public: true,
        },
        Instr::PickFromZone {
            zone_owner: RelSeat::Actor,
            src: PickZone::Deck,
            filter: CardFilter::AnyCreature,
            min: 0,
            max: 1,
            distinct_elements: false,
            dest: PickDest::ActorBenchAnyStage,
            reveal_public: true,
        },
        Instr::ShuffleDeck {
            seat: RelSeat::Actor,
        },
    ]);
    spec.programs.push(CompiledProgram::from_instrs(
        vec![],
        vec![
            Instr::SlotOp {
                target: crate::bytecode::SlotTarget::TriggerSubject,
                action: crate::bytecode::SlotAction::Heal(20),
            },
            Instr::Halt,
        ],
    ));
    spec.card_defs[0].trigger = Some(crate::TriggerDef {
        kind: TriggerKind::OnOwnerAttachEnergyFromHand,
        optional: false,
        named_group_bit: None,
        program: ProgramId(1),
    });
    let mut st = ready_main_state(&spec, 3);
    st.board[0].damage = 50;
    move_def_deck_to_hand(&mut st, &spec, actor, CardDefId(2));
    run_main_program(&mut st, &spec);
    selection_step(
        &mut st,
        &spec,
        Action::ChooseCardDef {
            def_id: CardDefId(2),
        },
    );
    assert_eq!(st.board[0].damage, 50);
    selection_step(
        &mut st,
        &spec,
        Action::ChooseCardDef {
            def_id: CardDefId(6),
        },
    );
    m7c_flip(&mut st, &spec, ChanceKind::ShuffleDeck, 0);
    assert_eq!(st.board[0].damage, 30);
    assert_eq!(spec.def_id_of(CardId(st.board[1].root_card)), CardDefId(6));
    assert_eq!(st.board[1].evo_head, NONE_U8);
}

#[test]
fn m7c_dual_gates_cost_override_and_relative_attack_requirement() {
    use crate::spec::{CostScope, GatedPassive};
    let mut spec = expansion_spec(vec![]);
    spec.card_defs[0].attacks[0].as_mut().unwrap().cost =
        EnergyCost::single(Element::Water, 1, 2);
    spec.card_defs[0].passive = PassiveEffect::AttackCostModifier {
        scope: CostScope::Host,
        colorless_delta: 0,
        any_type_reduction: 1,
        ignore_colorless: false,
    };
    spec.card_defs[0].passive_when = Some(Condition::HostHasEnergy(Element::Fire));
    spec.card_defs[0].second_passive = Some(GatedPassive {
        when: Some(Condition::HandSizesEqual),
        effect: PassiveEffect::AttackCostOverride {
            attack_slot: 0,
            cost: EnergyCost::single(Element::Water, 1, 1),
        },
    });
    let mut st = ready_main_state(&spec, 3);
    let attack = Action::Attack { attack_idx: 0 };
    assert!(!st.legal_actions(&spec).contains(&attack));
    attach_from_deck(&mut st, &spec, Seat::P0, 2, 0);
    assert!(st.legal_actions(&spec).contains(&attack));
    move_def_deck_to_hand(&mut st, &spec, Seat::P1, CardDefId(1));
    assert!(!st.legal_actions(&spec).contains(&attack));
    let tool = PassiveEffect::AttackCostModifier {
        scope: CostScope::Host,
        colorless_delta: 0,
        any_type_reduction: 0,
        ignore_colorless: true,
    };
    spec.card_defs[5].passive = tool;
    attach_from_deck(&mut st, &spec, Seat::P0, 5, 0);
    assert!(st.legal_actions(&spec).contains(&attack));
    spec.card_defs[0].second_passive = Some(GatedPassive {
        when: None,
        effect: PassiveEffect::RequireRelativeBoardCountToAttack {
            seat: RelSeat::Opponent,
            filter: BoardFilter::RuleBox,
            min: 1,
        },
    });
    assert!(!st.legal_actions(&spec).contains(&attack));
    spec.card_defs[1].has_rule_box = true;
    move_def_deck_to_bench(&mut st, &spec, Seat::P1, CardDefId(1));
    assert!(st.legal_actions(&spec).contains(&attack));
    for who in [Seat::P0, Seat::P1] {
        assert_opp_noninterference(&st, &spec, who);
    }
}

#[test]
fn m7c_filtered_modifiers_use_target_and_source_and_snapshot_prize_reduction() {
    use crate::spec::GatedPassive;
    let mut spec = expansion_spec(vec![]);
    spec.card_defs[3].second_passive = Some(GatedPassive {
        when: None,
        effect: PassiveEffect::MaxHpModifierStadium {
            filter: BoardFilter::HasElement(Element::Fire),
            delta: 30,
        },
    });
    spec.card_defs[1].passive =
        PassiveEffect::IncreaseOppActiveRetreatWhileInPlay { amount: 2 };
    spec.card_defs[1].second_passive = Some(GatedPassive {
        when: None,
        effect: PassiveEffect::PreventBenchDamageAndEffectsToSelf,
    });
    let mut st = ready_main_state(&spec, 3);
    let card = take_from_deck(&mut st, &spec, Seat::P0, 3);
    st.play_stadium(&spec, Seat::P0, card);
    let b = move_def_deck_to_bench(&mut st, &spec, Seat::P1, CardDefId(1));
    assert_eq!(st.effective_hp(&spec, 0), 230);
    assert_eq!(st.effective_hp(&spec, b), 180);
    assert_eq!(
        st.effective_retreat_cost(&spec, 0),
        spec.card_defs[0].retreat_cost + 2
    );
    assert!(st.attack_effect_shield(&spec, b));
    st.deal_attack_damage_opts(&spec, Seat::P0, b, 30, false, (false, false));
    assert_eq!(st.board[b].damage, 0);
    spec.card_defs[1].second_passive = Some(GatedPassive {
        when: None,
        effect: PassiveEffect::ReducePrizeTakenForFilter {
            victim: BoardFilter::ActiveOnly,
            attacker: BoardFilter::HasElement(Element::Fire),
            non_stacking: true,
        },
    });
    move_def_deck_to_bench(&mut st, &spec, Seat::P1, CardDefId(1));
    spec.card_defs[0].attacks[0].as_mut().unwrap().base_damage = 250;
    let prizes = st.piles[prize_pile(Seat::P0)].len;
    selection_step(&mut st, &spec, Action::Attack { attack_idx: 0 });
    assert_eq!(st.piles[prize_pile(Seat::P0)].len, prizes);
    assert!(!st.board[9].is_occupied());
}

#[test]
fn m7c_slot_locks_apply_before_and_after_weakness_and_block_attack_effects() {
    use crate::bytecode::{HostLockKind, SlotTarget};
    for (lock, damage, shield) in [
        (HostLockKind::NoWeakness, 30, false),
        (HostLockKind::IncreaseDamageTaken(20), 80, false),
        (
            HostLockKind::PreventDamageAndEffectsFromFilter(BoardFilter::Basic),
            0,
            true,
        ),
    ] {
        let mut spec = expansion_spec(vec![Instr::ApplySlotLock {
            target: SlotTarget::OppActive,
            kind: lock,
            turns_ahead: 2,
        }]);
        spec.card_defs[0].weakness = Some(Element::Fire);
        let mut st = ready_main_state(&spec, 3);
        run_main_program(&mut st, &spec);
        assert_eq!(st.attack_effect_shield(&spec, 9), shield);
        st.deal_attack_damage_opts(&spec, Seat::P0, 9, 30, false, (true, true));
        assert_eq!(st.board[9].damage, damage);
        st.deal_attack_damage_opts(&spec, Seat::P0, 9, 30, true, (true, true));
        assert_eq!(st.board[9].damage, damage + 60);
        for who in [Seat::P0, Seat::P1] {
            assert_opp_noninterference(&st, &spec, who);
        }
    }
}

#[test]
fn m7c_interned_predicates_and_timing_bypass_for_search_and_hand() {
    use crate::predicates::{CardPred, Position, SlotPred};
    let mut spec = expansion_spec(vec![]);
    let target = spec
        .predicates
        .slot(SlotPred {
            position: Position::Active,
            stage_mask: 1 << Stage::Basic as u8,
            element: Some(Element::Fire),
            live_ability: Some(true),
            ..Default::default()
        })
        .unwrap();
    let pred = CardPred {
        supertype_mask: 1 << Supertype::Creature as u8,
        has_ability: Some(false),
        species_any: [Some(22), None, None],
        ..Default::default()
    };
    let card = spec.predicates.card(pred.clone()).unwrap();
    assert_eq!(card, spec.predicates.card(pred).unwrap());
    spec.card_defs[0].evolution_alias = Some((77, CardFilter::HasTrait(1)));
    spec.card_defs[6].trait_mask = 1;
    spec.card_defs[0].passive = PassiveEffect::EvolveIgnoringTimingWhileActive;
    spec.card_defs[6].stage = Some(Stage::Stage1);
    spec.card_defs[6].has_rule_box = true;
    spec.card_defs[6].evolves_from_species = Some(77);
    for ignore_timing in [false, true] {
        spec.card_defs[6].evolves_from_species = Some(77);
        spec.programs[0] = CompiledProgram::from_instrs(
            vec![],
            vec![
                Instr::SearchEvolution {
                    target,
                    card,
                    ignore_timing,
                    chain_stage2: false,
                },
                Instr::Halt,
            ],
        );
        let mut st = ready_main_state(&spec, 1);
        st.board[0].turn_entered = 1;
        assert!(st.slot_matches_board_filter(&spec, 0, target));
        let mut hand = st.snapshot();
        move_def_deck_to_hand(&mut hand, &spec, Seat::P0, CardDefId(6));
        assert!(hand.legal_actions(&spec).contains(&Action::Evolve {
            def_id: CardDefId(6),
            slot: 0
        }));
        // An alternative evolution name applies only when played from hand.
        let mut alias_search = st.snapshot();
        run_main_program(&mut alias_search, &spec);
        assert!(
            !alias_search
                .legal_actions(&spec)
                .contains(&Action::ChooseCardDef {
                    def_id: CardDefId(6)
                })
        );
        spec.card_defs[6].evolves_from_species = Some(11);
        run_main_program(&mut st, &spec);
        if ignore_timing {
            selection_step(
                &mut st,
                &spec,
                Action::ChooseCardDef {
                    def_id: CardDefId(6),
                },
            );
            selection_step(&mut st, &spec, Action::ChooseSlot { slot: 0 });
            m7c_flip(&mut st, &spec, ChanceKind::ShuffleDeck, 0);
            assert_eq!(spec.def_id_of(CardId(st.board[0].root_card)), CardDefId(6));
        } else {
            assert_eq!(st.phase(), Phase::Main);
        }
    }
    assert!(
        spec.predicates
            .program(&CompiledProgram::from_instrs(
                vec![],
                vec![
                    Instr::ChooseBoardSlot {
                        seat: RelSeat::Actor,
                        filter: BoardFilter::Pred(42)
                    },
                    Instr::Halt
                ]
            ))
            .is_err()
    );
}

#[test]
fn m7c_swap_preserves_host_and_enter_only_rule() {
    let mut spec = expansion_spec(vec![Instr::SwapHostWithDeckCard {
        filter: CardFilter::HasSpecies(12),
    }]);
    spec.card_defs[1].enter_only_via_effect = true;
    let mut st = ready_main_state(&spec, 3);
    st.board[0].damage = 40;
    attach_from_deck(&mut st, &spec, Seat::P0, 2, 0);
    move_def_deck_to_hand(&mut st, &spec, Seat::P0, CardDefId(1));
    assert!(
        !st.legal_actions(&spec).contains(&Action::PlayBasicToBench {
            def_id: CardDefId(1)
        })
    );
    let before = st.board[0];
    run_main_program(&mut st, &spec);
    selection_step(
        &mut st,
        &spec,
        Action::ChooseCardDef {
            def_id: CardDefId(1),
        },
    );
    m7c_flip(&mut st, &spec, ChanceKind::ShuffleDeck, 0);
    let after = st.board[0];
    assert_eq!(
        (
            after.incarnation,
            after.damage,
            after.turn_entered,
            after.attach_head
        ),
        (
            before.incarnation,
            40,
            before.turn_entered,
            before.attach_head
        )
    );
    assert_eq!(spec.def_id_of(CardId(after.root_card)), CardDefId(1));
    assert_eq!(
        st.cards[usize::from(before.root_card)].zone,
        Zone::Deck as u8
    );
}

#[test]
fn m7c_borrowed_attack_records_printed_source_and_turn_boundary() {
    let used = Condition::AttackUsedLastOwnTurn {
        def: CardDefId(1),
        slot: 0,
    };
    let mut spec = expansion_spec(vec![Instr::JumpIf {
        cond: used,
        target_pc: 1,
    }]);
    spec.card_defs[0].passive = PassiveEffect::CanUseOwnBenchAttacks;
    spec.card_defs[1].attacks[0]
        .as_mut()
        .unwrap()
        .usable_turn_one_going_first = true;
    spec.format.allow_turn1_attack = false;
    let mut st = ready_main_state(&spec, 1);
    move_def_deck_to_bench(&mut st, &spec, Seat::P0, CardDefId(1));
    assert!(
        !st.legal_actions(&spec)
            .contains(&Action::Attack { attack_idx: 0 })
    );
    selection_step(&mut st, &spec, Action::Attack { attack_idx: 2 });
    selection_step(&mut st, &spec, Action::EndTurn);
    assert!(st.eval_condition(&spec, Seat::P0, Some(0), 0, used));
    for _ in 0..2 {
        selection_step(&mut st, &spec, Action::EndTurn);
    }
    assert!(!st.eval_condition(&spec, Seat::P0, Some(0), 0, used));
}

#[test]
fn m7c_copy_from_active_and_just_discarded_card() {
    for discard in [false, true] {
        let ops = if discard {
            vec![
                Instr::DiscardTopDeckCountMatching {
                    seat: RelSeat::Opponent,
                    count: 1,
                    filter: CardFilter::AnyCreature,
                },
                Instr::CopyLastDiscardedAttack {
                    filter: CardFilter::HasSpecies(12),
                },
            ]
        } else {
            vec![Instr::CopyOppAttack {
                filter: BoardFilter::Basic,
            }]
        };
        let mut spec = expansion_spec(ops);
        let id = usize::from(discard);
        spec.card_defs[id].attacks[0].as_mut().unwrap().base_damage = 70;
        let mut st = ready_main_state(&spec, 3);
        if discard {
            let top = take_from_deck(&mut st, &spec, Seat::P1, 1);
            st.push_pile_front(deck_pile(Seat::P1), top, Zone::Deck, 0);
        }
        for who in [Seat::P0, Seat::P1] {
            assert_opp_noninterference(&st, &spec, who);
        }
        run_main_program(&mut st, &spec);
        assert_eq!(st.board[9].damage, 70);
        st.verify_invariants().unwrap();
    }
}

#[test]
fn m7c_optional_setup_after_public_mulligan_keeps_other_seat_concealed() {
    let mut spec = expansion_spec(vec![]);
    spec.card_defs[6].setup_place_active = true;
    let mut start = MatchState::new_initial(&spec, 4, 2, Seat::P0);
    for who in [Seat::P0, Seat::P1] {
        move_def_deck_to_hand(&mut start, &spec, who, CardDefId(6));
        move_def_deck_to_hand(&mut start, &spec, who, CardDefId(2));
    }
    start.header.phase = Phase::SetupChooseActive as u8;
    start.header.chance_kind = ChanceKind::None as u8;
    start.header.chance_outcomes = 0;
    start.header.chooser = Seat::P0 as u8;
    let place = Action::SetupPlaceActive {
        def_id: CardDefId(6),
    };
    assert!(start.legal_actions(&spec).contains(&Action::Mulligan));
    let mut placed = start.snapshot();
    selection_step(&mut placed, &spec, place);
    assert_eq!(
        placed.player_view(&spec, Seat::P1).board[0]
            .as_ref()
            .unwrap()
            .root_def,
        None
    );
    selection_step(&mut placed, &spec, Action::Done);
    selection_step(&mut placed, &spec, Action::Mulligan);
    m7c_flip(&mut placed, &spec, ChanceKind::SetupRedraw, 0);
    assert_eq!(placed.chooser(), Seat::P1);
    assert_eq!(placed.header.mulligan_count, [0, 1]);
    for who in [Seat::P0, Seat::P1] {
        assert_opp_noninterference(&placed, &spec, who);
    }
    move_def_deck_to_hand(&mut start, &spec, Seat::P0, CardDefId(1));
    assert!(!start.legal_actions(&spec).contains(&Action::Mulligan));
}

#[test]
fn m7c_move_filtered_energy_and_choose_three_to_keep() {
    let actor = Seat::P0;
    let filter = CardFilter::EnergyProviding(Element::Fire);
    let spec = expansion_spec(vec![
        Instr::MoveEnergyBetween {
            src: BoardFilter::BenchOnly,
            dst: BoardFilter::ActiveOnly,
            energy: filter,
            max: 2,
        },
        Instr::BounceSlots {
            seat: RelSeat::Opponent,
            filter: BoardFilter::BenchOnly,
            count: 3,
            all_except_chosen: true,
            to_deck: true,
        },
    ]);
    let mut st = ready_main_state(&spec, 3);
    let bench = move_def_deck_to_bench(&mut st, &spec, actor, CardDefId(1));
    for id in [2, 2, 4] {
        attach_from_deck(&mut st, &spec, actor, id, bench);
    }
    for _ in 0..4 {
        move_def_deck_to_bench(&mut st, &spec, Seat::P1, CardDefId(1));
    }
    let move_cond = Condition::CanMoveEnergy {
        src: BoardFilter::BenchOnly,
        dst: BoardFilter::ActiveOnly,
        energy: filter,
    };
    assert!(!ready_main_state(&spec, 3).eval_condition(&spec, actor, Some(0), 0, move_cond));
    assert!(st.eval_condition(&spec, actor, Some(0), 0, move_cond));
    run_main_program(&mut st, &spec);
    assert!(!st.legal_actions(&spec).contains(&Action::Done));
    for i in 0..2 {
        if i == 1 {
            assert!(st.legal_actions(&spec).contains(&Action::Done));
        }
        selection_step(&mut st, &spec, Action::ChooseSlot { slot: bench as u8 });
        selection_step(
            &mut st,
            &spec,
            Action::ChooseCardDef {
                def_id: CardDefId(2),
            },
        );
        selection_step(&mut st, &spec, Action::ChooseSlot { slot: 0 });
    }
    assert_eq!(st.attachments(0).count(), 2);
    assert_eq!(st.attachments(bench).count(), 1);
    for slot in 10..13 {
        assert_eq!(st.bench_count(Seat::P1), 4);
        selection_step(&mut st, &spec, Action::ChooseSlot { slot });
    }
    m7c_flip(&mut st, &spec, ChanceKind::ShuffleDeck, 0);
    assert_eq!(st.bench_count(Seat::P1), 3);
    assert!(!st.board[13].is_occupied());
}

#[test]
fn m7c_root_hit_trigger_suppression_and_attacker_actions() {
    for action in [
        crate::bytecode::AttackerAction::PlaceCounters(2),
        crate::bytecode::AttackerAction::ApplyCondition(crate::COND_CONFUSED),
    ] {
        for lock in [true, false] {
            let mut spec = expansion_spec(vec![Instr::ActOnAttacker { action }]);
            spec.card_defs[0].trigger = Some(crate::TriggerDef {
                kind: TriggerKind::OnActiveDamagedByOppAttack,
                optional: false,
                named_group_bit: None,
                program: ProgramId(0),
            });
            let mut st = ready_main_state(&spec, 3);
            if lock {
                spec.card_defs[3].passive = PassiveEffect::LockAbilitiesByFilter {
                    filter: BoardFilter::Basic,
                };
                let c = take_from_deck(&mut st, &spec, Seat::P0, 3);
                st.play_stadium(&spec, Seat::P0, c);
            }
            selection_step(&mut st, &spec, Action::Attack { attack_idx: 0 });
            match action {
                crate::bytecode::AttackerAction::PlaceCounters(_) => {
                    assert_eq!(st.board[0].damage, if lock { 0 } else { 20 })
                }
                _ => assert_eq!(
                    st.board[0].special_conditions,
                    if lock { 0 } else { crate::COND_CONFUSED }
                ),
            }
        }
    }
}

#[test]
fn m7c_joint_search_conceals_all_eight_pick_patterns_until_completion() {
    let spec = expansion_spec(vec![Instr::SearchDeckTripleToHand {
        filters: [
            CardFilter::AnyCreature,
            CardFilter::Stadium,
            CardFilter::BasicEnergy,
        ],
    }]);
    let mut start = ready_main_state(&spec, 3);
    run_main_program(&mut start, &spec);
    let opponent = Seat::P1;
    let ids = core::array::from_fn(|i| i as i32);
    let mut baseline = start.snapshot();
    let mut observations = Vec::new();
    for _ in 0..3 {
        observations.push((
            baseline.player_view(&spec, opponent),
            baseline.visible_card_refs(&spec, opponent, &ids),
        ));
        selection_step(&mut baseline, &spec, Action::Done);
    }
    for picks in 0u8..8 {
        let mut st = start.snapshot();
        for (stage, def) in [1, 3, 2].into_iter().enumerate() {
            assert_eq!(st.player_view(&spec, opponent), observations[stage].0);
            assert_eq!(
                st.visible_card_refs(&spec, opponent, &ids),
                observations[stage].1
            );
            if stage == 2 && picks & 3 == 3 {
                let view = st.player_view(&spec, Seat::P0);
                assert_eq!(view.group_selection, [CardDefId(1), CardDefId(3)]);
                let mut skipped = start.snapshot();
                for _ in 0..2 {
                    selection_step(&mut skipped, &spec, Action::Done);
                }
                for seed in 0..12 {
                    let world = st.clone_with_permuted_hidden(&spec, opponent, seed);
                    let alternative = skipped.clone_with_permuted_hidden(&spec, opponent, seed);
                    assert_eq!(
                        world.player_view(&spec, Seat::P0),
                        alternative.player_view(&spec, Seat::P0)
                    );
                }
            }
            let action = if picks & (1 << stage) != 0 {
                Action::ChooseCardDef {
                    def_id: CardDefId(def),
                }
            } else {
                Action::Done
            };
            selection_step(&mut st, &spec, action);
        }
        let after = st.player_view(&spec, opponent);
        assert_eq!(after.opp_revealed_hand.len(), picks.count_ones() as usize);
        assert_eq!(after.public_events.len(), picks.count_ones() as usize);
        assert_eq!(st.phase(), Phase::AwaitChance);
        st.apply_chance(&spec, 0).unwrap();
        assert_eq!(st.phase(), Phase::Main);
    }
}

#[test]
fn m7c_hidden_stat_uses_public_catalog_and_names_only_the_species() {
    let proto = expansion_spec(vec![]);
    let mut defs = proto.card_defs.clone();
    defs[1].species_id = defs[0].species_id;
    // Admitted but absent from either physical deck.
    defs.push(CardDef::basic_creature(
        CardDefId(7),
        99,
        Element::Metal,
        330,
    ));
    let deck = &proto.card_to_def[..usize::from(proto.format.deck_size_per_seat)];
    let spec = MatchSpec::with_programs(
        proto.format,
        defs,
        vec![CompiledProgram::from_instrs(
            vec![Condition::HasZoneMatching {
                seat: RelSeat::Actor,
                zone: PickZone::Hand,
                filter: CardFilter::AnyCreature,
                min: 1,
            }],
            vec![
                Instr::GuessHiddenStat,
                Instr::DrawPerLastCount { per_card: 1 },
                Instr::Halt,
            ],
        )],
        deck,
        deck,
    )
    .unwrap();
    let mut start = ready_main_state(&spec, 3);
    for def in [0, 1] {
        move_def_deck_to_hand(&mut start, &spec, Seat::P0, CardDefId(def));
    }
    run_main_program(&mut start, &spec);
    let mut prior = None;
    for (id, hp) in [(0, 200), (1, 180)] {
        let mut chosen = start.snapshot();
        selection_step(
            &mut chosen,
            &spec,
            Action::ChooseCardDef {
                def_id: CardDefId(id),
            },
        );
        let view = chosen.player_view(&spec, Seat::P1);
        assert_eq!(view.announced_species, Some(11));
        assert_eq!(view.own_guess_card, None);
        assert_eq!(
            view.legal_actions,
            [0, 180, 200, 230, 330].map(|hp| Action::GuessHp { hp })
        );
        if let Some(previous) = prior {
            assert_eq!(view, previous);
        }
        prior = Some(view);
        for seed in 0..12 {
            let mut sampled = chosen.clone_with_permuted_hidden(&spec, Seat::P1, seed);
            let c = sampled.pending_guess_card(&spec).unwrap();
            assert_eq!(sampled.cards[c.0 as usize].zone, Zone::Hand as u8);
            assert_eq!(spec.def_of(c).species_id, 11);
            selection_step(&mut sampled, &spec, Action::GuessHp { hp: 0 });
        }
        for guess in [0, hp] {
            let mut finished = chosen.snapshot();
            selection_step(&mut finished, &spec, Action::GuessHp { hp: guess });
            let after = finished.player_view(&spec, Seat::P1);
            assert_eq!(after.opp_revealed_hand, [CardDefId(id)]);
            assert_eq!(after.opp_hand_len, 2 + u8::from(guess == hp));
            assert_eq!(after.announced_species, None);
        }
    }
}

fn m7c_flip(st: &mut MatchState, spec: &MatchSpec, kind: ChanceKind, outcome: u16) {
    assert_eq!(st.header.chance_kind, kind as u8);
    for viewer in [Seat::P0, Seat::P1] {
        assert_opp_noninterference(st, spec, viewer);
    }
    st.apply_chance(spec, outcome).unwrap();
    st.verify_invariants().unwrap();
}

#[test]
fn m7c_damage_coins_suspend_before_the_next_legacy_or_vm_effect() {
    for legacy in [true, false] {
        let mut spec = expansion_spec(vec![
            Instr::DealActiveDamage { base: 220 },
            Instr::Draw {
                seat: RelSeat::Actor,
                count: 1,
            },
        ]);
        let atk = spec.card_defs[0].attacks[0].as_mut().unwrap();
        atk.base_damage = 220;
        atk.effect = AttackEffect::DrawAfterAttack { count: 1 };
        atk.program = (!legacy).then_some(ProgramId(0));
        spec.card_defs[0].passive = PassiveEffect::CoinFlipPreventAttackDamage;
        spec.card_defs[5].passive = PassiveEffect::CoinFlipSurviveKo { hp_left: 10 };
        let mut st = ready_main_state(&spec, 3);
        let card = take_from_deck(&mut st, &spec, Seat::P1, 5);
        st.attach_card_to_slot(9, card, Zone::AttachedTool);
        let before = st.piles[hand_pile(Seat::P0)].len;
        selection_step(&mut st, &spec, Action::Attack { attack_idx: 0 });
        assert_eq!(st.board[9].damage, 0);
        assert_eq!(st.piles[hand_pile(Seat::P0)].len, before);
        let mut prevented = st.snapshot();
        m7c_flip(&mut prevented, &spec, ChanceKind::DamagePreventCoin, 1);
        assert_eq!(prevented.board[9].damage, 0);
        assert_eq!(prevented.piles[hand_pile(Seat::P0)].len, before + 1);
        m7c_flip(&mut st, &spec, ChanceKind::DamagePreventCoin, 0);
        assert_eq!(st.board[9].damage, 0);
        let mut knocked_out = st.snapshot();
        m7c_flip(&mut knocked_out, &spec, ChanceKind::KoSurviveCoin, 0);
        assert!(!knocked_out.board[9].is_occupied());
        m7c_flip(&mut st, &spec, ChanceKind::KoSurviveCoin, 1);
        assert_eq!(st.board[9].damage, 190);
        assert_eq!(st.piles[hand_pile(Seat::P0)].len, before + 1);
        assert_eq!(st.board[9].lethal_attacker, 0);
    }
}

#[test]
fn m7c_targeted_hits_coins_allocate_before_applying_damage_or_counters() {
    use crate::bytecode::{HitKind, TargetedHits};
    let mut hits = TargetedHits {
        seat: RelSeat::Opponent,
        filter: BoardFilter::Any,
        picks: 2,
        distinct: false,
        all_matching: true,
        per_slot_coin: true,
        base: 20,
        per_unit: 10,
        scale: DamageScale::OppActiveRetreatCost,
        kind: HitKind::Damage {
            apply_wr: false,
            ignore_effects: false,
        },
    };
    let mut spec = expansion_spec(vec![Instr::TargetedHits(hits)]);
    spec.card_defs[1].passive = PassiveEffect::CoinFlipPreventAttackDamage;
    let mut st = ready_main_state(&spec, 3);
    move_def_deck_to_bench(&mut st, &spec, Seat::P1, CardDefId(1));
    run_main_program(&mut st, &spec);
    m7c_flip(&mut st, &spec, ChanceKind::TargetHitCoin, 0);
    assert_eq!(st.board[9].damage, 0);
    m7c_flip(&mut st, &spec, ChanceKind::TargetHitCoin, 1);
    m7c_flip(&mut st, &spec, ChanceKind::DamagePreventCoin, 0);
    assert_eq!(st.board[10].damage, 30);
    hits.all_matching = false;
    hits.per_slot_coin = false;
    hits.kind = HitKind::Counters;
    hits.base = 1;
    hits.per_unit = 0;
    let spec = expansion_spec(vec![Instr::TargetedHits(hits)]);
    let mut st = ready_main_state(&spec, 3);
    run_main_program(&mut st, &spec);
    selection_step(&mut st, &spec, Action::ChooseSlot { slot: 9 });
    assert_eq!(st.board[9].damage, 0);
    selection_step(&mut st, &spec, Action::ChooseSlot { slot: 9 });
    assert_eq!(st.board[9].damage, 20);
}

#[test]
fn m7c_ko_trigger_resolves_before_either_prize_or_promotion() {
    let mut spec = expansion_spec(vec![
        Instr::FlipCoinJump { on_tails_pc: 2 },
        Instr::ActOnAttacker {
            action: crate::bytecode::AttackerAction::KnockOut,
        },
    ]);
    spec.card_defs[0].attacks[0].as_mut().unwrap().base_damage = 220;
    spec.card_defs[0].trigger = Some(crate::TriggerDef {
        kind: TriggerKind::OnHostKnockedOutByOppAttack,
        optional: false,
        named_group_bit: None,
        program: ProgramId(0),
    });
    let mut st = ready_main_state(&spec, 3);
    for who in [Seat::P0, Seat::P1] {
        move_def_deck_to_bench(&mut st, &spec, who, CardDefId(1));
    }
    selection_step(&mut st, &spec, Action::Attack { attack_idx: 0 });
    assert_eq!(st.phase(), Phase::AwaitChance);
    let before = [Seat::P0, Seat::P1].map(|s| st.piles[prize_pile(s)].len);
    assert_eq!(before, [spec.format.prizes_per_seat; 2]);
    let mut tails = st.snapshot();
    m7c_flip(&mut tails, &spec, ChanceKind::VmCoinFlip, 0);
    assert!(tails.board[0].is_occupied());
    assert_eq!(tails.piles[prize_pile(Seat::P1)].len, before[1]);
    m7c_flip(&mut st, &spec, ChanceKind::VmCoinFlip, 1);
    assert!(!st.board[0].is_occupied() && !st.board[9].is_occupied());
    for s in [Seat::P0, Seat::P1] {
        assert_eq!(st.piles[prize_pile(s)].len + 1, before[s as usize]);
    }
    assert_eq!(st.chooser(), Seat::P1);
}

#[test]
fn hidden_stat_allows_an_intentional_miss_in_a_single_hp_catalog() {
    let proto = expansion_spec(vec![]);
    let mut defs = proto.card_defs.clone();
    for def in &mut defs {
        if def.supertype == Supertype::Creature {
            def.hp = 100;
        }
    }
    let deck = &proto.card_to_def[..usize::from(proto.format.deck_size_per_seat)];
    let spec = MatchSpec::with_programs(
        proto.format,
        defs,
        vec![CompiledProgram::from_instrs(
            vec![Condition::HasZoneMatching {
                seat: RelSeat::Actor,
                zone: PickZone::Hand,
                filter: CardFilter::AnyCreature,
                min: 1,
            }],
            vec![
                Instr::GuessHiddenStat,
                Instr::JumpIf {
                    cond: Condition::LastCountPositive,
                    target_pc: 4,
                },
                Instr::Draw {
                    seat: RelSeat::Actor,
                    count: 1,
                },
                Instr::Halt,
                Instr::Draw {
                    seat: RelSeat::Opponent,
                    count: 1,
                },
                Instr::Halt,
            ],
        )],
        deck,
        deck,
    )
    .unwrap();
    let mut st = ready_main_state(&spec, 3);
    move_def_deck_to_hand(&mut st, &spec, Seat::P0, CardDefId(0));
    run_main_program(&mut st, &spec);
    selection_step(
        &mut st,
        &spec,
        Action::ChooseCardDef {
            def_id: CardDefId(0),
        },
    );
    for seed in 0..8 {
        let state = st.clone_with_permuted_hidden(&spec, Seat::P1, seed);
        assert_eq!(
            state.legal_actions(&spec).as_slice(),
            &[Action::GuessHp { hp: 0 }, Action::GuessHp { hp: 100 }]
        );
        for (hp, recipient) in [(0, Seat::P0), (100, Seat::P1)] {
            let mut resolved = state.snapshot();
            selection_step(&mut resolved, &spec, Action::GuessHp { hp });
            for seat in [Seat::P0, Seat::P1] {
                assert_eq!(
                    resolved.piles[hand_pile(seat)].len,
                    state.piles[hand_pile(seat)].len + u8::from(seat == recipient)
                );
            }
        }
    }
}

#[test]
fn m7c_counted_moves_and_public_conditions() {
    let spec = expansion_spec(vec![
        Instr::DiscardHandExactly {
            seat: RelSeat::Opponent,
            count: 1,
        },
        Instr::DiscardTopDeckCountMatching {
            seat: RelSeat::Actor,
            count: 2,
            filter: CardFilter::BasicEnergy,
        },
        Instr::HealActivePerLastCount { per_card: 10 },
        Instr::DrawUntilBoardCount {
            seat: RelSeat::Opponent,
            filter: BoardFilter::Any,
        },
    ]);
    let mut st = ready_main_state(&spec, 3);
    move_def_deck_to_bench(&mut st, &spec, Seat::P1, CardDefId(1));
    for id in [1, 2, 3] {
        move_def_deck_to_hand(&mut st, &spec, Seat::P1, CardDefId(id));
    }
    for id in [3, 2] {
        let card = take_from_deck(&mut st, &spec, Seat::P0, id);
        st.push_pile_front(deck_pile(Seat::P0), card, Zone::Deck, 0);
    }
    st.board[0].damage = 20;
    run_main_program(&mut st, &spec);
    selection_step(
        &mut st,
        &spec,
        Action::ChooseCardDef {
            def_id: CardDefId(3),
        },
    );
    assert_eq!(st.board[0].damage, 10);
    for condition in [
        Condition::HandSizesEqual,
        Condition::HandSize {
            seat: RelSeat::Opponent,
            cmp: crate::bytecode::Comparison::Eq,
            n: 2,
        },
        Condition::HostRemainingHpAtMost(190),
        Condition::HostMatches(BoardFilter::Basic),
        Condition::ActiveMatches {
            seat: RelSeat::Opponent,
            filter: BoardFilter::Basic,
        },
    ] {
        assert!(st.eval_condition(&spec, Seat::P0, Some(0), 0, condition));
    }
    assert_opp_noninterference(&st, &spec, Seat::P0);
    assert_opp_noninterference(&st, &spec, Seat::P1);
}

#[test]
fn m7b_selection_pair_is_private_until_joint_reveal_and_single_shuffle() {
    let spec = expansion_spec(vec![Instr::SearchDeckPairToHand {
        first: CardFilter::Stadium,
        second: CardFilter::AnyEnergy,
    }]);
    let mut st = ready_main_state(&spec, 3);
    // Selecting a publicly known top card must not disclose that it was selected.
    let top = take_from_deck(&mut st, &spec, Seat::P0, 3);
    st.push_pile_front(deck_pile(Seat::P0), top, Zone::Deck, REVEAL_PUBLIC);
    run_main_program(&mut st, &spec);
    let before = st.player_view(&spec, Seat::P1);
    let mut skipped = st.snapshot();
    selection_step(&mut skipped, &spec, Action::Done);
    selection_step(
        &mut st,
        &spec,
        Action::ChooseCardDef {
            def_id: CardDefId(3),
        },
    );
    let during = st.player_view(&spec, Seat::P1);
    let mut expected = before.clone();
    assert_eq!(before.prompt_context, Some([1, NONE_U8, NONE_U8]));
    expected.prompt_context = Some([2, NONE_U8, NONE_U8]);
    assert_eq!(expected, during);
    assert_ne!(before.infoset_hash(), during.infoset_hash());
    assert_eq!(
        st.player_view(&spec, Seat::P0).prompt_context,
        expected.prompt_context
    );
    assert_eq!(skipped.player_view(&spec, Seat::P1), during);
    let ids = core::array::from_fn(|i| i as i32);
    assert_eq!(
        skipped.visible_card_refs(&spec, Seat::P1, &ids),
        st.visible_card_refs(&spec, Seat::P1, &ids)
    );
    assert_ne!(
        skipped.player_view(&spec, Seat::P0),
        st.player_view(&spec, Seat::P0)
    );
    assert_eq!(
        st.player_view(&spec, Seat::P0).own_selected_search_card,
        Some(CardDefId(3))
    );
    selection_step(
        &mut st,
        &spec,
        Action::ChooseCardDef {
            def_id: CardDefId(2),
        },
    );
    let after = st.player_view(&spec, Seat::P1);
    assert_eq!(after.opp_revealed_hand, [CardDefId(2), CardDefId(3)]);
    assert_eq!(after.public_events.len(), before.public_events.len() + 2);
    assert_eq!(st.phase(), Phase::AwaitChance);
    st.apply_chance(&spec, 0).unwrap();
    assert_eq!(st.phase(), Phase::Main);
    st.verify_invariants().unwrap();

    selection_step(&mut skipped, &spec, Action::Done);
    assert_eq!(skipped.phase(), Phase::AwaitChance);
    assert_eq!(skipped.player_view(&spec, Seat::P1).opp_hand_len, 0);
}

#[test]
fn m7b_selection_hand_owner_chooses_and_filtered_healing_applies_only_to_matches() {
    let spec = expansion_spec(vec![
        Instr::DiscardHandDownTo { seat: RelSeat::Opponent, target_size: 1 },
        Instr::HealBoardFiltered { filter: BoardFilter::BenchOnly, amount: 30 },
    ]);
    let mut st = ready_main_state(&spec, 3);
    let bench = move_def_deck_to_bench(&mut st, &spec, Seat::P0, CardDefId(1));
    st.board[0].damage = 10;
    st.board[9].damage = 20;
    st.board[bench].damage = 40;
    for def_id in [1, 2, 3] {
        move_def_deck_to_hand(&mut st, &spec, Seat::P1, CardDefId(def_id));
    }
    run_main_program(&mut st, &spec);
    assert_eq!(st.chooser(), Seat::P1);
    assert!(st.player_view(&spec, Seat::P0).legal_actions.is_empty());
    assert!(!st.legal_actions(&spec).contains(&Action::Done));
    for def_id in [3, 1] {
        selection_step(&mut st, &spec, Action::ChooseCardDef { def_id: CardDefId(def_id) });
    }
    assert_eq!(st.player_view(&spec, Seat::P1).own_hand, [CardDefId(2)]);
    assert_eq!([st.board[0].damage, st.board[bench].damage, st.board[9].damage], [10, 10, 20]);
    assert_eq!(st.chooser(), Seat::P0);
}

#[test]
fn m7b_selection_board_discard_filters_and_scales_by_cards() {
    let mut spec = expansion_spec(vec![
        Instr::DiscardOwnBoardEnergyFiltered {
            filter: CardFilter::EnergyProviding(Element::Fire), board_filter: BoardFilter::BenchOnly, min: 1, max: 2,
        },
        Instr::DealScaledDamage { base: 0, per_unit: 10, scale: DamageScale::LastCount, ignore_defender_effects: true },
    ]);
    spec.card_defs[4].energy_provision = crate::spec::EnergyProvision::AnyElement(3);
    let mut st = ready_main_state(&spec, 3);
    let bench = move_def_deck_to_bench(&mut st, &spec, Seat::P0, CardDefId(1));
    attach_from_deck(&mut st, &spec, Seat::P0, 2, 0);
    attach_from_deck(&mut st, &spec, Seat::P0, 4, bench);
    attach_from_deck(&mut st, &spec, Seat::P0, 2, bench);
    attach_from_deck(&mut st, &spec, Seat::P0, 5, bench);
    run_main_program(&mut st, &spec);
    assert_eq!(st.legal_actions(&spec).as_slice(), &[Action::ChooseSlot { slot: bench as u8 }]);
    selection_step(&mut st, &spec, Action::ChooseSlot { slot: bench as u8 });
    assert_eq!(st.legal_actions(&spec).len(), 2);
    selection_step(&mut st, &spec, Action::ChooseCardDef { def_id: CardDefId(4) });
    selection_step(&mut st, &spec, Action::Done);
    assert_eq!(st.board[9].damage, 10);
    assert_eq!(st.attached_energy_units(&spec, bench), 1);
    assert!(st.slot_has_tool(bench));
}

#[test]
fn m7b_selection_host_units_count_provision_at_source_and_fix_one_recipient() {
    for moving in [false, true] {
        let mut spec = expansion_spec(vec![if moving {
            Instr::MoveHostEnergyUnitsToChosenBench { units: 3 }
        } else {
            Instr::DiscardHostEnergyByUnits {
                min_units: 3,
                element: None,
                to_deck: false,
            }
        }]);
        spec.card_defs[4].energy_provision = crate::spec::EnergyProvision::EvolutionTripleColorlessEndOfTurnDiscard;
        let mut st = ready_main_state(&spec, 3);
        let evo = take_from_deck(&mut st, &spec, Seat::P0, 6);
        st.evolve_slot(&spec, 0, evo);
        let bench = move_def_deck_to_bench(&mut st, &spec, Seat::P0, CardDefId(1));
        attach_from_deck(&mut st, &spec, Seat::P0, 4, 0);
        attach_from_deck(&mut st, &spec, Seat::P0, 2, 0);
        run_main_program(&mut st, &spec);
        if moving {
            selection_step(&mut st, &spec, Action::ChooseSlot { slot: bench as u8 });
        }
        selection_step(&mut st, &spec, Action::ChooseCardDef { def_id: CardDefId(4) });
        assert_eq!(st.prompt_remaining_energy_units(&spec), Some(0));
        selection_step(&mut st, &spec, Action::Done);
        assert_eq!(st.phase(), Phase::Main);
        assert_eq!(st.attached_energy_units(&spec, 0), 1);
        assert_eq!(st.attached_energy_units(&spec, bench), u8::from(moving));
        assert_eq!(st.piles[discard_pile(Seat::P0)].len, u8::from(!moving));
    }

    let spec = expansion_spec(vec![Instr::MoveHostEnergyUnitsToChosenBench { units: 3 }]);
    let mut st = ready_main_state(&spec, 3);
    let a = move_def_deck_to_bench(&mut st, &spec, Seat::P0, CardDefId(1));
    let b = move_def_deck_to_bench(&mut st, &spec, Seat::P0, CardDefId(1));
    for id in [2, 4, 2] {
        attach_from_deck(&mut st, &spec, Seat::P0, id, 0);
    }
    run_main_program(&mut st, &spec);
    selection_step(&mut st, &spec, Action::ChooseSlot { slot: b as u8 });
    for (idx, id) in [2, 2, 4].into_iter().enumerate() {
        for viewer in [Seat::P0, Seat::P1] {
            let view = st.player_view(&spec, viewer);
            assert_eq!(view.remaining_energy_units, Some(3 - idx as u8));
            assert_eq!(view.prompt_context, Some([2, 0, b as u8]));
            let mut other = view.clone();
            other.remaining_energy_units = Some(4);
            assert_ne!(view.infoset_hash(), other.infoset_hash());
        }
        selection_step(&mut st, &spec, Action::ChooseCardDef { def_id: CardDefId(id) });
    }
    assert_eq!(st.attached_energy_units(&spec, a), 0);
    assert_eq!(st.attached_energy_units(&spec, b), 3);
}

#[test]
fn m7b_selection_energy_transfers_use_provided_element_and_distinct_opposing_slots() {
    let mut spec = expansion_spec(vec![
        Instr::MoveAttachedEnergyFiltered { element: Element::Water },
        Instr::MoveOppEnergyBetweenOppSlots,
    ]);
    spec.card_defs[4].energy_provision = crate::spec::EnergyProvision::AnyElement(1);
    let mut st = ready_main_state(&spec, 3);
    let a = move_def_deck_to_bench(&mut st, &spec, Seat::P0, CardDefId(1));
    let b = move_def_deck_to_bench(&mut st, &spec, Seat::P1, CardDefId(1));
    attach_from_deck(&mut st, &spec, Seat::P0, 2, 0);
    attach_from_deck(&mut st, &spec, Seat::P0, 4, 0);
    attach_from_deck(&mut st, &spec, Seat::P1, 2, b);
    run_main_program(&mut st, &spec);
    selection_step(&mut st, &spec, Action::ChooseSlot { slot: 0 });
    assert_eq!(st.legal_actions(&spec).as_slice(), &[Action::ChooseCardDef { def_id: CardDefId(4) }]);
    selection_step(&mut st, &spec, Action::ChooseCardDef { def_id: CardDefId(4) });
    selection_step(&mut st, &spec, Action::ChooseSlot { slot: a as u8 });
    selection_step(&mut st, &spec, Action::ChooseSlot { slot: b as u8 });
    selection_step(&mut st, &spec, Action::ChooseCardDef { def_id: CardDefId(2) });
    assert_eq!(st.legal_actions(&spec).as_slice(), &[Action::ChooseSlot { slot: 9 }]);
    selection_step(&mut st, &spec, Action::ChooseSlot { slot: 9 });
    assert_eq!(st.attached_energy_units(&spec, a), 1);
    assert_eq!(st.attached_energy_units(&spec, b), 0);
    assert_eq!(st.attached_energy_units(&spec, 9), 1);
}

#[test]
fn m7b_selection_deck_evolution_gates_by_public_timing_and_follows_one_lineage() {
    let mut spec = expansion_spec(vec![Instr::SearchAndEvolveFromDeck]);
    spec.card_defs[1].stage = Some(Stage::Stage1);
    spec.card_defs[1].evolves_from_species = Some(spec.card_defs[0].species_id);
    spec.card_defs[6].evolves_from_species = Some(spec.card_defs[1].species_id);

    for (turn, turn_entered) in [(1, 0), (2, 0), (3, 3)] {
        let mut st = ready_main_state(&spec, turn);
        st.board[0].turn_entered = turn_entered;
        assert!(!st.can_search_and_evolve(&spec, Seat::P0));
        run_main_program(&mut st, &spec);
        assert_eq!(st.phase(), Phase::Main);
    }
    let mut st = ready_main_state(&spec, 3);
    let fresh = move_def_deck_to_bench(&mut st, &spec, Seat::P0, CardDefId(0));
    run_main_program(&mut st, &spec);
    let mut fail = st.snapshot();
    selection_step(&mut fail, &spec, Action::Done);
    assert_eq!(fail.phase(), Phase::AwaitChance);
    assert_eq!(fail.evo_depth(0), 0);
    selection_step(&mut st, &spec, Action::ChooseCardDef { def_id: CardDefId(1) });
    assert_eq!(st.legal_actions(&spec).as_slice(), &[Action::ChooseSlot { slot: 0 }]);
    selection_step(&mut st, &spec, Action::ChooseSlot { slot: 0 });
    let mut stop = st.snapshot();
    selection_step(&mut stop, &spec, Action::Done);
    assert_eq!(stop.evo_depth(0), 1);
    selection_step(&mut st, &spec, Action::ChooseCardDef { def_id: CardDefId(6) });
    assert_eq!(st.evo_depth(0), 2);
    assert_eq!(st.evo_depth(fresh), 0);
    st.apply_chance(&spec, 0).unwrap();
    assert_eq!(st.phase(), Phase::Main);
    st.verify_invariants().unwrap();
}

#[test]
fn m7b_selection_zero_rest_preserves_deck_order_and_random_stream() {
    let spec = expansion_spec(vec![Instr::TopDeckPick {
        look: 1, min: 1, max: 1, filter: CardFilter::Any, rest_dest: TopDeckRest::ShuffleIntoDeck,
        reveal_public: true, dest: PickDest::ActorHand,
    }]);
    let mut st = ready_main_state(&spec, 3);
    let deck = pile_defs(&st, &spec, deck_pile(Seat::P0));
    let rng = st.header.rng_counter;
    run_main_program(&mut st, &spec);
    selection_step(&mut st, &spec, Action::ChooseCardDef { def_id: deck[0] });
    assert_eq!(st.phase(), Phase::Main);
    assert_eq!(st.header.rng_counter, rng);
    assert_eq!(pile_defs(&st, &spec, deck_pile(Seat::P0)), deck[1..]);
}

#[test]
fn m7b_prize_redeal_hides_partial_group_and_preserves_exact_positions() {
    let spec = expansion_spec(vec![Instr::ReplacePrizesFromDeck]);
    let seat = Seat::P0;
    let deck = deck_pile(seat);
    let mut left = ready_main_state(&spec, 3);
    let first = take_from_deck(&mut left, &spec, seat, 5);
    let second = take_from_deck(&mut left, &spec, seat, 2);
    let exact = take_from_deck(&mut left, &spec, seat, 3);
    left.push_pile_front(deck, first, Zone::Deck, 0);
    left.push_pile_front(deck, second, Zone::Deck, 0);
    for c in [first, second] {
        left.cards[c.0 as usize].flags = 1 | crate::state::BOTTOM_GROUP_PUBLIC;
    }
    left.push_pile_front(deck, exact, Zone::Deck, REVEAL_PUBLIC);
    let mut right = left.snapshot();
    right.remove_from_pile(deck, second);
    right.remove_from_pile(deck, exact);
    right.remove_from_pile(deck, first);
    right.push_pile_front(deck, second, Zone::Deck, 0);
    right.push_pile_front(deck, first, Zone::Deck, 0);
    right.push_pile_front(deck, exact, Zone::Deck, REVEAL_PUBLIC);
    for st in [&mut left, &mut right] {
        run_main_program(st, &spec);
        assert_eq!(st.advance(&spec), crate::StepOutcome::Chance {
            spec: crate::ChanceSpec::MacroShuffle {seat, pile_len: 2}, outcomes: 1,
        });
        st.apply_chance(&spec, 0).unwrap();
        st.verify_invariants().unwrap();
        for viewer in [Seat::P0, Seat::P1] {
            let view = st.player_view(&spec, viewer);
            assert_eq!(view.known_prizes[0], [(0, CardDefId(3))]);
            assert!(view.known_prize_groups[0].is_empty());
            assert_opp_noninterference(st, &spec, viewer);
        }
    }
    for viewer in [Seat::P0, Seat::P1] {
        assert_eq!(left.player_view(&spec, viewer), right.player_view(&spec, viewer));
        let ext = core::array::from_fn(|i| i as i32);
        assert_eq!(left.visible_card_refs(&spec, viewer, &ext), right.visible_card_refs(&spec, viewer, &ext));
    }
}

#[test]
fn m7b_prize_redeal_dissolves_split_group_symmetrically_with_zero_leak() {
    let spec = expansion_spec(vec![Instr::ReplacePrizesFromDeck]);
    let owner = Seat::P0;
    let viewer = owner.opponent();
    let build = |ids: [u16; 3]| {
        let mut st = ready_main_state(&spec, 3);
        let deck = deck_pile(owner);
        let cards = ids.map(|id| take_from_deck(&mut st, &spec, owner, id));
        for &card in cards.iter().rev() {
            st.push_pile_front(deck, card, Zone::Deck, 0);
            st.cards[card.0 as usize].flags = 1 | if spec.def_id_of(card) == CardDefId(5) {
                crate::state::BOTTOM_GROUP_MEMBER_PUBLIC
            } else { 0 };
        }
        run_main_program(&mut st, &spec);
        st.apply_chance(&spec, 0).unwrap();
        st.verify_invariants().unwrap();
        st
    };
    let mut left = build([2, 3, 5]);
    let mut right = build([5, 2, 4]);
    let obs = left.player_view(&spec, viewer);
    assert_eq!(obs, right.player_view(&spec, viewer));
    assert!(obs.known_prize_groups[0].is_empty());
    for state in [&mut left, &mut right] {
        assert_opp_noninterference(state, &spec, owner);
        assert_opp_noninterference(state, &spec, viewer);
        state.draw_cards(owner, 1);
        state.verify_invariants().unwrap();
        assert_opp_noninterference(state, &spec, owner);
        assert_opp_noninterference(state, &spec, viewer);
    }
    assert_eq!(left.player_view(&spec, viewer), right.player_view(&spec, viewer));
}

#[test]
fn m7b_prize_redeal_preserves_singleton_knowledge() {
    let spec = expansion_spec(vec![Instr::ReplacePrizesFromDeck]);
    let seat = Seat::P0;
    let opp = seat.opponent();
    let deck = deck_pile(seat);
    let prizes = prize_pile(seat);
    let mut st = ready_main_state(&spec, 3);
    while let Some(c) = st.pop_pile_front(prizes) {
        st.push_pile_back(deck, c, Zone::Deck, 0);
    }
    let [a, b, c, top] = [2, 3, 4, 5].map(|d| take_from_deck(&mut st, &spec, seat, d));
    for (card, vis) in [(a, reveal_bit_for(seat)), (b, reveal_bit_for(opp)), (c, 0)] {
        st.push_pile_back(prizes, card, Zone::Prizes, vis);
    }
    let mut singleton = st.snapshot();
    for card in [a, c] {
        singleton.remove_from_pile(prizes, card);
        singleton.push_pile_back(deck, card, Zone::Deck, 0);
    }
    singleton.push_pile_back(deck, top, Zone::Deck, 0);
    singleton.replace_prizes_from_deck(seat);
    singleton.verify_invariants().unwrap();
    let row = &singleton.cards[b.0 as usize];
    assert_eq!(
        row.reveal_mask & (REVEAL_PUBLIC | reveal_bit_for(seat) | reveal_bit_for(opp)),
        reveal_bit_for(opp)
    );
    assert_eq!(singleton.piles[deck].tail, b.0);
    assert!(singleton.player_view(&spec, seat).own_deck_known_bottom_groups.is_empty());
    assert_eq!(
        singleton.player_view(&spec, opp).opp_deck_known_bottom_groups.last().unwrap().2,
        [CardDefId(3)]
    );
}

#[test]
fn m7b_prize_redeal_private_prize_pop_does_not_exclude_the_taken_identity() {
    use crate::state::{BOTTOM_GROUP_MEMBER_PUBLIC, REVEAL_KNOWN_NOT_PRIZE};
    let spec = expansion_spec(vec![Instr::ReplacePrizesFromDeck]);
    let owner = Seat::P0;
    let viewer = owner.opponent();
    let deck = deck_pile(owner);
    let prize = prize_pile(owner);
    let mut state = ready_main_state(&spec, 3);
    while let Some(c) = state.pop_pile_front(prize) { state.push_pile_back(deck,c, Zone::Deck,0); }
    let [known, other] = [3,5].map(|d| take_from_deck(&mut state,&spec,owner,d));
    let mut twin = state.snapshot();
    for (st, cards) in [(&mut state, [known, other]), (&mut twin, [other, known])] {
        for card in cards {
            st.push_pile_back(prize,card,Zone::Prizes,0);
            st.cards[card.0 as usize].flags = 1 | if card == known { BOTTOM_GROUP_MEMBER_PUBLIC } else { 0 };
        }
        let card = st.pop_pile_front(prize).unwrap();
        st.on_private_group_pop(prize, card);
        st.push_pile_back(hand_pile(owner),card,Zone::Hand,reveal_bit_for(owner));
        assert_eq!(st.cards[known.0 as usize].reveal_mask & REVEAL_KNOWN_NOT_PRIZE, 0);
        assert_opp_noninterference(st,&spec,viewer);
    }
    assert_eq!(state.player_view(&spec,viewer),twin.player_view(&spec,viewer));
    let mut can_be_prize = false;
    for seed in 0..128 {
        let left = state.clone_with_permuted_hidden(&spec,viewer,seed);
        let right = twin.clone_with_permuted_hidden(&spec,viewer,seed);
        assert_eq!(pile_defs(&left,&spec,prize),pile_defs(&right,&spec,prize));
        can_be_prize |= left.cards[known.0 as usize].zone == Zone::Prizes as u8;
    }
    assert!(can_be_prize);
}

#[test]
fn m7b_prize_redeal_partial_sampler_keeps_excluded_cards_out_of_prizes() {
    use crate::state::{BOTTOM_GROUP_MEMBER_PUBLIC, REVEAL_KNOWN_NOT_PRIZE};
    let spec = expansion_spec(vec![Instr::ReplacePrizesFromDeck]);
    let owner = Seat::P0;
    let viewer = owner.opponent();
    let deck = deck_pile(owner);
    let mut st = ready_main_state(&spec,3);
    let [a,b,star,known] = [2,3,4,5].map(|d| take_from_deck(&mut st,&spec,owner,d));
    for card in [known,star,b,a] {
        st.push_pile_front(deck,card,Zone::Deck,0);
        st.cards[card.0 as usize].flags = 1 | if card == known { BOTTOM_GROUP_MEMBER_PUBLIC } else { 0 };
    }
    st.replace_prizes_from_deck(owner);
    st.cards[star.0 as usize].reveal_mask |= REVEAL_KNOWN_NOT_PRIZE;
    let other_star = take_from_deck(&mut st,&spec,owner,1);
    st.push_pile_back(hand_pile(owner),other_star,Zone::Hand,REVEAL_KNOWN_NOT_PRIZE | reveal_bit_for(owner));
    let mut sides = std::collections::BTreeSet::new();
    for seed in 0..96 {
        let sample = st.clone_with_permuted_hidden(&spec,viewer,seed);
        sample.verify_invariants().unwrap();
        for excluded in [star,other_star] {
            assert_ne!(sample.cards[excluded.0 as usize].zone, Zone::Prizes as u8);
            assert_ne!(sample.cards[excluded.0 as usize].reveal_mask & REVEAL_KNOWN_NOT_PRIZE, 0);
        }
        sides.insert(sample.cards[known.0 as usize].zone);
    }
    assert!(sides.contains(&(Zone::Deck as u8)) && sides.contains(&(Zone::Prizes as u8)));
}

#[test]
fn m7b_prize_redeal_complete_group_keeps_unordered_members_and_replays() {
    let spec = expansion_spec(vec![Instr::ReplacePrizesFromDeck]);
    let seat = Seat::P0;
    let mut st = ready_main_state(&spec, 3);
    for id in [3, 5] {
        let card = take_from_deck(&mut st, &spec, seat, id);
        st.push_pile_front(deck_pile(seat), card, Zone::Deck, 0);
        st.cards[card.0 as usize].flags = 1 | crate::state::BOTTOM_GROUP_PUBLIC;
    }
    run_main_program(&mut st, &spec);
    let mut replay = st.snapshot();
    st.apply_chance(&spec, 0).unwrap();
    replay.apply_chance(&spec, 0).unwrap();
    assert_eq!(st.canonical_hash(&spec, true), replay.canonical_hash(&spec, true));
    for viewer in [Seat::P0, Seat::P1] {
        let v = st.player_view(&spec, viewer);
        assert!(v.known_prizes[0].is_empty());
        assert_eq!(v.known_prize_groups[0], [(0, 2, vec![CardDefId(3), CardDefId(5)])]);
        assert_opp_noninterference(&st, &spec, viewer);
        let heads: std::collections::BTreeSet<_> = (0..24).map(|seed| {
            let clone = st.clone_with_permuted_hidden(&spec, viewer, seed);
            spec.def_id_of(CardId(clone.piles[prize_pile(seat)].head))
        }).collect();
        assert_eq!(heads.len(), 2);
    }
    assert!(st.deck_multiset_known(seat));
}

#[test]
fn m7b_prize_redeal_with_short_deck_hides_the_new_subset_even_after_a_search() {
    let spec = expansion_spec(vec![Instr::ReplacePrizesFromDeck]);
    let seat = Seat::P0;
    let mut st = ready_main_state(&spec, 3);
    let prize = st.pop_pile_front(prize_pile(seat)).unwrap();
    let different = take_from_deck(&mut st, &spec, seat, 4);
    st.push_pile_back(prize_pile(seat), different, Zone::Prizes, 0);
    st.push_pile_back(deck_pile(seat), prize, Zone::Deck, 0);
    let deck_top = take_from_deck(&mut st, &spec, seat, 3);
    while let Some(c) = st.pop_pile_front(deck_pile(seat)) {
        st.push_pile_back(discard_pile(seat), c, Zone::Discard, REVEAL_PUBLIC);
    }
    st.push_pile_front(deck_pile(seat), deck_top, Zone::Deck, REVEAL_PUBLIC);
    st.mark_deck_multiset_known(seat);
    run_main_program(&mut st, &spec);
    st.apply_chance(&spec, 0).unwrap();
    assert!(!st.deck_multiset_known(seat));
    assert_eq!(st.piles[deck_pile(seat)].len, 1);
    assert_eq!(st.piles[prize_pile(seat)].len, 2);
    for viewer in [Seat::P0, Seat::P1] {
        let v = st.player_view(&spec, viewer);
        assert_eq!(v.known_prizes[0], [(0, CardDefId(3))]);
        assert!(v.own_deck_known_top.is_empty());
        assert!(v.own_deck_known_bottom_groups.is_empty());
        assert_opp_noninterference(&st, &spec, viewer);
        let possibilities: std::collections::BTreeSet<_> = (0..32).map(|seed| {
            let copy = st.clone_with_permuted_hidden(&spec, viewer, seed);
            spec.def_id_of(CardId(copy.piles[deck_pile(seat)].head))
        }).collect();
        assert_eq!(possibilities.len(), 2);
    }
}

#[test]
fn m7b_selection_attachment_recipient_is_used_only_after_success() {
    let spec = expansion_spec(vec![
        Instr::PickFromZone { zone_owner: RelSeat::Actor, src: PickZone::Discard, filter: CardFilter::AnyEnergy,
            min: 0, max: 1, distinct_elements: false, dest: PickDest::AttachToChosenActorSlots, reveal_public: true },
        Instr::PlaceCountersOnSelectedSlot { counters: 2 },
    ]);
    let mut st = ready_main_state(&spec, 3);
    let bench = move_def_deck_to_bench(&mut st, &spec, Seat::P0, CardDefId(1));
    run_main_program(&mut st, &spec);
    assert_eq!(st.board[0].damage, 0);
    move_def_deck_to_discard(&mut st, &spec, Seat::P0, CardDefId(2));
    run_main_program(&mut st, &spec);
    selection_step(&mut st, &spec, Action::ChooseCardDef { def_id: CardDefId(2) });
    selection_step(&mut st, &spec, Action::ChooseSlot { slot: bench as u8 });
    assert_eq!(st.board[bench].damage, 20);
    assert_eq!(st.board[0].damage, 0);
    assert_eq!(st.attached_energy_units(&spec, bench), 1);
}

#[test]
fn m7b_selection_raw_admission_rejects_incompatible_filters_and_bounds() {
    for instr in [
        Instr::DiscardOwnBoardEnergyFiltered { filter: CardFilter::AnyTrainer, board_filter: BoardFilter::Any, min: 0, max: 1 },
        Instr::DiscardOwnBoardEnergyFiltered { filter: CardFilter::AnyEnergy, board_filter: BoardFilter::Any, min: 2, max: 1 },
        Instr::HealBoardFiltered { filter: BoardFilter::Any, amount: 0 },
        Instr::MoveHostEnergyUnitsToChosenBench { units: 0 },
        Instr::DiscardHostEnergyByUnits {
            min_units: 0,
            element: None,
            to_deck: false,
        },
    ] {
        assert!(try_expansion_spec(vec![instr]).is_err());
    }
}

fn total_damage(st: &MatchState, seat: Seat) -> u16 {
    seat_slot_range(seat).map(|s| st.board[s].damage).sum()
}

#[test]
fn m7b_filtered_card_and_board_predicates() {
    let mut spec = expansion_spec(vec![]);
    let mask = 1 << 31;
    spec.card_defs[0].trait_mask = mask;
    spec.card_defs[1].has_rule_box = true;
    spec.card_defs[5].trainer_kind = Some(TrainerKind::Supporter);
    spec.card_defs[5].trait_mask = mask;
    for (filter, yes, no) in [
        (CardFilter::HasSpecies(16), 5, 0),
        (CardFilter::BasicCreatureWithTrait(mask), 0, 5),
        (CardFilter::CreatureWithTrait(mask), 0, 5),
        (CardFilter::SupporterWithTrait(mask), 5, 0),
        (CardFilter::SupporterOrStadium, 3, 0),
        (CardFilter::BasicCreatureMaxHpOfElement { element: Element::Fire, max_hp: 200 }, 0, 1),
    ] {
        assert!(spec.card_defs[yes].matches_filter(filter));
        assert!(!spec.card_defs[no].matches_filter(filter));
        let (tag, param) = crate::engine::encode_filter(filter);
        assert_eq!(crate::engine::decode_filter(tag, param), filter);
    }
    assert!(spec.card_defs[5].matches_filter(CardFilter::SupporterOrStadium));
    assert!(!spec.card_defs[0].matches_filter(CardFilter::BasicCreatureMaxHpOfElement {
        element: Element::Fire, max_hp: 199,
    }));
    let mut st = ready_main_state(&spec, 3);
    let bench = move_def_deck_to_bench(&mut st, &spec, Seat::P0, CardDefId(1));
    assert!(!st.slot_matches_board_filter(&spec, bench, BoardFilter::ActiveAndRuleBox));
    assert!(!st.slot_matches_board_filter(&spec, 0, BoardFilter::ActiveAndRuleBox));
    spec.card_defs[0].has_rule_box = true;
    assert!(st.slot_matches_board_filter(&spec, 0, BoardFilter::ActiveAndRuleBox));
    assert!(st.slot_matches_board_filter(&spec, 0, BoardFilter::ActiveWithTrait(mask)));
    assert!(!st.slot_matches_board_filter(&spec, bench, BoardFilter::ActiveWithTrait(mask)));
    assert!(st.slot_matches_board_filter(&spec, bench, BoardFilter::BenchAndRuleBox));
    assert!(!st.slot_matches_board_filter(&spec, 0, BoardFilter::BenchAndRuleBox));
    assert!(st.slot_matches_board_filter(&spec, 0, BoardFilter::BasicWithTrait(mask)));
    assert!(!st.slot_matches_board_filter(&spec, bench, BoardFilter::BasicWithTrait(mask)));
    for slot in [0, bench] {
        assert!(st.slot_matches_board_filter(&spec, slot, BoardFilter::TwoSpecies(11, 12)));
        assert!(!st.slot_matches_board_filter(&spec, slot, BoardFilter::EvolutionOfElement(Element::Fire)));
    }
    let evo = take_from_deck(&mut st, &spec, Seat::P0, 6);
    st.evolve_slot(&spec, 0, evo);
    assert!(st.slot_matches_board_filter(&spec, 0, BoardFilter::EvolutionOfElement(Element::Fire)));
    assert!(!st.slot_matches_board_filter(&spec, 0, BoardFilter::TwoSpecies(11, 12)));
    assert_opp_noninterference(&st, &spec, Seat::P1);
    st.verify_invariants().unwrap();
}

#[test]
fn m7b_distinct_and_repeat_damage_are_resolved_after_all_target_choices() {
    let mut spec = expansion_spec(vec![Instr::BenchSnipeFiltered {
        damage: 50, filter: BoardFilter::BenchAndRuleBox, ignore_wr_and_effects: true, max_targets: 3,
    }]);
    spec.card_defs[1].has_rule_box = true;
    spec.card_defs[1].is_tera = true;
    let mut st = ready_main_state(&spec, 3);
    let a = move_def_deck_to_bench(&mut st, &spec, Seat::P1, CardDefId(1));
    let b = move_def_deck_to_bench(&mut st, &spec, Seat::P1, CardDefId(1));
    let ignored = move_def_deck_to_bench(&mut st, &spec, Seat::P1, CardDefId(0));
    run_main_program(&mut st, &spec);
    assert_eq!(st.legal_actions(&spec).len(), 2);
    st.apply_action(&spec, Action::ChooseSlot { slot: a as u8 }).unwrap();
    assert_eq!(st.board[a].damage, 0);
    let (counts, remaining) = st.player_view(&spec, Seat::P1).pending_damage_allocation.unwrap();
    assert_eq!(counts[a - 9], 1);
    assert_eq!(remaining, 1);
    assert_eq!(st.legal_actions(&spec).len(), 1);
    assert_opp_noninterference(&st, &spec, Seat::P0);
    st.apply_action(&spec, Action::ChooseSlot { slot: b as u8 }).unwrap();
    assert_eq!((st.board[a].damage, st.board[b].damage, st.board[ignored].damage), (50, 50, 0));
    st.verify_invariants().unwrap();

    let mut spec = expansion_spec(vec![Instr::AllocateOppDamage { damage_per_pick: 20, picks: 6 }]);
    spec.card_defs[0].weakness = Some(Element::Fire);
    let mut st = ready_main_state(&spec, 3);
    let bench = move_def_deck_to_bench(&mut st, &spec, Seat::P1, CardDefId(1));
    st.push_effect(Effect16 {
        kind: crate::EffectKind::ReduceDamageTakenHost as u8,
        subject_incarnation: st.board[9].incarnation,
        subject_seat: Seat::P1 as u8,
        expiry_turn: 5,
        param: 30,
        ..Default::default()
    });
    run_main_program(&mut st, &spec);
    for target in [9, bench, 9, 9, bench, 9] {
        assert_eq!(st.board[9].damage, 0);
        assert_opp_noninterference(&st, &spec, Seat::P0);
        st.apply_action(&spec, Action::ChooseSlot { slot: target as u8 }).unwrap();
    }
    assert_eq!((st.board[9].damage, st.board[bench].damage), (50, 40));
    st.verify_invariants().unwrap();
}

#[test]
fn m7b_scaled_damage_preserves_full_public_counts_and_rejects_private_reads() {
    let scaled = |scale| Instr::DealScaledDamageOpts {
        base: 0, per_unit: 1, scale, apply_weakness: false, apply_resistance: true, ignore_defender_effects: false,
    };
    let hidden = scaled(DamageScale::ZoneCount(RelSeat::Opponent, PickZone::Hand, CardFilter::AnyEnergy));
    assert!(try_expansion_spec(vec![hidden]).is_err());
    assert_eq!(hidden.visibility(), crate::Visibility::Hidden);
    for scale in [
        DamageScale::HostEnergyOfElement(Some(Element::Fire)),
        DamageScale::BothActivesAttachedEnergy,
        DamageScale::OwnBoardEnergyOfElement(None),
        DamageScale::OwnBoardEnergyOfTwoElements(Element::Fire, Element::Metal),
    ] {
        let mut spec = expansion_spec(vec![scaled(scale)]);
        spec.card_defs[0].hp = 900;
        spec.card_defs[0].weakness = Some(Element::Fire);
        spec.card_defs[0].resistance = Some(Element::Fire);
        spec.card_defs[2].energy_amount = 200;
        let mut st = ready_main_state(&spec, 3);
        attach_from_deck(&mut st, &spec, Seat::P0, 2, 0);
        attach_from_deck(&mut st, &spec, Seat::P0, 2, 0);
        run_main_program(&mut st, &spec);
        assert_eq!(st.board[9].damage, 370, "{scale:?}");
        st.verify_invariants().unwrap();
        assert_opp_noninterference(&st, &spec, Seat::P0);
    }
}

#[test]
fn m7b_damage_options_and_conditional_locks() {
    for (weakness, resistance, expected) in [
        (false, false, 50), (true, false, 100), (false, true, 20), (true, true, 70)
    ] {
        let mut spec = expansion_spec(vec![Instr::DealActiveDamageOpts {
            base: 50, apply_weakness: weakness, apply_resistance: resistance, ignore_defender_effects: false,
        }]);
        spec.card_defs[0].weakness = Some(Element::Fire);
        spec.card_defs[0].resistance = Some(Element::Fire);
        let mut st = ready_main_state(&spec, 3);
        run_main_program(&mut st, &spec);
        assert_eq!(st.board[9].damage, expected);
        st.verify_invariants().unwrap();
        assert_opp_noninterference(&st, &spec, Seat::P1);
    }
    for (kind, evolved, expected) in [
        (HostLockKind::PreventDamageFromBasic, false, 0),
        (HostLockKind::PreventDamageFromBasic, true, 60),
        (HostLockKind::PreventDamageFromEvolution, false, 60),
        (HostLockKind::PreventDamageFromEvolution, true, 0),
        (HostLockKind::OppOutgoingDamagePenalty(10), false, 40),
    ] {
        let mut spec = expansion_spec(vec![Instr::ApplyHostLock { kind, turns_ahead: 2 }]);
        spec.card_defs[0].weakness = Some(Element::Fire);
        let mut st = ready_main_state(&spec, 3);
        run_main_program(&mut st, &spec);
        if evolved {
            let evo = take_from_deck(&mut st, &spec, Seat::P1, 6);
            st.evolve_slot(&spec, 9, evo);
        }
        st.apply_active_attack_damage(&spec, Seat::P1, 30);
        assert_eq!(st.board[0].damage, expected, "{kind:?}, evolution={evolved}");
        st.verify_invariants().unwrap();
        assert_opp_noninterference(&st, &spec, Seat::P1);
    }
}

#[test]
fn m7b_effect_knockout_neither_adds_counters_nor_counts_as_attack_damage() {
    let mut spec = expansion_spec(vec![
        Instr::KoOppActive,
        Instr::ChooseBoardSlot { seat: RelSeat::Actor, filter: BoardFilter::Any },
        Instr::DealActiveDamage { base: 200 },
    ]);
    spec.card_defs[0].attacks[0].as_mut().unwrap().program = Some(ProgramId(0));
    let mut state = ready_main_state(&spec, 3);
    move_def_deck_to_bench(&mut state, &spec, Seat::P1, CardDefId(1));
    state.board[9].damage = 20;
    state.apply_action(&spec, Action::Attack { attack_idx: 0 }).unwrap();
    for viewer in [Seat::P0, Seat::P1] {
        let view = state.player_view(&spec, viewer);
        let defender = view.board[9].as_ref().unwrap();
        assert!(defender.pending_effect_ko);
        assert_eq!(defender.damage, 20);
        assert_opp_noninterference(&state, &spec, viewer);
    }
    state.apply_action(&spec, Action::ChooseSlot { slot: 0 }).unwrap();
    assert!(!state.board[9].is_occupied());
    assert!(!state.settled_main_history().ko_by_attack[1]);
    state.verify_invariants().unwrap();
}

#[test]
fn m7b_ko_predicates_protection_and_target_minimum() {
    let mut spec = expansion_spec(vec![Instr::KoOppActive]);
    spec.card_defs[0].attacks[0].as_mut().unwrap().program = Some(ProgramId(0));
    let mut st = ready_main_state(&spec, 3);
    st.board[9].damage = 20;
    st.board[9].special_conditions = COND_POISONED;
    for (cond, expected) in [
        (Condition::OppActiveHasSpecialCondition, true), (Condition::OppActiveDamageCountersEqual(2), true),
        (Condition::OppActiveDamageCountersEqual(3), false),
    ] {
        assert_eq!(st.eval_condition(&spec, Seat::P0, Some(0), 0, cond), expected);
    }
    let mut shielded = st.clone();
    shielded.push_effect(Effect16 {
        kind: crate::EffectKind::PreventDamageAndEffectsHost as u8,
        subject_incarnation: shielded.board[9].incarnation,
        subject_seat: Seat::P1 as u8, expiry_turn: 5, ..Default::default()
    });
    st.apply_action(&spec, Action::Attack { attack_idx: 0 }).unwrap();
    shielded.apply_action(&spec, Action::Attack { attack_idx: 0 }).unwrap();
    assert!(!st.board[9].is_occupied());
    assert!(shielded.board[9].is_occupied());
    st.verify_invariants().unwrap();
    shielded.verify_invariants().unwrap();
    assert_opp_noninterference(&st, &spec, Seat::P0);

    let spec = expansion_spec(vec![Instr::MultiplyOppCounters { min_targets: 3, max_targets: 3, multiplier: 2 }]);
    let mut st = ready_main_state(&spec, 3);
    st.board[9].damage = 30;
    run_main_program(&mut st, &spec);
    assert!(!st.legal_actions(&spec).contains(&Action::Done));
    st.apply_action(&spec, Action::ChooseSlot { slot: 9 }).unwrap();
    assert_eq!(st.phase(), Phase::Main);
    assert_eq!(st.board[9].damage, 60);
    st.verify_invariants().unwrap();
    assert_opp_noninterference(&st, &spec, Seat::P0);
}

#[test]
fn m7b_defender_choice_and_attack_lock_survive_prompt_boundaries() {
    let mut spec = expansion_spec(vec![
        Instr::SwitchActiveFiltered { seat: RelSeat::Opponent, chooser: RelSeat::Opponent, filter: BoardFilter::HasSpecies(12) },
        Instr::LockChosenOppAttackSlot,
    ]);
    spec.card_defs[1].attacks[1] = spec.card_defs[1].attacks[0];
    let mut st = ready_main_state(&spec, 3);
    let eligible = move_def_deck_to_bench(&mut st, &spec, Seat::P1, CardDefId(1));
    move_def_deck_to_bench(&mut st, &spec, Seat::P1, CardDefId(0));
    let inc = st.board[eligible].incarnation;
    run_main_program(&mut st, &spec);
    assert_eq!(st.chooser(), Seat::P1);
    assert_eq!(st.legal_actions(&spec).len(), 1);
    assert_opp_noninterference(&st, &spec, Seat::P1);
    st.apply_action(&spec, Action::ChooseSlot { slot: eligible as u8 }).unwrap();
    assert_eq!(st.chooser(), Seat::P0);
    assert_eq!(st.legal_actions(&spec).len(), 2);
    st.apply_action(&spec, Action::ChooseCount { count: 1 }).unwrap();
    assert_eq!(st.board[9].incarnation, inc);
    st.header.active_seat = Seat::P1 as u8;
    st.header.chooser = Seat::P1 as u8;
    assert!(st.legal_actions(&spec).contains(&Action::Attack { attack_idx: 0 }));
    assert!(!st.legal_actions(&spec).contains(&Action::Attack { attack_idx: 1 }));
    st.swap_active_with_bench(Seat::P1, eligible);
    assert!(!st.has_lasting_effect(crate::EffectKind::CantUseAttackSlot, Seat::P1, inc));
    st.verify_invariants().unwrap();
}

#[test]
fn m7b_attached_damage_trigger_follows_attacker_after_switch() {
    let mut spec = expansion_spec(vec![
        Instr::DealActiveDamage { base: 30 },
        Instr::SwitchActive { seat: RelSeat::Actor },
    ]);
    spec.programs.push(CompiledProgram::from_instrs(vec![], vec![
        Instr::PlaceCountersOnSelectedSlot { counters: 4 }, Instr::Halt,
    ]));
    spec.card_defs[5].trigger = Some(TriggerDef {
        kind: TriggerKind::OnActiveDamagedByOppAttack, optional: false, named_group_bit: None, program: ProgramId(1),
    });
    spec.card_defs[0].attacks[0].as_mut().unwrap().program = Some(ProgramId(0));
    let mut st = ready_main_state(&spec, 3);
    let bench = move_def_deck_to_bench(&mut st, &spec, Seat::P0, CardDefId(1));
    attach_from_deck(&mut st, &spec, Seat::P1, 5, 9);
    st.apply_action(&spec, Action::Attack { attack_idx: 0 }).unwrap();
    assert_opp_noninterference(&st, &spec, Seat::P0);
    st.apply_action(&spec, Action::ChooseSlot { slot: bench as u8 }).unwrap();
    assert_eq!((st.board[0].damage, st.board[bench].damage), (0, 40));
    st.verify_invariants().unwrap();
}

#[test]
fn m6a_conditions_and_board_filters() {
    let mut spec = expansion_spec(vec![]);
    spec.card_defs[0].has_rule_box = true;
    spec.card_defs[1].has_rule_box = true;
    spec.card_defs[1].trait_mask = 1 << 3;
    let seat = Seat::P0;
    let act = active_slot(seat);
    let mut st = ready_main_state(&spec, 3);
    let bench = move_def_deck_to_bench(&mut st, &spec, seat, CardDefId(1));
    assert!(st.eval_condition(&spec, seat, Some(act), 0, Condition::HostIsActive));
    assert!(!st.eval_condition(&spec, seat, Some(bench), 0, Condition::HostIsActive));
    assert!(!st.eval_condition(&spec, seat, None, 0, Condition::HostIsActive));
    let poisoned = Condition::HostHasCondition(COND_POISONED);
    assert!(!st.eval_condition(&spec, seat, Some(act), 0, poisoned));
    st.board[act].special_conditions = COND_POISONED;
    assert!(st.eval_condition(&spec, seat, Some(act), 0, poisoned));
    assert!(!st.eval_condition(&spec, seat, Some(act), 0, Condition::HostHasCondition(COND_CONFUSED)));
    assert!(!st.eval_condition(&spec, seat, Some(bench), 0, poisoned));

    let no_trait = BoardFilter::RuleBoxWithoutTrait(1 << 3);
    assert!(st.slot_matches_board_filter(&spec, act, no_trait));
    assert!(!st.slot_matches_board_filter(&spec, bench, no_trait));
    let fire_trait = BoardFilter::HasTraitAndElement(1 << 27, Element::Fire);
    assert!(st.slot_matches_board_filter(&spec, act, fire_trait));
    assert!(!st.slot_matches_board_filter(&spec, act, BoardFilter::HasTraitAndElement(1 << 27, Element::Water)));
    assert!(!st.slot_matches_board_filter(&spec, bench, fire_trait));
    assert!(!st.slot_matches_board_filter(&spec, act, BoardFilter::Evolution));
    let evo = take_from_deck(&mut st, &spec, seat, 6);
    st.evolve_slot(&spec, act, evo);
    assert!(st.slot_matches_board_filter(&spec, act, BoardFilter::Evolution));
    assert!(!st.slot_matches_board_filter(&spec, bench, BoardFilter::Evolution));
    st.verify_invariants().unwrap();
}

#[test]
fn m6a_damage_scales_count_public_board_state() {
    type Setup = fn(&mut MatchState, &MatchSpec);
    let cases: [(DamageScale, Setup, u16); 8] = [
        (DamageScale::BothBenchCount, |st, spec| {
            move_def_deck_to_bench(st, spec, Seat::P0, CardDefId(1));
            move_def_deck_to_bench(st, spec, Seat::P1, CardDefId(1));
            move_def_deck_to_bench(st, spec, Seat::P1, CardDefId(1));
        }, 30),
        (DamageScale::BothActivesAttachedEnergy, |st, spec| {
            attach_from_deck(st, spec, Seat::P0, 2, 0);
            attach_from_deck(st, spec, Seat::P1, 2, 9);
            attach_from_deck(st, spec, Seat::P1, 4, 9);
            // Bench energy is not counted.
            let b = move_def_deck_to_bench(st, spec, Seat::P0, CardDefId(1));
            attach_from_deck(st, spec, Seat::P0, 2, b);
        }, 30),
        (DamageScale::HostDamageCounters, |st, _| st.board[0].damage = 40, 40),
        (DamageScale::OppPrizesTaken, |st, _| {
            let p = st.pop_pile_front(prize_pile(Seat::P1)).unwrap();
            st.push_pile_back(hand_pile(Seat::P1), p, Zone::Hand, reveal_bit_for(Seat::P1));
            // Own prizes taken are irrelevant.
            let p = st.pop_pile_front(prize_pile(Seat::P0)).unwrap();
            st.push_pile_back(hand_pile(Seat::P0), p, Zone::Hand, reveal_bit_for(Seat::P0));
        }, 10),
        (DamageScale::OwnBoardEnergyOfElement(Some(Element::Fire)), own_board_energy, 20),
        (DamageScale::OwnBoardEnergyOfElement(None), own_board_energy, 30),
        (DamageScale::OwnBoardEnergyOfElement(Some(Element::Water)), own_board_energy, 0),
        (DamageScale::BothBenchCount, |_, _| {}, 0),
    ];
    fn own_board_energy(st: &mut MatchState, spec: &MatchSpec) {
        attach_from_deck(st, spec, Seat::P0, 2, 0);
        attach_from_deck(st, spec, Seat::P0, 4, 0);
        let b = move_def_deck_to_bench(st, spec, Seat::P0, CardDefId(1));
        attach_from_deck(st, spec, Seat::P0, 2, b);
        // Opponent energy is not counted.
        let (p1_slot, p1_energy) = (active_slot(Seat::P1), 2);
        let card = take_from_deck(st, spec, Seat::P1, p1_energy);
        st.attach_card_to_slot(p1_slot, card, Zone::AttachedEnergy);
    }
    for (scale, setup, expected) in cases {
        let spec = expansion_spec(vec![Instr::DealScaledDamage {
            base: 0,
            per_unit: 10,
            scale,
            ignore_defender_effects: true,
        }]);
        let mut st = ready_main_state(&spec, 3);
        setup(&mut st, &spec);
        run_main_program(&mut st, &spec);
        assert_eq!(st.phase(), Phase::Main, "{scale:?}");
        assert_eq!(st.board[active_slot(Seat::P1)].damage, expected, "{scale:?}");
        st.verify_invariants().unwrap();
    }
}

#[test]
fn m6a_bottom_deck_pick_takes_only_bottom_cards_and_keeps_privacy() {
    let spec = expansion_spec(vec![Instr::BottomDeckPick {
        look: 2,
        min: 0,
        max: 1,
        filter: CardFilter::BasicEnergy,
        rest_dest: TopDeckRest::Bottom,
        reveal_public: true,
    }]);
    let actor = Seat::P0;
    let mut st = ready_main_state(&spec, 3);
    let energy = take_from_deck(&mut st, &spec, actor, 2);
    st.push_pile_back(deck_pile(actor), energy, Zone::Deck, 0);
    let top = st.piles[deck_pile(actor)].head;
    let deck_len = st.piles[deck_pile(actor)].len;
    run_main_program(&mut st, &spec);
    assert_eq!(st.piles[reveal_pile(actor)].len, 2);
    assert_eq!(
        st.legal_actions(&spec).as_slice(),
        &[Action::Done, Action::ChooseCardDef { def_id: CardDefId(2) }]
    );
    assert_opp_noninterference(&st, &spec, actor.opponent());
    st.apply_action(&spec, Action::ChooseCardDef { def_id: CardDefId(2) }).unwrap();
    assert_eq!(st.phase(), Phase::Main);
    assert_eq!(st.piles[hand_pile(actor)].tail, energy.0, "picked the bottom copy");
    assert_eq!(st.piles[deck_pile(actor)].head, top, "top of deck untouched");
    assert_eq!(st.piles[deck_pile(actor)].len, deck_len - 1);
    assert_eq!(st.piles[reveal_pile(actor)].len, 0);
    let tail = CardId(st.piles[deck_pile(actor)].tail);
    assert_eq!(st.cards[tail.0 as usize].reveal_mask, reveal_bit_for(actor));
    st.verify_invariants().unwrap();
}

#[test]
fn m6a_top_deck_ordered_search_shuffles_before_placing_in_pick_order() {
    // Private ordered picks are unconstrained; a filtered one must reveal publicly.
    let pick = |src| Instr::PickFromZone {
        zone_owner: RelSeat::Actor,
        src,
        filter: if src == PickZone::Deck { CardFilter::Any } else { CardFilter::AnyEnergy },
        min: 0,
        max: 2,
        distinct_elements: false,
        dest: PickDest::ActorTopDeckOrdered,
        reveal_public: src != PickZone::Deck,
    };
    let spec = expansion_spec(vec![pick(PickZone::Deck)]);
    let actor = Seat::P0;
    let opp = actor.opponent();
    let start = ready_main_state(&spec, 3);
    let deck_len = start.piles[deck_pile(actor)].len;
    let actions = [
        Action::ChooseCardDef { def_id: CardDefId(4) },
        Action::ChooseCardDef { def_id: CardDefId(2) },
    ];
    let play = |mut st: MatchState, check: bool| {
        run_main_program(&mut st, &spec);
        if check {
            assert_eq!(st.prompt_kind(), PromptKind::VmChooseCardDef);
            assert_opp_noninterference(&st, &spec, opp);
        }
        for a in actions {
            st.apply_action(&spec, a).unwrap();
        }
        if check {
            assert_eq!(st.phase(), Phase::AwaitChance);
            assert_eq!(st.piles[reveal_pile(actor)].len, 2);
            assert_eq!(st.piles[deck_pile(actor)].len, deck_len - 2);
            st.verify_invariants().unwrap();
            assert_opp_noninterference(&st, &spec, opp);
        }
        st.apply_chance(&spec, 0).unwrap();
        st
    };
    let st = play(start.snapshot(), true);
    assert_eq!(st.phase(), Phase::Main);
    assert_eq!(st.piles[deck_pile(actor)].len, deck_len);
    assert_eq!(st.piles[reveal_pile(actor)].len, 0);
    let first = CardId(st.piles[deck_pile(actor)].head);
    let second = CardId(st.cards[first.0 as usize].next);
    assert_eq!(spec.def_id_of(first), CardDefId(4), "first pick on top");
    assert_eq!(spec.def_id_of(second), CardDefId(2));
    for c in [first, second] {
        assert_eq!(st.cards[c.0 as usize].reveal_mask, reveal_bit_for(actor));
    }
    assert_eq!(st.top_frame(), None);
    st.verify_invariants().unwrap();
    assert_opp_noninterference(&st, &spec, opp);
    // Deterministic replay from an identical snapshot.
    let again = play(start.snapshot(), false);
    assert_eq!(again, st);
    assert_eq!(again.canonical_hash(&spec, true), st.canonical_hash(&spec, true));

    // Declining every card still shuffles the searched deck.
    let mut st = start.snapshot();
    run_main_program(&mut st, &spec);
    st.apply_action(&spec, Action::Done).unwrap();
    assert_eq!(st.phase(), Phase::AwaitChance);
    st.apply_chance(&spec, 0).unwrap();
    assert_eq!(st.piles[deck_pile(actor)].len, deck_len);

    // Discard source: no shuffle, the held card lands on top.
    let spec = expansion_spec(vec![pick(PickZone::Discard)]);
    let mut st = ready_main_state(&spec, 3);
    move_def_deck_to_discard(&mut st, &spec, actor, CardDefId(2));
    let below = st.piles[deck_pile(actor)].head;
    run_main_program(&mut st, &spec);
    st.apply_action(&spec, Action::ChooseCardDef { def_id: CardDefId(2) }).unwrap();
    assert_eq!(st.phase(), Phase::Main);
    let head = st.piles[deck_pile(actor)].head;
    assert_eq!(spec.def_id_of(CardId(head)), CardDefId(2));
    assert_eq!(st.cards[head as usize].next, below);
    st.verify_invariants().unwrap();

    // Cross-owner placement is rejected at admission.
    let mut cross = pick(PickZone::Discard);
    if let Instr::PickFromZone { zone_owner, .. } = &mut cross {
        *zone_owner = RelSeat::Opponent;
    }
    assert!(try_expansion_spec(vec![cross]).is_err());
}

#[test]
fn m6a_discard_tools_from_either_board_feeds_last_count() {
    let spec = expansion_spec(vec![
        Instr::DiscardTools { seat: RelSeat::Opponent, both_players: true, min: 0, max: 2 },
        Instr::DealScaledDamage { base: 0, per_unit: 10, scale: DamageScale::LastCount, ignore_defender_effects: true },
    ]);
    let mut st = ready_main_state(&spec, 3);
    attach_from_deck(&mut st, &spec, Seat::P0, 5, 0);
    attach_from_deck(&mut st, &spec, Seat::P1, 5, 9);
    run_main_program(&mut st, &spec);
    assert_eq!(
        st.legal_actions(&spec).as_slice(),
        &[Action::Done, Action::ChooseSlot { slot: 0 }, Action::ChooseSlot { slot: 9 }]
    );
    st.apply_action(&spec, Action::ChooseSlot { slot: 9 }).unwrap();
    assert_eq!(st.piles[discard_pile(Seat::P1)].len, 1);
    assert_eq!(st.legal_actions(&spec).as_slice(), &[Action::Done, Action::ChooseSlot { slot: 0 }]);
    st.apply_action(&spec, Action::ChooseSlot { slot: 0 }).unwrap();
    assert_eq!(st.phase(), Phase::Main);
    assert_eq!(st.piles[discard_pile(Seat::P0)].len, 1);
    assert!(!st.slot_has_tool(0) && !st.slot_has_tool(9));
    assert_eq!(st.board[9].damage, 20);
    st.verify_invariants().unwrap();

    // One side only, stopped early.
    let spec = expansion_spec(vec![
        Instr::DiscardTools { seat: RelSeat::Opponent, both_players: false, min: 0, max: 2 },
        Instr::DealScaledDamage { base: 0, per_unit: 10, scale: DamageScale::LastCount, ignore_defender_effects: true },
    ]);
    let mut st = ready_main_state(&spec, 3);
    attach_from_deck(&mut st, &spec, Seat::P0, 5, 0);
    attach_from_deck(&mut st, &spec, Seat::P1, 5, 9);
    run_main_program(&mut st, &spec);
    assert_eq!(st.legal_actions(&spec).as_slice(), &[Action::Done, Action::ChooseSlot { slot: 9 }]);
    st.apply_action(&spec, Action::Done).unwrap();
    assert!(st.slot_has_tool(0) && st.slot_has_tool(9));
    assert_eq!(st.board[9].damage, 0);
    st.verify_invariants().unwrap();
}

#[test]
fn m6a_discard_own_board_energy_chooses_cards_and_scales_damage() {
    let program = |basic_only| {
        vec![
            Instr::DiscardOwnBoardEnergy { max: u8::MAX, basic_only },
            Instr::DealScaledDamage { base: 0, per_unit: 10, scale: DamageScale::LastCount, ignore_defender_effects: true },
        ]
    };
    let spec = expansion_spec(program(false));
    let mut st = ready_main_state(&spec, 3);
    attach_from_deck(&mut st, &spec, Seat::P0, 2, 0);
    attach_from_deck(&mut st, &spec, Seat::P0, 4, 0);
    let bench = move_def_deck_to_bench(&mut st, &spec, Seat::P0, CardDefId(1));
    attach_from_deck(&mut st, &spec, Seat::P0, 2, bench);
    attach_from_deck(&mut st, &spec, Seat::P1, 2, 9);
    run_main_program(&mut st, &spec);
    let b = bench as u8;
    assert_eq!(
        st.legal_actions(&spec).as_slice(),
        &[Action::Done, Action::ChooseSlot { slot: 0 }, Action::ChooseSlot { slot: b }]
    );
    st.apply_action(&spec, Action::ChooseSlot { slot: 0 }).unwrap();
    assert_eq!(
        st.legal_actions(&spec).as_slice(),
        &[Action::ChooseCardDef { def_id: CardDefId(2) }, Action::ChooseCardDef { def_id: CardDefId(4) }]
    );
    assert_eq!(st.prompt_context(&spec), Some([2, 0, NONE_U8]));
    assert_eq!(st.prompt_selected_host_slot(&spec), Some(0));
    st.apply_action(&spec, Action::ChooseCardDef { def_id: CardDefId(4) }).unwrap();
    st.apply_action(&spec, Action::ChooseSlot { slot: b }).unwrap();
    assert_eq!(st.legal_actions(&spec).as_slice(), &[Action::Done, Action::ChooseSlot { slot: 0 }]);
    st.apply_action(&spec, Action::ChooseSlot { slot: 0 }).unwrap();
    assert_eq!(st.phase(), Phase::Main);
    assert_eq!(st.piles[discard_pile(Seat::P0)].len, 3);
    assert!(st.slot_has_attached_energy(&spec, 9, false), "opponent energy untouched");
    assert_eq!(st.board[9].damage, 30);
    st.verify_invariants().unwrap();

    // Basic-only: Special Energy is never eligible.
    let spec = expansion_spec(program(true));
    let mut st = ready_main_state(&spec, 3);
    attach_from_deck(&mut st, &spec, Seat::P0, 4, 0);
    run_main_program(&mut st, &spec);
    assert_eq!(st.phase(), Phase::Main);
    assert_eq!(st.board[9].damage, 0);
    assert!(st.slot_has_attached_energy(&spec, 0, true));
}

#[test]
fn m6a_switch_matching_bench_to_active_and_poison() {
    let spec = expansion_spec(vec![Instr::SwitchOwnMatchingBenchToActive {
        filter: BoardFilter::HasElement(Element::Water),
        poison_new_active: true,
    }]);
    let mut st = ready_main_state(&spec, 3);
    let fire = move_def_deck_to_bench(&mut st, &spec, Seat::P0, CardDefId(0));
    let water = move_def_deck_to_bench(&mut st, &spec, Seat::P0, CardDefId(1));
    st.board[0].special_conditions = COND_CONFUSED;
    let water_inc = st.board[water].incarnation;
    run_main_program(&mut st, &spec);
    assert_eq!(st.legal_actions(&spec).as_slice(), &[Action::ChooseSlot { slot: water as u8 }]);
    assert_ne!(fire, water);
    st.apply_action(&spec, Action::ChooseSlot { slot: water as u8 }).unwrap();
    assert_eq!(st.board[0].incarnation, water_inc);
    assert_eq!(st.board[0].special_conditions, COND_POISONED);
    assert_eq!(st.board[water].special_conditions, 0, "switched-out Active is cleared");
    st.verify_invariants().unwrap();

    // No matching Benched creature: the op is skipped.
    let mut st = ready_main_state(&spec, 3);
    move_def_deck_to_bench(&mut st, &spec, Seat::P0, CardDefId(0));
    run_main_program(&mut st, &spec);
    assert_eq!(st.phase(), Phase::Main);
    assert_eq!(st.board[0].special_conditions, 0);
}

#[test]
fn m6a_move_opp_damage_counters_conserves_and_respects_shields() {
    let spec = expansion_spec(vec![Instr::MoveOppDamageCounters { max_counters: 2 }]);
    let mut st = ready_main_state(&spec, 3);
    let bench = move_def_deck_to_bench(&mut st, &spec, Seat::P1, CardDefId(1));
    st.board[9].damage = 30;
    st.board[0].damage = 50;
    run_main_program(&mut st, &spec);
    assert_eq!(st.legal_actions(&spec).as_slice(), &[Action::Done, Action::ChooseSlot { slot: 9 }]);
    assert_eq!(st.prompt_remaining_damage_counters(&spec), Some(2));
    st.apply_action(&spec, Action::ChooseSlot { slot: 9 }).unwrap();
    assert_eq!(st.prompt_context(&spec), Some([2, 9, NONE_U8]));
    assert_eq!(st.legal_actions(&spec).as_slice(), &[Action::ChooseSlot { slot: bench as u8 }]);
    st.apply_action(&spec, Action::ChooseSlot { slot: bench as u8 }).unwrap();
    assert_eq!(st.prompt_remaining_damage_counters(&spec), Some(1));
    assert_eq!(
        st.legal_actions(&spec).as_slice(),
        &[Action::Done, Action::ChooseSlot { slot: 9 }, Action::ChooseSlot { slot: bench as u8 }]
    );
    st.apply_action(&spec, Action::ChooseSlot { slot: 9 }).unwrap();
    st.apply_action(&spec, Action::ChooseSlot { slot: bench as u8 }).unwrap();
    assert_eq!(st.phase(), Phase::Main);
    assert_eq!((st.board[9].damage, st.board[bench].damage), (10, 20));
    assert_eq!(total_damage(&st, Seat::P1), 30);
    assert_eq!(st.board[0].damage, 50, "actor damage untouched");
    st.verify_invariants().unwrap();

    // Counter movement blockers stop the op entirely.
    let mut blocked = expansion_spec(vec![Instr::MoveOppDamageCounters { max_counters: 2 }]);
    blocked.card_defs[1].passive = PassiveEffect::BlockDamageCounterMovement;
    let mut st = ready_main_state(&blocked, 3);
    move_def_deck_to_bench(&mut st, &blocked, Seat::P1, CardDefId(1));
    st.board[9].damage = 30;
    run_main_program(&mut st, &blocked);
    assert_eq!(st.phase(), Phase::Main);
    assert_eq!(st.board[9].damage, 30);
}

#[test]
fn m6a_heal_slot_and_discard_attached_energy() {
    let spec = expansion_spec(vec![
        Instr::HealSlotAndDiscardAttachedEnergy { seat: RelSeat::Actor, filter: BoardFilter::Damaged, return_to_hand: false },
        Instr::DealScaledDamage { base: 0, per_unit: 10, scale: DamageScale::LastCount, ignore_defender_effects: true },
    ]);
    let mut st = ready_main_state(&spec, 3);
    let bench = move_def_deck_to_bench(&mut st, &spec, Seat::P0, CardDefId(1));
    attach_from_deck(&mut st, &spec, Seat::P0, 2, 0);
    attach_from_deck(&mut st, &spec, Seat::P0, 4, 0);
    attach_from_deck(&mut st, &spec, Seat::P0, 5, 0);
    attach_from_deck(&mut st, &spec, Seat::P0, 2, bench);
    st.board[0].damage = 50;
    run_main_program(&mut st, &spec);
    assert_eq!(st.legal_actions(&spec).as_slice(), &[Action::ChooseSlot { slot: 0 }]);
    st.apply_action(&spec, Action::ChooseSlot { slot: 0 }).unwrap();
    assert_eq!(st.phase(), Phase::Main);
    assert_eq!(st.board[0].damage, 0);
    assert!(!st.slot_has_attached_energy(&spec, 0, false));
    assert!(st.slot_has_tool(0), "Tools stay attached");
    assert!(st.slot_has_attached_energy(&spec, bench, false));
    assert_eq!(st.piles[discard_pile(Seat::P0)].len, 2);
    assert_eq!(st.board[9].damage, 20);
    st.verify_invariants().unwrap();

    let mut st = ready_main_state(&spec, 3);
    run_main_program(&mut st, &spec);
    assert_eq!(st.phase(), Phase::Main, "no damaged target: skipped");
}

#[test]
fn m6a_attack_cost_reduction_per_opponent_prize_taken() {
    let mut spec = expansion_spec(vec![]);
    let attack = |cost| AttackDef {
        usable_turn_one_going_first: false,
        cost,
        base_damage: 10,
        effect: AttackEffect::None,
        program: None,
    };
    spec.card_defs[0].passive = PassiveEffect::AttackCostColorlessReductionPerOppPrizeTaken;
    spec.card_defs[0].attacks = [
        Some(attack(EnergyCost::colorless(3))),
        Some(attack(EnergyCost::single(Element::Fire, 1, 2))),
    ];
    let mut st = ready_main_state(&spec, 3);
    let has_attack = |st: &MatchState, i| st.legal_actions(&spec).contains(&Action::Attack { attack_idx: i });
    assert_eq!(st.effective_attack_cost(&spec, 0, EnergyCost::colorless(3)).total, 3);
    for _ in 0..2 {
        let p = st.pop_pile_front(prize_pile(Seat::P1)).unwrap();
        st.push_pile_back(hand_pile(Seat::P1), p, Zone::Hand, reveal_bit_for(Seat::P1));
    }
    assert_eq!(st.effective_attack_cost(&spec, 0, EnergyCost::colorless(3)).total, 1);
    let reduced = st.effective_attack_cost(&spec, 0, EnergyCost::single(Element::Fire, 1, 2));
    assert_eq!((reduced.total, reduced.specific[0]), (1, (Element::Fire, 1)));
    // The opponent's own creature is unaffected (P0 has taken no prizes).
    assert_eq!(st.effective_attack_cost(&spec, 9, EnergyCost::colorless(3)).total, 3);
    assert!(!has_attack(&st, 0));
    attach_from_deck(&mut st, &spec, Seat::P0, 4, 0);
    assert!(has_attack(&st, 0));
    assert!(!has_attack(&st, 1), "specific requirements are never reduced");
    attach_from_deck(&mut st, &spec, Seat::P0, 2, 0);
    assert!(has_attack(&st, 1));
}

#[test]
fn m6a_lock_abilities_while_active_scopes_and_yields_to_stadium_lock() {
    let mut spec = expansion_spec(vec![]);
    spec.card_defs[0].passive = PassiveEffect::LockAbilitiesWhileActive {
        filter: BoardFilter::Any,
        opp_active_only: true,
    };
    spec.card_defs[1].passive = PassiveEffect::MaxHpBonus { amount: 50 };
    let mut st = ready_main_state(&spec, 3);
    let p1_bench = move_def_deck_to_bench(&mut st, &spec, Seat::P1, CardDefId(1));
    st.swap_active_with_bench(Seat::P1, p1_bench);
    let p1_other = move_def_deck_to_bench(&mut st, &spec, Seat::P1, CardDefId(1));
    let p0_bench = move_def_deck_to_bench(&mut st, &spec, Seat::P0, CardDefId(1));
    assert!(st.abilities_locked(&spec, 9));
    assert_eq!(st.effective_hp(&spec, 9), 180, "locked passive is suppressed");
    assert!(!st.abilities_locked(&spec, p1_other));
    assert_eq!(st.effective_hp(&spec, p1_other), 230);
    assert!(!st.abilities_locked(&spec, 0) && !st.abilities_locked(&spec, p0_bench));
    // Leaving the Active slot ends the lock.
    st.swap_active_with_bench(Seat::P0, p0_bench);
    assert!(!st.abilities_locked(&spec, 9));

    // Board-wide variant: every other matching slot on both boards, never the host.
    let mut spec = spec.clone();
    spec.card_defs[0].passive = PassiveEffect::LockAbilitiesWhileActive {
        filter: BoardFilter::HasSpecies(12),
        opp_active_only: false,
    };
    let mut st = ready_main_state(&spec, 3);
    let p0_bench = move_def_deck_to_bench(&mut st, &spec, Seat::P0, CardDefId(1));
    let p1_bench = move_def_deck_to_bench(&mut st, &spec, Seat::P1, CardDefId(1));
    assert!(st.abilities_locked(&spec, p0_bench) && st.abilities_locked(&spec, p1_bench));
    assert!(!st.abilities_locked(&spec, 0) && !st.abilities_locked(&spec, 9));
    // A Stadium lock on the source switches the source off.
    spec.card_defs[3].passive = PassiveEffect::LockAbilitiesByFilter { filter: BoardFilter::HasSpecies(11) };
    let stadium = take_from_deck(&mut st, &spec, Seat::P0, 3);
    st.play_stadium(&spec, Seat::P0, stadium);
    assert!(!st.abilities_locked(&spec, p0_bench) && !st.abilities_locked(&spec, p1_bench));
    assert!(st.abilities_locked(&spec, 0), "the Stadium still locks its own targets");
}

#[test]
fn m6a_retreat_cost_increase_while_host_active() {
    for (both, own, opp) in [(false, 1, 2), (true, 2, 2)] {
        let mut spec = expansion_spec(vec![]);
        spec.card_defs[5].passive = PassiveEffect::RetreatCostIncreaseWhileActive { amount: 1, both_actives: both };
        let mut st = ready_main_state(&spec, 3);
        let bench = move_def_deck_to_bench(&mut st, &spec, Seat::P0, CardDefId(1));
        let p1_bench = move_def_deck_to_bench(&mut st, &spec, Seat::P1, CardDefId(1));
        attach_from_deck(&mut st, &spec, Seat::P0, 5, 0);
        assert_eq!(st.effective_retreat_cost(&spec, 0), own);
        assert_eq!(st.effective_retreat_cost(&spec, 9), opp);
        assert_eq!(st.effective_retreat_cost(&spec, bench), 1, "Benched creatures unaffected");
        assert_eq!(st.effective_retreat_cost(&spec, p1_bench), 1);
        // Host on the Bench: no increase anywhere.
        st.swap_active_with_bench(Seat::P0, bench);
        assert_eq!(st.effective_retreat_cost(&spec, 9), 1);
        assert_eq!(st.effective_retreat_cost(&spec, 0), 1);
    }
}

#[test]
fn m6a_trait_tool_reduces_prizes_on_every_attack_knockout() {
    for (mask, prizes_left) in [(1u32 << 27, 1u8), (1 << 5, 0)] {
        let mut spec = expansion_spec(vec![]);
        spec.card_defs[0].prize_value = 2;
        spec.card_defs[5].passive = PassiveEffect::ReducePrizeTakenByOneForTrait { trait_mask: mask };
        let mut st = ready_main_state(&spec, 3);
        move_def_deck_to_bench(&mut st, &spec, Seat::P1, CardDefId(1));
        attach_from_deck(&mut st, &spec, Seat::P1, 5, 9);
        st.board[9].damage = 190;
        st.apply_action(&spec, Action::Attack { attack_idx: 0 }).unwrap();
        assert_eq!(st.piles[prize_pile(Seat::P0)].len, prizes_left);
        assert_eq!(st.header.flags[Seat::P1 as usize] & crate::state::PRIZE_REDUCTION_USED, 0);
        if prizes_left == 0 {
            assert_eq!(st.outcome(), Some(MatchOutcome::Winner(Seat::P0)));
        } else {
            assert_eq!(st.prompt_kind(), PromptKind::PromoteBenched);
        }
        st.verify_invariants().unwrap();
    }
}

#[test]
fn m6a_damage_boost_for_trait_stacks_per_source_on_own_board() {
    for (copies, p1_copies, mask, expected) in [(1, 0, 1u32 << 27, 50), (2, 1, 1 << 27, 80), (1, 1, 1 << 4, 20)] {
        let mut spec = expansion_spec(vec![]);
        spec.card_defs[1].passive = PassiveEffect::DamageBoostForTrait { trait_mask: mask, amount: 30 };
        let mut st = ready_main_state(&spec, 3);
        for _ in 0..copies {
            move_def_deck_to_bench(&mut st, &spec, Seat::P0, CardDefId(1));
        }
        for _ in 0..p1_copies {
            move_def_deck_to_bench(&mut st, &spec, Seat::P1, CardDefId(1));
        }
        st.apply_action(&spec, Action::Attack { attack_idx: 0 }).unwrap();
        assert_eq!(st.board[9].damage, expected, "{copies} {p1_copies} {mask:#x}");
    }
    // An ability-locked source grants nothing.
    let mut spec = expansion_spec(vec![]);
    spec.card_defs[1].passive = PassiveEffect::DamageBoostForTrait { trait_mask: 1 << 27, amount: 30 };
    spec.card_defs[3].passive = PassiveEffect::LockAbilitiesByFilter { filter: BoardFilter::HasSpecies(12) };
    let mut st = ready_main_state(&spec, 3);
    move_def_deck_to_bench(&mut st, &spec, Seat::P0, CardDefId(1));
    let stadium = take_from_deck(&mut st, &spec, Seat::P0, 3);
    st.play_stadium(&spec, Seat::P0, stadium);
    st.apply_action(&spec, Action::Attack { attack_idx: 0 }).unwrap();
    assert_eq!(st.board[9].damage, 20);
}

#[test]
fn m6a_prevent_bench_damage_to_self_only_on_bench() {
    let mut spec = expansion_spec(vec![Instr::BenchSnipeDamage { damage: 30 }]);
    spec.card_defs[1].passive = PassiveEffect::PreventBenchDamageToSelf;
    let mut st = ready_main_state(&spec, 3);
    let bench = move_def_deck_to_bench(&mut st, &spec, Seat::P1, CardDefId(1));
    run_main_program(&mut st, &spec);
    st.apply_action(&spec, Action::ChooseSlot { slot: bench as u8 }).unwrap();
    assert_eq!(st.board[bench].damage, 0);
    st.swap_active_with_bench(Seat::P1, bench);
    run_main_program(&mut st, &spec);
    st.apply_action(&spec, Action::ChooseSlot { slot: 9 }).unwrap();
    assert_eq!(st.board[9].damage, 30, "no protection while Active");
    st.verify_invariants().unwrap();
}

#[test]
fn m6a_evolution_energy_provides_three_and_is_discarded_at_turn_end() {
    let mut spec = expansion_spec(vec![]);
    spec.card_defs[4].energy_provision = crate::spec::EnergyProvision::EvolutionTripleColorlessEndOfTurnDiscard;
    let mut st = ready_main_state(&spec, 3);
    move_def_deck_to_hand(&mut st, &spec, Seat::P0, CardDefId(4));
    move_def_deck_to_hand(&mut st, &spec, Seat::P0, CardDefId(6));
    st.apply_action(&spec, Action::AttachEnergy { def_id: CardDefId(4), slot: 0 }).unwrap();
    let colorless = Element::Colorless as usize;
    assert_eq!(st.attached_energy_pool(&spec, 0)[colorless], 1);
    st.apply_action(&spec, Action::Evolve { def_id: CardDefId(6), slot: 0 }).unwrap();
    assert_eq!(st.attached_energy_pool(&spec, 0)[colorless], 3);
    assert_eq!(st.attached_energy_units(&spec, 0), 3);
    let discard = st.piles[discard_pile(Seat::P0)].len;
    st.apply_action(&spec, Action::EndTurn).unwrap();
    st.advance(&spec);
    assert_eq!(st.active_seat(), Seat::P1);
    assert!(!st.slot_has_attached_energy(&spec, 0, false));
    assert_eq!(st.piles[discard_pile(Seat::P0)].len, discard + 1);
    let tail = st.piles[discard_pile(Seat::P0)].tail;
    assert_eq!(spec.def_id_of(CardId(tail)), CardDefId(4));
    st.verify_invariants().unwrap();
}

#[test]
fn m6a_hand_bench_condition_benches_a_non_basic_creature() {
    let mut spec = expansion_spec(vec![]);
    spec.card_defs[6].hand_bench_condition = Some(Condition::HasBoardMatching {
        seat: RelSeat::Actor,
        filter: BoardFilter::HasTrait(1 << 27),
    });
    let mut st = ready_main_state(&spec, 3);
    move_def_deck_to_hand(&mut st, &spec, Seat::P0, CardDefId(6));
    let play = Action::PlayBasicToBench { def_id: CardDefId(6) };
    assert!(st.legal_actions(&spec).contains(&play));
    st.apply_action(&spec, play).unwrap();
    let slot = bench_slot(Seat::P0, 0);
    assert_eq!(spec.def_id_of(CardId(st.board[slot].root_card)), CardDefId(6));
    assert_eq!(st.board[slot].turn_entered, 3);
    assert_eq!(st.board[slot].evo_head, NONE_U8);
    assert_eq!(st.phase(), Phase::Main);
    st.verify_invariants().unwrap();

    // Condition false, or full Bench: not legal.
    let mut off = spec.clone();
    off.card_defs[0].trait_mask = 0;
    let mut st = ready_main_state(&off, 3);
    move_def_deck_to_hand(&mut st, &off, Seat::P0, CardDefId(6));
    assert!(!st.legal_actions(&off).contains(&play));
    let mut st = ready_main_state(&spec, 3);
    move_def_deck_to_hand(&mut st, &spec, Seat::P0, CardDefId(6));
    for id in [1, 1, 1, 1, 0] {
        move_def_deck_to_bench(&mut st, &spec, Seat::P0, CardDefId(id));
    }
    assert!(!st.legal_actions(&spec).contains(&play));

    // Admission: Basic hosts and hidden-information predicates are rejected.
    let mut defs = spec.card_defs.clone();
    defs[0].hand_bench_condition = Some(Condition::StadiumInPlay);
    let deck = [0, 1, 1, 2, 1, 2, 3, 4, 5, 6, 0, 1, 1, 1].map(CardDefId);
    assert!(MatchSpec::new(test_format(), defs, &deck, &deck).is_err());
    let mut defs = spec.card_defs.clone();
    defs[6].hand_bench_condition = Some(Condition::HasZoneMatching {
        seat: RelSeat::Opponent,
        zone: PickZone::Hand,
        filter: CardFilter::Any,
        min: 1,
    });
    assert!(MatchSpec::new(test_format(), defs, &deck, &deck).is_err());
}

#[test]
fn m6a_admission_bounds_and_opcode_budget() {
    let rest = TopDeckRest::Bottom;
    let new_ops = [
        Instr::BottomDeckPick { look: 3, min: 0, max: 1, filter: CardFilter::Any, rest_dest: rest, reveal_public: false },
        Instr::DiscardTools { seat: RelSeat::Actor, both_players: false, min: 0, max: 1 },
        Instr::DiscardOwnBoardEnergy { max: 1, basic_only: false },
        Instr::SwitchOwnMatchingBenchToActive { filter: BoardFilter::Any, poison_new_active: false },
        Instr::MoveOppDamageCounters { max_counters: 1 },
        Instr::HealSlotAndDiscardAttachedEnergy { seat: RelSeat::Actor, filter: BoardFilter::Any, return_to_hand: false },
        Instr::DrawUntilHandSize { count: 5 },
        Instr::HealBoard { seat: RelSeat::Actor, amount: 50 },
        Instr::MoveHostEnergyToBench { basic_only: false },
        Instr::PlaceCountersOnEachOppSlot { counters: 1 },
        Instr::SelfAttackDamage { damage: 20 },
        Instr::DealRawActiveDamage { base: 70, ignore_defender_effects: false },
    ];
    let mut ids: Vec<u8> = new_ops.iter().map(Instr::opcode_id).collect();
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(ids, (41..53).collect::<Vec<u8>>());
    assert_eq!(Instr::OPCODE_COUNT, 100);
    assert!(try_expansion_spec(new_ops.to_vec()).is_ok());
    assert_eq!(new_ops[0].visibility(), crate::Visibility::Hidden);
    assert_eq!(new_ops[6].visibility(), crate::Visibility::Hidden);
    for bad in [
        Instr::BottomDeckPick { look: 2, min: 0, max: 3, filter: CardFilter::Any, rest_dest: rest, reveal_public: false },
        Instr::BottomDeckPick { look: 2, min: 2, max: 1, filter: CardFilter::Any, rest_dest: rest, reveal_public: false },
        Instr::DiscardTools { seat: RelSeat::Actor, both_players: true, min: 0, max: 0 },
        Instr::DiscardTools { seat: RelSeat::Actor, both_players: true, min: 2, max: 1 },
        Instr::DiscardOwnBoardEnergy { max: 0, basic_only: true },
        Instr::MoveOppDamageCounters { max_counters: 0 },
        Instr::DrawUntilHandSize { count: 0 },
        Instr::HealBoard { seat: RelSeat::Actor, amount: 0 },
        Instr::PlaceCountersOnEachOppSlot { counters: 0 },
        Instr::SelfAttackDamage { damage: 0 },
    ] {
        assert!(try_expansion_spec(vec![bad]).is_err(), "{bad:?}");
    }
}
