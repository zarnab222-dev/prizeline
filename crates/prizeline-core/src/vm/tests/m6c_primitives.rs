//! M6c surgical micro-primitive regressions.

use super::*;

// --- M6c surgical micro-primitives --------------------------------------------------

#[test]
fn m6c_top_and_bottom_deck_pick_reveal_public_exposes_only_chosen_card() {
    for from_bottom in [false, true] {
        let instr = if from_bottom {
            Instr::BottomDeckPick {
                look: 3,
                min: 0,
                max: 1,
                filter: CardFilter::BasicEnergy,
                rest_dest: TopDeckRest::ShuffleIntoDeck,
                reveal_public: true,
            }
        } else {
            Instr::TopDeckPick {
                look: 3,
                min: 0,
                max: 1,
                filter: CardFilter::BasicEnergy,
                rest_dest: TopDeckRest::ShuffleIntoDeck,
                reveal_public: true,
                dest: PickDest::ActorHand,
            }
        };
        let spec = expansion_spec(vec![instr]);
        let mut st = ready_main_state(&spec, 3);
        let e = take_from_deck(&mut st, &spec, Seat::P0, 2);
        if from_bottom {
            st.push_pile_back(deck_pile(Seat::P0), e, Zone::Deck, 0);
        } else {
            st.push_pile_front(deck_pile(Seat::P0), e, Zone::Deck, 0);
        }
        run_main_program(&mut st, &spec);
        assert_eq!(st.prompt_kind(), PromptKind::VmChooseCardDef);
        assert_opp_noninterference(&st, &spec, Seat::P1);
        st.apply_action(&spec, Action::ChooseCardDef { def_id: CardDefId(2) }).unwrap();
        assert_eq!(st.phase(), Phase::AwaitChance);
        assert_eq!(st.player_view(&spec, Seat::P1).opp_revealed_hand, [CardDefId(2)]);
        st.apply_chance(&spec, 0).unwrap();
        assert_eq!(st.phase(), Phase::Main);
        assert_eq!(st.player_view(&spec, Seat::P1).opp_revealed_hand, [CardDefId(2)]);
        assert_opp_noninterference(&st, &spec, Seat::P1);
        st.verify_invariants().unwrap();
    }
}

#[test]
fn m6c_discard_tools_min_one_and_return_attached_energy_to_hand() {
    let spec = expansion_spec(vec![Instr::DiscardTools {
        seat: RelSeat::Opponent,
        both_players: true,
        min: 1,
        max: 2,
    }]);
    let mut st = ready_main_state(&spec, 3);
    attach_from_deck(&mut st, &spec, Seat::P0, 5, 0);
    attach_from_deck(&mut st, &spec, Seat::P1, 5, 9);
    run_main_program(&mut st, &spec);
    // min = 1 forbids Done before first discard.
    assert!(!st.legal_actions(&spec).contains(&Action::Done));
    st.apply_action(&spec, Action::ChooseSlot { slot: 9 }).unwrap();
    assert!(st.legal_actions(&spec).contains(&Action::Done));
    st.apply_action(&spec, Action::Done).unwrap();
    assert_eq!(st.phase(), Phase::Main);
    assert!(st.slot_has_tool(0) && !st.slot_has_tool(9));
    st.verify_invariants().unwrap();

    // HealSlotAndDiscardAttachedEnergy with return_to_hand: true returns Energy to owner hand.
    let spec_heal = expansion_spec(vec![Instr::HealSlotAndDiscardAttachedEnergy {
        seat: RelSeat::Actor,
        filter: BoardFilter::DamagedWithTrait(1 << 27),
        return_to_hand: true,
    }]);
    let mut st_h = ready_main_state(&spec_heal, 3);
    attach_from_deck(&mut st_h, &spec_heal, Seat::P0, 2, 0);
    st_h.board[0].damage = 60;
    let hand_before = st_h.piles[hand_pile(Seat::P0)].len;
    let disc_before = st_h.piles[discard_pile(Seat::P0)].len;
    run_main_program(&mut st_h, &spec_heal);
    st_h.apply_action(&spec_heal, Action::ChooseSlot { slot: 0 }).unwrap();
    assert_eq!(st_h.board[0].damage, 0);
    assert_eq!(st_h.piles[hand_pile(Seat::P0)].len, hand_before + 1);
    assert_eq!(st_h.piles[discard_pile(Seat::P0)].len, disc_before);
    assert!(!st_h.slot_has_attached_energy(&spec_heal, 0, false));
    st_h.verify_invariants().unwrap();
}

#[test]
fn m6c_same_species_bench_attach_to_host_and_move_host_energy() {
    // SameSpeciesAsSource -> ActorBench puts matching Basic from discard onto Bench.
    let spec = expansion_spec(vec![Instr::PickFromZone {
        zone_owner: RelSeat::Actor,
        src: PickZone::Discard,
        filter: CardFilter::SameSpeciesAsSource,
        min: 0,
        max: 2,
        distinct_elements: false,
        dest: PickDest::ActorBench,
        reveal_public: false,
    }]);
    let mut st = ready_main_state(&spec, 3);
    let copy0 = take_from_deck(&mut st, &spec, Seat::P0, 0);
    let other = take_from_deck(&mut st, &spec, Seat::P0, 1);
    st.push_pile_back(discard_pile(Seat::P0), copy0, Zone::Discard, REVEAL_PUBLIC);
    st.push_pile_back(discard_pile(Seat::P0), other, Zone::Discard, REVEAL_PUBLIC);
    run_main_program(&mut st, &spec);
    assert_eq!(
        st.legal_actions(&spec).as_slice(),
        &[Action::Done, Action::ChooseCardDef { def_id: CardDefId(0) }]
    );
    st.apply_action(&spec, Action::ChooseCardDef { def_id: CardDefId(0) }).unwrap();
    assert_eq!(st.bench_count(Seat::P0), 1);
    st.verify_invariants().unwrap();

    // PickDest::AttachToHost + MoveHostEnergyToBench.
    let spec2 = expansion_spec(vec![
        Instr::PickFromZone {
            zone_owner: RelSeat::Actor,
            src: PickZone::Hand,
            filter: CardFilter::BasicEnergy,
            min: 1,
            max: 1,
            distinct_elements: false,
            dest: PickDest::AttachToHost,
            reveal_public: false,
        },
        Instr::MoveHostEnergyToBench { basic_only: true },
    ]);
    let mut st2 = ready_main_state(&spec2, 3);
    let e = take_from_deck(&mut st2, &spec2, Seat::P0, 2);
    st2.push_pile_back(hand_pile(Seat::P0), e, Zone::Hand, REVEAL_P0);
    let b = move_def_deck_to_bench(&mut st2, &spec2, Seat::P0, CardDefId(1));
    run_main_program(&mut st2, &spec2);
    st2.apply_action(&spec2, Action::ChooseCardDef { def_id: CardDefId(2) }).unwrap();
    assert!(st2.slot_has_attached_energy(&spec2, 0, false));
    st2.apply_action(&spec2, Action::ChooseCardDef { def_id: CardDefId(2) }).unwrap();
    assert_eq!(st2.legal_actions(&spec2).as_slice(), &[Action::ChooseSlot { slot: b as u8 }]);
    st2.apply_action(&spec2, Action::ChooseSlot { slot: b as u8 }).unwrap();
    assert!(!st2.slot_has_attached_energy(&spec2, 0, false));
    assert!(st2.slot_has_attached_energy(&spec2, b, false));
    st2.verify_invariants().unwrap();
}

#[test]
fn m6c_draw_until_heal_board_self_damage_raw_damage_and_opp_scales() {
    let mut spec = expansion_spec(vec![
        Instr::DrawUntilHandSize { count: 4 },
        Instr::HealBoard { seat: RelSeat::Actor, amount: 30 },
        Instr::SelfAttackDamage { damage: 20 },
        Instr::DealRawActiveDamage { base: 70, ignore_defender_effects: false },
    ]);
    // Give defender Fire weakness (would double 70 -> 140 if W/R were applied).
    spec.card_defs[0].weakness = Some(Element::Fire);
    spec.card_defs[1].resistance = Some(Element::Fire);
    let mut st = ready_main_state(&spec, 3);
    let b = move_def_deck_to_bench(&mut st, &spec, Seat::P0, CardDefId(1));
    st.board[0].damage = 50;
    st.board[b].damage = 40;
    run_main_program(&mut st, &spec);
    assert_eq!(st.piles[hand_pile(Seat::P0)].len, 4);
    assert_eq!(st.board[0].damage, 40, "50 - 30 heal + 20 recoil");
    assert_eq!(st.board[b].damage, 10, "40 - 30 heal");
    assert_eq!(st.board[9].damage, 70, "raw damage ignores Weakness");
    st.verify_invariants().unwrap();

    // OppActiveAttachedEnergy + OppWeaknessOverrideTo + DamageBoostForTraitExcludingSelf.
    let mut spec2 = expansion_spec(vec![Instr::DealScaledDamage {
        base: 10,
        per_unit: 30,
        scale: DamageScale::OppActiveAttachedEnergy,
        ignore_defender_effects: false,
    }]);
    spec2.card_defs[0].attacks[0].as_mut().unwrap().program = Some(ProgramId(0));
    spec2.card_defs[0].element = Element::Psychic;
    spec2.card_defs[1].element = Element::Dragon;
    spec2.card_defs[1].hp = 250;
    spec2.card_defs[1].trait_mask = 1 << 27;
    spec2.card_defs[0].passive = PassiveEffect::OppWeaknessOverrideTo {
        target_element: Element::Dragon,
        new_weakness: Element::Psychic,
    };
    spec2.card_defs[1].passive = PassiveEffect::DamageBoostForTraitExcludingSelf {
        trait_mask: 1 << 27,
        amount: 20,
    };
    let mut st2 = ready_main_state(&spec2, 3);
    let b0 = move_def_deck_to_bench(&mut st2, &spec2, Seat::P0, CardDefId(1));
    let b1 = move_def_deck_to_bench(&mut st2, &spec2, Seat::P1, CardDefId(1));
    st2.swap_active_with_bench(Seat::P1, b1);
    attach_from_deck(&mut st2, &spec2, Seat::P1, 2, 9);
    attach_from_deck(&mut st2, &spec2, Seat::P1, 4, 9);
    assert_ne!(b0, 0);
    // Active P0 (species 11, trait 1<<27, Psychic) gets +20 from bench species 12 (different species),
    // base 10 + 30*2 = 70, +20 = 90, x2 Psychic weakness from OppWeaknessOverrideTo = 180!
    st2.apply_action(&spec2, Action::Attack { attack_idx: 0 }).unwrap();
    assert_eq!(st2.board[9].damage, 180);
    st2.verify_invariants().unwrap();
}

#[test]
fn m6c_prevent_attack_and_ability_effects_and_each_opp_slot_counters() {
    let mut spec = expansion_spec(vec![Instr::PlaceCountersOnEachOppSlot { counters: 2 }]);
    spec.card_defs[0].attacks[0].as_mut().unwrap().program = Some(ProgramId(0));
    spec.card_defs[1].passive = PassiveEffect::PreventOppAttackAndAbilityEffects;
    let mut st = ready_main_state(&spec, 3);
    let b_shield = move_def_deck_to_bench(&mut st, &spec, Seat::P1, CardDefId(1));
    let b_plain = move_def_deck_to_bench(&mut st, &spec, Seat::P1, CardDefId(0));
    st.apply_action(&spec, Action::Attack { attack_idx: 0 }).unwrap();
    assert_eq!(st.board[9].damage, 20);
    assert_eq!(st.board[b_plain].damage, 20);
    assert_eq!(st.board[b_shield].damage, 0, "shielded bench takes 0 counters");
    st.verify_invariants().unwrap();

    // Ability targeting a PreventOppAttackAndAbilityEffects opponent is blocked,
    // while a Trainer (Supporter) is NOT blocked.
    let mut spec_ab = expansion_spec(vec![Instr::PlaceCountersOnChosenOppSlot { counters: 3 }]);
    spec_ab.card_defs[0].ability = Some(AbilityDef {
        program: Some(ProgramId(0)),
        ..AbilityDef::new(SimpleEffect::Draw { count: 0 })
    });
    spec_ab.card_defs[1].passive = PassiveEffect::PreventOppAttackAndAbilityEffects;
    let mut st_ab = ready_main_state(&spec_ab, 3);
    let b_sh = move_def_deck_to_bench(&mut st_ab, &spec_ab, Seat::P1, CardDefId(1));
    st_ab.apply_action(&spec_ab, Action::UseAbility { slot: 0 }).unwrap();
    st_ab.apply_action(&spec_ab, Action::ChooseSlot { slot: b_sh as u8 }).unwrap();
    assert_eq!(st_ab.board[b_sh].damage, 0, "ability counters blocked by Hide 'n' Sneak");
    st_ab.verify_invariants().unwrap();
}

#[test]
fn m6c_new_filters_conditions_and_hand_bench_has_ability() {
    let mut spec = expansion_spec(vec![Instr::SwitchOwnMatchingBenchToActive {
        filter: BoardFilter::BenchOfElementExcludingSourceSpecies(Element::Fire),
        poison_new_active: false,
    }]);
    spec.card_defs[0].ability = Some(AbilityDef {
        program: Some(ProgramId(0)),
        ..AbilityDef::new(SimpleEffect::Draw { count: 0 })
    });
    // Give def 0 hand_bench_condition and P1 Active PreventDamageFromOppWithAbility.
    spec.card_defs[6].hand_bench_condition = Some(Condition::StadiumInPlay);
    spec.card_defs[1].passive = PassiveEffect::PreventDamageFromOppWithAbility;
    let mut st = ready_main_state(&spec, 3);
    let b_same = move_def_deck_to_bench(&mut st, &spec, Seat::P0, CardDefId(0));
    let b_diff = move_def_deck_to_bench(&mut st, &spec, Seat::P0, CardDefId(6));
    assert!(st.slot_matches_board_filter(&spec, b_same, BoardFilter::BenchWithTrait(1 << 27)));
    assert!(st.slot_matches_board_filter(&spec, b_diff, BoardFilter::BenchHasSpecies(22)));
    assert!(!st.eval_condition(&spec, Seat::P0, Some(0), 0, Condition::HostDamaged));
    st.board[0].damage = 10;
    assert!(st.eval_condition(&spec, Seat::P0, Some(0), 0, Condition::HostDamaged));
    assert!(st.eval_condition(&spec, Seat::P0, None, 0, Condition::HandSizeBelow(5)));
    // SwitchOwnMatchingBenchToActive excludes species 11 (b_same), offers only species 22 (b_diff).
    st.apply_action(&spec, Action::UseAbility { slot: 0 }).unwrap();
    assert_eq!(st.legal_actions(&spec).as_slice(), &[Action::ChooseSlot { slot: b_diff as u8 }]);
    st.apply_action(&spec, Action::ChooseSlot { slot: b_diff as u8 }).unwrap();
    // Now def 6 (hand_bench_condition = Some) is Active; P1 swaps def 1 (PreventDamageFromOppWithAbility) to Active.
    let p1_wall = move_def_deck_to_bench(&mut st, &spec, Seat::P1, CardDefId(1));
    st.swap_active_with_bench(Seat::P1, p1_wall);
    st.apply_action(&spec, Action::Attack { attack_idx: 0 }).unwrap();
    assert_eq!(st.board[9].damage, 0, "hand_bench_condition counts as an Ability for PreventDamageFromOppWithAbility");
    st.verify_invariants().unwrap();
}

#[test]
fn m6c_audit_host_incarnation_shielded_energy_move_and_public_return() {
    // 1a. SwitchActive(Actor) swaps Active with Bench: SelfAttackDamage must follow original
    // host onto Bench (NOT hit the incoming Active!).
    let spec_sw = expansion_spec(vec![
        Instr::SwitchActive { seat: RelSeat::Actor },
        Instr::SelfAttackDamage { damage: 40 },
    ]);
    let mut st_sw = ready_main_state(&spec_sw, 3);
    let b = move_def_deck_to_bench(&mut st_sw, &spec_sw, Seat::P0, CardDefId(1));
    run_main_program(&mut st_sw, &spec_sw);
    st_sw.apply_action(&spec_sw, Action::ChooseSlot { slot: b as u8 }).unwrap();
    assert_eq!(st_sw.board[0].damage, 0, "incoming Active must not take old host recoil");
    assert_eq!(st_sw.board[b].damage, 40, "original host on Bench takes its own recoil");
    st_sw.verify_invariants().unwrap();

    // 1b. BounceOrShuffleHost clears host and promotes replacement: SelfAttackDamage skips.
    let mut spec_b = expansion_spec(vec![
        Instr::BounceOrShuffleHost { to_deck: false },
        Instr::SelfAttackDamage { damage: 40 },
    ]);
    spec_b.card_defs[0].attacks[0].as_mut().unwrap().program = Some(ProgramId(0));
    let mut st_b = ready_main_state(&spec_b, 3);
    let b1 = move_def_deck_to_bench(&mut st_b, &spec_b, Seat::P0, CardDefId(1));
    st_b.apply_action(&spec_b, Action::Attack { attack_idx: 0 }).unwrap();
    st_b.apply_action(&spec_b, Action::ChooseSlot { slot: b1 as u8 }).unwrap();
    assert_eq!(st_b.board[0].damage, 0, "promoted replacement must not take bounced host recoil");
    st_b.verify_invariants().unwrap();

    // 2. MoveOppActiveEnergyToBench skips shielded opponent Bench and never detaches Energy.
    let mut spec_mv = expansion_spec(vec![Instr::MoveOppActiveEnergyToBench]);
    spec_mv.card_defs[0].attacks[0].as_mut().unwrap().program = Some(ProgramId(0));
    spec_mv.card_defs[1].passive = PassiveEffect::PreventOppAttackAndAbilityEffects;
    let mut st_mv = ready_main_state(&spec_mv, 3);
    let sh_b = move_def_deck_to_bench(&mut st_mv, &spec_mv, Seat::P1, CardDefId(1));
    attach_from_deck(&mut st_mv, &spec_mv, Seat::P1, 2, 9);
    st_mv.apply_action(&spec_mv, Action::Attack { attack_idx: 0 }).unwrap();
    assert!(st_mv.slot_has_attached_energy(&spec_mv, 9, false), "Energy stays on Active");
    assert!(!st_mv.slot_has_attached_energy(&spec_mv, sh_b, false), "shielded Bench untouched");
    st_mv.verify_invariants().unwrap();

    // 3. HealSlotAndDiscardAttachedEnergy { return_to_hand: true } exposes returned Energy
    // publicly in opp_revealed_hand and keeps it fixed in hand across opponent resampling.
    let spec_ret = expansion_spec(vec![Instr::HealSlotAndDiscardAttachedEnergy {
        seat: RelSeat::Actor,
        filter: BoardFilter::Any,
        return_to_hand: true,
    }]);
    let mut st_ret = ready_main_state(&spec_ret, 3);
    attach_from_deck(&mut st_ret, &spec_ret, Seat::P0, 2, 0);
    st_ret.board[0].damage = 50;
    run_main_program(&mut st_ret, &spec_ret);
    st_ret.apply_action(&spec_ret, Action::ChooseSlot { slot: 0 }).unwrap();
    assert_eq!(st_ret.player_view(&spec_ret, Seat::P1).opp_revealed_hand, [CardDefId(2)]);
    assert_opp_noninterference(&st_ret, &spec_ret, Seat::P1);
    st_ret.verify_invariants().unwrap();
}

#[test]
fn m7a_admission_opcodes_53_to_59_and_validation() {
    assert_eq!(std::mem::size_of::<MatchState>(), 2816);
    assert_eq!(std::mem::align_of::<MatchState>(), 64);
    let new_ops = [
        Instr::CopyBenchAttack { filter: BoardFilter::Any },
        Instr::MoveOwnEnergyToHost { switch_host_to_active: true },
        Instr::MoveHostEnergy {
            min: 1,
            max: 2,
            filter: CardFilter::EnergyProviding(Element::Water),
            to_hand: false,
            to_deck: true,
        },
        Instr::AttachToDistinctTargets {
            src: PickZone::Deck,
            card_filter: CardFilter::BasicEnergyOfElement(Element::Darkness),
            board_filter: BoardFilter::HasElement(Element::Darkness),
            min_targets: 1,
            max_targets: 2,
            counters_on_attached: 0,
            poison_if_active: true,
            heal_amount: 0,
        },
        Instr::DiscardTopDeck { seat: RelSeat::Opponent, count: 1 },
        Instr::DiscardRandomHand { seat: RelSeat::Opponent, count: 2 },
        Instr::MultiplyOppCounters { min_targets: 0, max_targets: 2, multiplier: 2 },
    ];
    let mut ids: Vec<u8> = new_ops.iter().map(Instr::opcode_id).collect();
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(ids, (53..60).collect::<Vec<u8>>());
    assert_eq!(Instr::OPCODE_COUNT, 100);
    assert!(try_expansion_spec(new_ops.to_vec()).is_ok());

    for bad in [
        Instr::MoveHostEnergy {
            min: 2,
            max: 1,
            filter: CardFilter::BasicEnergy,
            to_hand: false,
            to_deck: false,
        },
        Instr::MoveHostEnergy {
            min: 0,
            max: 0,
            filter: CardFilter::BasicEnergy,
            to_hand: false,
            to_deck: false,
        },
        Instr::MoveHostEnergy {
            min: 1,
            max: 1,
            filter: CardFilter::BasicEnergy,
            to_hand: true,
            to_deck: true,
        },
        Instr::AttachToDistinctTargets {
            src: PickZone::Deck,
            card_filter: CardFilter::BasicEnergy,
            board_filter: BoardFilter::Any,
            min_targets: 0,
            max_targets: 0,
            counters_on_attached: 0,
            poison_if_active: false,
            heal_amount: 0,
        },
        Instr::AttachToDistinctTargets {
            src: PickZone::Hand,
            card_filter: CardFilter::BasicEnergy,
            board_filter: BoardFilter::Any,
            min_targets: 2,
            max_targets: 1,
            counters_on_attached: 0,
            poison_if_active: false,
            heal_amount: 0,
        },
        Instr::DiscardTopDeck { seat: RelSeat::Actor, count: 0 },
        Instr::DiscardRandomHand { seat: RelSeat::Opponent, count: 0 },
        Instr::MultiplyOppCounters { min_targets: 0, max_targets: 0, multiplier: 2 },
        Instr::MultiplyOppCounters { min_targets: 0, max_targets: 2, multiplier: 1 },
        Instr::TopDeckPick {
            look: 4,
            min: 0,
            max: 2,
            filter: CardFilter::Any,
            dest: PickDest::ActorDiscard,
            rest_dest: TopDeckRest::Bottom,
            reveal_public: true,
        },
        Instr::ChooseMode {
            count: 2,
            jump_targets: [1, 1, 0],
            mode_conds: [None, None, Some(Condition::StadiumInPlay)],
        },
    ] {
        assert!(try_expansion_spec(vec![bad]).is_err(), "{bad:?}");
    }
}

#[test]
fn m7a_combined_two_card_stadium_play_replace_discard_and_canonical_order() {
    let mut left_def = trainer_card(4, 90, TrainerKind::Stadium, None);
    left_def.is_combined_stadium = true;
    left_def.passive = PassiveEffect::LockAbilitiesByFilter {
        filter: BoardFilter::Evolution,
    };
    let mut right_def = trainer_card(5, 90, TrainerKind::Stadium, None);
    right_def.is_combined_stadium = true;
    right_def.passive = left_def.passive;
    let mut stage1 = base_creature(6, 22, Stage::Stage1, Element::Fire, 200);
    stage1.evolves_from_species = Some(11);
    stage1.ability = Some(AbilityDef::new(SimpleEffect::Draw { count: 1 }));
    let mut basic0 = base_creature(0, 11, Stage::Basic, Element::Fire, 180);
    basic0.ability = Some(AbilityDef::new(SimpleEffect::Draw { count: 1 }));
    let defs = vec![
        basic0,
        base_creature(1, 12, Stage::Basic, Element::Water, 180),
        CardDef::basic_energy(CardDefId(2), 13, Element::Fire),
        trainer_card(3, 14, TrainerKind::Stadium, None),
        left_def,
        right_def,
        stage1,
    ];
    let deck = [0, 1, 2, 3, 4, 4, 5, 6, 0, 1, 1, 1, 2, 2].map(CardDefId);
    let spec = MatchSpec::with_programs(
        test_format(),
        defs,
        vec![CompiledProgram::from_instrs(
            vec![],
            vec![Instr::DiscardStadium, Instr::Halt],
        )],
        &deck,
        &deck,
    )
    .unwrap();

    let mut st = ready_main_state(&spec, 3);
    let left1 = take_from_deck(&mut st, &spec, Seat::P0, 4);
    let left2 = take_from_deck(&mut st, &spec, Seat::P0, 4);
    st.push_pile_back(hand_pile(Seat::P0), left1, Zone::Hand, reveal_bit_for(Seat::P0));
    st.push_pile_back(hand_pile(Seat::P0), left2, Zone::Hand, reveal_bit_for(Seat::P0));
    // Only two copies of Left half (no Right half) -> cannot play combined Stadium.
    assert!(!st.legal_actions(&spec).contains(&Action::PlayTrainer { def_id: CardDefId(4) }));
    assert!(!st.legal_actions(&spec).contains(&Action::PlayTrainer { def_id: CardDefId(5) }));

    let right = take_from_deck(&mut st, &spec, Seat::P0, 5);
    st.push_pile_back(hand_pile(Seat::P0), right, Zone::Hand, reveal_bit_for(Seat::P0));
    // Both halves in hand -> canonical lower def_id (4) is legal, higher (5) is not duplicated.
    assert!(st.legal_actions(&spec).contains(&Action::PlayTrainer { def_id: CardDefId(4) }));
    assert!(!st.legal_actions(&spec).contains(&Action::PlayTrainer { def_id: CardDefId(5) }));

    // Evolve P0 Active (def 0 -> def 6 Stage1) to observe Evolution ability lock.
    let evo = take_from_deck(&mut st, &spec, Seat::P0, 6);
    st.evolve_slot(&spec, 0, evo);
    assert!(st.legal_actions(&spec).contains(&Action::UseAbility { slot: 0 }));

    st.apply_action(&spec, Action::PlayTrainer { def_id: CardDefId(4) }).unwrap();
    assert_eq!(st.header.stadium_card, left1.0);
    assert_eq!(st.cards[left1.0 as usize].next, right.0);
    assert_eq!(st.cards[right.0 as usize].zone, Zone::Stadium as u8);
    assert!(!st.legal_actions(&spec).contains(&Action::UseAbility { slot: 0 }));
    st.verify_invariants().unwrap();

    // DiscardStadium removes BOTH halves to owner's Discard and restores Evolution ability.
    run_main_program(&mut st, &spec);
    assert_eq!(st.header.stadium_card, NONE_U8);
    assert_eq!(st.cards[left1.0 as usize].zone, Zone::Discard as u8);
    assert_eq!(st.cards[right.0 as usize].zone, Zone::Discard as u8);
    assert!(st.legal_actions(&spec).contains(&Action::UseAbility { slot: 0 }));
    st.verify_invariants().unwrap();
}

#[test]
fn m7a_basic_energy_provides_double_and_post_wr_damage_reductions() {
    let mut spec = expansion_spec(vec![
        Instr::DealScaledDamage {
            base: 0,
            per_unit: 30,
            scale: DamageScale::OwnBoardEnergyOfTwoElements(Element::Grass, Element::Fire),
            ignore_defender_effects: false,
        },
        Instr::ApplyHostLock {
            kind: HostLockKind::ReduceDamageTaken(30),
            turns_ahead: 2,
        },
    ]);
    // Def 2 = Basic Grass Energy, Def 4 = Special Grass Energy (must NOT be doubled).
    spec.card_defs[2] = CardDef::basic_energy(CardDefId(2), 13, Element::Grass);
    spec.card_defs[4] = special_energy(4, 15, Element::Grass);
    // Def 1 = passive BasicEnergyProvidesDouble(Grass).
    spec.card_defs[1].passive = PassiveEffect::BasicEnergyProvidesDouble(Element::Grass);
    spec.card_defs[0].attacks[0].as_mut().unwrap().program = Some(ProgramId(0));
    spec.card_defs[0].hp = 300;
    let mut st = ready_main_state(&spec, 3);
    let b1 = move_def_deck_to_bench(&mut st, &spec, Seat::P0, CardDefId(1));
    let b2 = move_def_deck_to_bench(&mut st, &spec, Seat::P0, CardDefId(1));
    assert_ne!(b1, b2);
    attach_from_deck(&mut st, &spec, Seat::P0, 2, 0); // Basic Grass -> doubled to 2 (non-stacking!)
    attach_from_deck(&mut st, &spec, Seat::P0, 4, 0); // Special Grass -> stays 1
    assert_eq!(
        st.attached_energy_units(&spec, 0),
        3,
        "2 from Basic + 1 from Special, non-stacking"
    );
    // Verify ability lock suppresses BasicEnergyProvidesDouble back to 1+1 = 2.
    spec.card_defs[3].passive = PassiveEffect::LockAbilitiesByFilter {
        filter: BoardFilter::Any,
    };
    let lock_stad = take_from_deck(&mut st, &spec, Seat::P0, 3);
    st.play_stadium(&spec, Seat::P0, lock_stad);
    assert_eq!(
        st.attached_energy_units(&spec, 0),
        2,
        "ability lock suppresses BasicEnergyProvidesDouble"
    );
    st.discard_stadium(&spec);
    assert_eq!(st.attached_energy_units(&spec, 0), 3);

    // Post-W/R damage reductions: Weakness x2 first, then trait Tool (-50) + element Stadium (-30) + ReduceDamageTakenHost (-30).
    let mega_bit = 1u32 << 31;
    spec.card_defs[0].element = Element::Fire;
    spec.card_defs[0].trait_mask = mega_bit;
    spec.card_defs[0].weakness = None;
    spec.card_defs[1].element = Element::Metal;
    spec.card_defs[1].weakness = Some(Element::Fire);
    spec.card_defs[1].hp = 300;
    spec.card_defs[1].trait_mask = 0;
    spec.card_defs[5].passive = PassiveEffect::DamageReductionFromTraitIfHostWithoutTrait {
        attacker_trait: mega_bit,
        excluded_host_trait: mega_bit,
        amount: 50,
    };
    spec.card_defs[3].passive = PassiveEffect::DamageReductionForElementStadium {
        element: Element::Metal,
        amount: 30,
    };
    let p1_metal = move_def_deck_to_bench(&mut st, &spec, Seat::P1, CardDefId(1));
    st.swap_active_with_bench(Seat::P1, p1_metal);
    let vest = take_from_deck(&mut st, &spec, Seat::P1, 5);
    st.attach_card_to_slot(9, vest, Zone::AttachedTool);
    let lab = take_from_deck(&mut st, &spec, Seat::P1, 3);
    st.play_stadium(&spec, Seat::P1, lab);
    // Base damage = 30 * 3 = 90 -> x2 Fire weakness = 180 -> -50 Vest -30 Lab = 100.
    st.apply_action(&spec, Action::Attack { attack_idx: 0 }).unwrap();
    assert_eq!(st.board[9].damage, 100);
    // Now P0 Active has ReduceDamageTaken(30) for opponent's turn; P1 hits P0 for 50 -> 20.
    spec.card_defs[1].attacks[0].as_mut().unwrap().base_damage = 50;
    spec.card_defs[1].attacks[0].as_mut().unwrap().cost = EnergyCost::colorless(0);
    assert_eq!(st.phase(), Phase::Main);
    assert_eq!(st.active_seat(), Seat::P1);
    st.apply_action(&spec, Action::Attack { attack_idx: 0 }).unwrap();
    assert_eq!(
        st.board[0].damage, 20,
        "ReduceDamageTakenHost reduces opponent attack by 30"
    );
    st.verify_invariants().unwrap();
}

#[test]
fn m7a_extra_tera_active_ko_prize_choose_mode_and_multistage_devolve() {
    // 1. ExtraPrizeOnActiveKoIfTera + OppPrizesEqual(2) + hit-and-run.
    let mut spec = expansion_spec(vec![
        Instr::DealActiveDamage { base: 200 },
        Instr::SwitchActive {
            seat: RelSeat::Actor,
        },
    ]);
    spec.programs.push(CompiledProgram::from_instrs(
        vec![Condition::OppPrizesEqual(2)],
        vec![
            Instr::AddSeatLock {
                kind: EffectKind::ExtraPrizeOnActiveKoIfTera,
                turns_ahead: 1,
            },
            Instr::Halt,
        ],
    ));
    spec.card_defs[0].is_tera = true;
    spec.card_defs[0].attacks[0].as_mut().unwrap().program = Some(ProgramId(0));
    spec.card_defs[5] = trainer_card(5, 16, TrainerKind::Supporter, Some(ProgramId(1)));

    let mut st = ready_main_state(&spec, 3);
    let b = move_def_deck_to_bench(&mut st, &spec, Seat::P0, CardDefId(1));
    let _b_opp = move_def_deck_to_bench(&mut st, &spec, Seat::P1, CardDefId(1));
    // Ensure P1 has exactly 2 Prizes (test_format deals 2 Prizes by default).
    assert_eq!(st.piles[prize_pile(Seat::P1)].len, 2);
    let extra_prize_sup = take_from_deck(&mut st, &spec, Seat::P0, 5);
    st.push_pile_back(hand_pile(Seat::P0), extra_prize_sup, Zone::Hand, reveal_bit_for(Seat::P0));
    assert!(st.eval_condition(&spec, Seat::P0, None, 0, Condition::OppPrizesEqual(2)));
    st.apply_action(&spec, Action::PlayTrainer { def_id: CardDefId(5) }).unwrap();
    // Tera P0 Active KOs P1 Active (1-prize Basic) AND switches to Bench before KO check!
    // With 2 Prizes total, taking 1+1 = 2 Prizes awards all remaining Prizes immediately -> Terminal!
    let mut st_non_tera = st.snapshot();
    st.apply_action(&spec, Action::Attack { attack_idx: 0 }).unwrap();
    st.apply_action(&spec, Action::ChooseSlot { slot: b as u8 }).unwrap();
    assert_eq!(
        st.piles[prize_pile(Seat::P0)].len,
        0,
        "ExtraPrizeOnActiveKoIfTera granted +1 Prize on Tera Active KO"
    );
    assert_eq!(st.phase(), Phase::Terminal);
    st.verify_invariants().unwrap();
    // Non-Tera control: without Tera flag, same KO awards only 1 Prize (game continues!).
    spec.card_defs[0].is_tera = false;
    st_non_tera.apply_action(&spec, Action::Attack { attack_idx: 0 }).unwrap();
    st_non_tera.apply_action(&spec, Action::ChooseSlot { slot: b as u8 }).unwrap();
    assert_eq!(st_non_tera.phase(), Phase::AwaitPrompt, "non-Tera takes only 1 Prize");
    let act = st_non_tera.legal_actions(&spec).as_slice()[0];
    st_non_tera.apply_action(&spec, act).unwrap();
    if st_non_tera.phase() == Phase::AwaitPrompt {
        let act2 = st_non_tera.legal_actions(&spec).as_slice()[0];
        st_non_tera.apply_action(&spec, act2).unwrap();
    }
    assert_eq!(st_non_tera.piles[prize_pile(Seat::P0)].len, 1);
    st_non_tera.verify_invariants().unwrap();

    // 2. ChooseMode with mode_conds: auto-branches when only 1 mode is legal.
    let spec_cm = expansion_spec(vec![
        Instr::ChooseMode {
            count: 2,
            jump_targets: [1, 3, 0],
            mode_conds: [Some(Condition::StadiumInPlay), None, None],
        },
        Instr::Draw {
            seat: RelSeat::Actor,
            count: 3,
        },
        Instr::Halt,
        Instr::Draw {
            seat: RelSeat::Actor,
            count: 1,
        },
    ]);
    let mut st_cm = ready_main_state(&spec_cm, 3);
    let hand0 = st_cm.piles[hand_pile(Seat::P0)].len;
    run_main_program(&mut st_cm, &spec_cm);
    assert_eq!(st_cm.phase(), Phase::Main, "auto-branched to the single legal mode");
    assert_eq!(st_cm.piles[hand_pile(Seat::P0)].len, hand0 + 1);

    // 3. Multi-stage DevolveOwnSlot (Stage2 -> Stage1 or Basic), public hand reveal,
    // and SLOT_CANT_EVOLVE_THIS_TURN blocks AllowSameTurnEvolution stadium.
    let mut s1_def = base_creature(4, 15, Stage::Stage1, Element::Fire, 150);
    s1_def.evolves_from_species = Some(11);
    let mut s2_def = base_creature(6, 22, Stage::Stage2, Element::Fire, 230);
    s2_def.evolves_from_species = Some(15);
    let mut evo_stadium_def = trainer_card(3, 14, TrainerKind::Stadium, None);
    evo_stadium_def.passive = PassiveEffect::AllowSameTurnEvolution {
        element: Element::Fire,
    };
    let defs_dev = vec![
        base_creature(0, 11, Stage::Basic, Element::Fire, 100),
        base_creature(1, 12, Stage::Basic, Element::Water, 180),
        CardDef::basic_energy(CardDefId(2), 13, Element::Fire),
        evo_stadium_def,
        s1_def,
        trainer_card(5, 16, TrainerKind::Tool, None),
        s2_def,
    ];
    let deck_dev = [0, 1, 2, 3, 4, 5, 6, 0, 1, 1, 1, 2, 2, 4].map(CardDefId);
    let spec_dev = MatchSpec::with_programs(
        test_format(),
        defs_dev,
        vec![CompiledProgram::from_instrs(
            vec![],
            vec![Instr::DevolveOwnSlot { element: None }, Instr::Halt],
        )],
        &deck_dev,
        &deck_dev,
    )
    .unwrap();
    let mut st_dev = ready_main_state(&spec_dev, 3);
    let s1 = take_from_deck(&mut st_dev, &spec_dev, Seat::P0, 4);
    let s2 = take_from_deck(&mut st_dev, &spec_dev, Seat::P0, 6);
    st_dev.evolve_slot(&spec_dev, 0, s1);
    st_dev.evolve_slot(&spec_dev, 0, s2);
    let evo_stad = take_from_deck(&mut st_dev, &spec_dev, Seat::P0, 3);
    st_dev.play_stadium(&spec_dev, Seat::P0, evo_stad);
    run_main_program(&mut st_dev, &spec_dev);
    st_dev.apply_action(&spec_dev, Action::ChooseSlot { slot: 0 }).unwrap();
    assert_eq!(
        st_dev.legal_actions(&spec_dev).as_slice(),
        &[Action::ChooseCount { count: 1 }, Action::ChooseCount { count: 2 }]
    );
    // Devolve 2 stages (Stage2 + Stage1 both returned publicly to hand).
    st_dev.apply_action(&spec_dev, Action::ChooseCount { count: 2 }).unwrap();
    assert_eq!(spec_dev.def_id_of(CardId(st_dev.board[0].root_card)), CardDefId(0));
    assert_eq!(
        st_dev.player_view(&spec_dev, Seat::P1).opp_revealed_hand,
        [CardDefId(4), CardDefId(6)]
    );
    // Even with AllowSameTurnEvolution stadium in play, devolve blocks re-evolving this turn!
    assert!(
        !st_dev
            .legal_actions(&spec_dev)
            .contains(&Action::Evolve { def_id: CardDefId(4), slot: 0 })
    );
    assert_opp_noninterference(&st_dev, &spec_dev, Seat::P1);
    st_dev.verify_invariants().unwrap();
}

#[test]
fn m7a_top_deck_pick_attach_and_shuffle_to_bottom_noninterference() {
    let spec = expansion_spec(vec![Instr::TopDeckPick {
        look: 4,
        min: 0,
        max: 4,
        filter: CardFilter::BasicEnergy,
        dest: PickDest::AttachToChosenActorSlots,
        rest_dest: TopDeckRest::ShuffleToBottom,
        reveal_public: true,
    }]);
    let mut st = ready_main_state(&spec, 3);
    let bench = move_def_deck_to_bench(&mut st, &spec, Seat::P0, CardDefId(1));
    let e = take_from_deck(&mut st, &spec, Seat::P0, 2);
    st.push_pile_front(deck_pile(Seat::P0), e, Zone::Deck, 0);
    let deck_before = st.piles[deck_pile(Seat::P0)].len;
    run_main_program(&mut st, &spec);
    // Stage 1: choose Energy def 2.
    assert_opp_noninterference(&st, &spec, Seat::P1);
    st.apply_action(&spec, Action::ChooseCardDef { def_id: CardDefId(2) }).unwrap();
    // Stage 2: choose bench slot to attach Energy.
    assert_opp_noninterference(&st, &spec, Seat::P1);
    st.apply_action(&spec, Action::ChooseSlot { slot: bench as u8 }).unwrap();
    // Stage 1 again: stop with Done -> remaining 3 looked-at cards enter ShuffleHandToBottom.
    st.apply_action(&spec, Action::Done).unwrap();
    assert_eq!(st.phase(), Phase::AwaitChance);
    assert_eq!(st.header.chance_kind, ChanceKind::ShuffleHandToBottom as u8);
    assert_opp_noninterference(&st, &spec, Seat::P1);
    st.apply_chance(&spec, 0).unwrap();
    assert_eq!(st.phase(), Phase::Main);
    assert_eq!(st.piles[deck_pile(Seat::P0)].len, deck_before - 1);
    assert!(st.slot_has_attached_energy(&spec, bench, false));
    assert_opp_noninterference(&st, &spec, Seat::P1);
    st.verify_invariants().unwrap();
}

#[test]
fn m7a_copy_bench_attack_move_own_energy_and_move_host_energy() {
    // 1. CopyBenchAttack + anti-recursion + HostExtraEnergyAtLeast.
    let mut spec = expansion_spec(vec![Instr::CopyBenchAttack {
        filter: BoardFilter::BenchWithTrait(1 << 27),
    }]);
    spec.programs.push(CompiledProgram::from_instrs(
        vec![],
        vec![
            Instr::DealActiveDamage { base: 40 },
            Instr::JumpIf {
                cond: Condition::HostExtraEnergyAtLeast(1),
                target_pc: 3,
            },
            Instr::Halt,
            Instr::DealActiveDamage { base: 50 },
            Instr::Halt,
        ],
    ));
    spec.card_defs[0].attacks[0].as_mut().unwrap().program = Some(ProgramId(0));
    spec.card_defs[0].attacks[0].as_mut().unwrap().cost =
        EnergyCost::single(Element::Fire, 1, 0);
    spec.card_defs[1].trait_mask = 1 << 27;
    spec.card_defs[1].attacks[0].as_mut().unwrap().program = Some(ProgramId(1));
    spec.card_defs[1].attacks[1] = Some(AttackDef {
        usable_turn_one_going_first: false,
        cost: EnergyCost::colorless(0),
        base_damage: 0,
        effect: AttackEffect::None,
        program: Some(ProgramId(0)), // recursive CopyBenchAttack -> must be filtered out!
    });
    let mut st = ready_main_state(&spec, 3);
    let b_copy = move_def_deck_to_bench(&mut st, &spec, Seat::P0, CardDefId(1));
    // Attach 2 Energy to host (1 cost + 1 extra) -> copies bench atk 0 and triggers +50 bonus!
    attach_from_deck(&mut st, &spec, Seat::P0, 2, 0);
    attach_from_deck(&mut st, &spec, Seat::P0, 2, 0);
    st.apply_action(&spec, Action::Attack { attack_idx: 0 }).unwrap();
    assert_eq!(st.legal_actions(&spec).as_slice(), &[Action::ChooseSlot { slot: b_copy as u8 }]);
    st.apply_action(&spec, Action::ChooseSlot { slot: b_copy as u8 }).unwrap();
    // Only attack 0 is copyable (attack 1 has CopyBenchAttack), so it auto-executes: 40 + 50 = 90!
    assert_eq!(st.board[9].damage, 90);
    st.verify_invariants().unwrap();

    // 2. MoveOwnEnergyToHost { switch_host_to_active: true }.
    let mut spec_m = expansion_spec(vec![Instr::MoveOwnEnergyToHost {
        switch_host_to_active: true,
    }]);
    spec_m.card_defs[1].ability = Some(AbilityDef {
        program: Some(ProgramId(0)),
        ..AbilityDef::new(SimpleEffect::Draw { count: 0 })
    });
    let mut st_m = ready_main_state(&spec_m, 3);
    let host_b = move_def_deck_to_bench(&mut st_m, &spec_m, Seat::P0, CardDefId(1));
    attach_from_deck(&mut st_m, &spec_m, Seat::P0, 2, 0);
    st_m.apply_action(&spec_m, Action::UseAbility { slot: host_b as u8 }).unwrap();
    assert_eq!(spec_m.def_id_of(CardId(st_m.board[0].root_card)), CardDefId(1));
    st_m.apply_action(&spec_m, Action::ChooseSlot { slot: host_b as u8 }).unwrap();
    assert!(st_m.slot_has_attached_energy(&spec_m, 0, false));
    assert!(!st_m.slot_has_attached_energy(&spec_m, host_b, false));
    st_m.verify_invariants().unwrap();

    // 3. MoveHostEnergy to hand (public reveal) and to deck (shuffle).
    let spec_h = expansion_spec(vec![Instr::MoveHostEnergy {
        min: 1,
        max: 1,
        filter: CardFilter::EnergyProviding(Element::Fire),
        to_hand: true,
        to_deck: false,
    }]);
    let mut st_h = ready_main_state(&spec_h, 3);
    attach_from_deck(&mut st_h, &spec_h, Seat::P0, 2, 0);
    run_main_program(&mut st_h, &spec_h);
    st_h.apply_action(&spec_h, Action::ChooseCardDef { def_id: CardDefId(2) }).unwrap();
    assert_eq!(st_h.player_view(&spec_h, Seat::P1).opp_revealed_hand, [CardDefId(2)]);
    assert_opp_noninterference(&st_h, &spec_h, Seat::P1);
    st_h.verify_invariants().unwrap();

    let spec_d = expansion_spec(vec![Instr::MoveHostEnergy {
        min: 1,
        max: u8::MAX,
        filter: CardFilter::BasicEnergy,
        to_hand: false,
        to_deck: true,
    }]);
    let mut st_d = ready_main_state(&spec_d, 3);
    attach_from_deck(&mut st_d, &spec_d, Seat::P0, 2, 0);
    attach_from_deck(&mut st_d, &spec_d, Seat::P0, 2, 0);
    run_main_program(&mut st_d, &spec_d);
    assert_eq!(st_d.phase(), Phase::AwaitChance);
    assert_eq!(st_d.header.chance_kind, ChanceKind::ShuffleDeck as u8);
    st_d.apply_chance(&spec_d, 0).unwrap();
    assert!(!st_d.slot_has_attached_energy(&spec_d, 0, false));
    st_d.verify_invariants().unwrap();
}

#[test]
fn m7a_attach_distinct_targets_discard_top_random_hand_and_multiply_counters() {
    // 1. AttachToDistinctTargets (Deck, distinct slots, counters, poison Active, fail-to-find, shuffle).
    let spec_a = expansion_spec(vec![Instr::AttachToDistinctTargets {
        src: PickZone::Deck,
        card_filter: CardFilter::BasicEnergy,
        board_filter: BoardFilter::Any,
        min_targets: 1,
        max_targets: 2,
        counters_on_attached: 2,
        poison_if_active: true,
        heal_amount: 0,
    }]);
    let mut st_a = ready_main_state(&spec_a, 3);
    let b = move_def_deck_to_bench(&mut st_a, &spec_a, Seat::P0, CardDefId(1));
    run_main_program(&mut st_a, &spec_a);
    assert!(!st_a.legal_actions(&spec_a).contains(&Action::Done));
    st_a.apply_action(&spec_a, Action::ChooseSlot { slot: 0 }).unwrap();
    assert!(st_a.deck_multiset_known(Seat::P0));
    assert_opp_noninterference(&st_a, &spec_a, Seat::P1);
    st_a.apply_action(&spec_a, Action::ChooseCardDef { def_id: CardDefId(2) }).unwrap();
    assert_eq!(st_a.board[0].damage, 20, "2 counters placed on attached target");
    assert_ne!(st_a.board[0].special_conditions & crate::COND_POISONED, 0, "Active poisoned");
    // Second target prompt must exclude slot 0 (distinct targets!) and offer slot b + Done.
    assert!(!st_a.legal_actions(&spec_a).contains(&Action::ChooseSlot { slot: 0 }));
    assert!(st_a.legal_actions(&spec_a).contains(&Action::ChooseSlot { slot: b as u8 }));
    st_a.apply_action(&spec_a, Action::ChooseSlot { slot: b as u8 }).unwrap();
    // Fail-to-find on second target via Done -> triggers ShuffleDeck.
    st_a.apply_action(&spec_a, Action::Done).unwrap();
    assert_eq!(st_a.phase(), Phase::AwaitChance);
    assert_eq!(st_a.header.chance_kind, ChanceKind::ShuffleDeck as u8);
    st_a.apply_chance(&spec_a, 0).unwrap();
    assert_eq!(st_a.board[b].damage, 0);
    assert_eq!(st_a.board[b].special_conditions, 0);
    assert_opp_noninterference(&st_a, &spec_a, Seat::P1);
    st_a.verify_invariants().unwrap();

    // 2. DiscardTopDeck + DiscardRandomHand (UniformChoice chance + noninterference).
    let spec_m = expansion_spec(vec![
        Instr::DiscardTopDeck {
            seat: RelSeat::Opponent,
            count: 2,
        },
        Instr::DiscardRandomHand {
            seat: RelSeat::Opponent,
            count: 2,
        },
    ]);
    let mut st_m = ready_main_state(&spec_m, 3);
    for _ in 0..3 {
        let c = st_m.pop_pile_front(deck_pile(Seat::P1)).unwrap();
        st_m.push_pile_back(hand_pile(Seat::P1), c, Zone::Hand, reveal_bit_for(Seat::P1));
    }
    let opp_deck0 = st_m.piles[deck_pile(Seat::P1)].len;
    let opp_hand0 = st_m.piles[hand_pile(Seat::P1)].len;
    run_main_program(&mut st_m, &spec_m);
    assert_eq!(st_m.piles[deck_pile(Seat::P1)].len, opp_deck0 - 2);
    assert_eq!(st_m.phase(), Phase::AwaitChance);
    assert_eq!(st_m.header.chance_kind, ChanceKind::VmRandomHandDiscard as u8);
    assert_eq!(st_m.header.chance_outcomes, u16::from(opp_hand0));
    assert_opp_noninterference(&st_m, &spec_m, Seat::P0);
    let out1 = st_m.apply_chance(&spec_m, 0).unwrap();
    assert_eq!(
        out1,
        StepOutcome::Chance {
            spec: crate::ChanceSpec::UniformChoice,
            outcomes: u16::from(opp_hand0 - 1),
        }
    );
    st_m.apply_chance(&spec_m, 0).unwrap();
    assert_eq!(st_m.phase(), Phase::Main);
    assert_eq!(st_m.piles[hand_pile(Seat::P1)].len, opp_hand0 - 2);
    st_m.verify_invariants().unwrap();

    // 3. MultiplyOppCounters doubles counters on up to 2 distinct opponent slots & respects shield.
    let mut spec_x = expansion_spec(vec![Instr::MultiplyOppCounters {
        min_targets: 0,
        max_targets: 2,
        multiplier: 2,
    }]);
    spec_x.card_defs[0].attacks[0].as_mut().unwrap().program = Some(ProgramId(0));
    spec_x.card_defs[1].passive = PassiveEffect::PreventOppAttackEffects;
    let mut st_x = ready_main_state(&spec_x, 3);
    let sh_b = move_def_deck_to_bench(&mut st_x, &spec_x, Seat::P1, CardDefId(1));
    st_x.board[9].damage = 40;
    st_x.board[sh_b].damage = 30;
    st_x.apply_action(&spec_x, Action::Attack { attack_idx: 0 }).unwrap();
    st_x.apply_action(&spec_x, Action::ChooseSlot { slot: 9 }).unwrap();
    st_x.apply_action(&spec_x, Action::ChooseSlot { slot: sh_b as u8 }).unwrap();
    assert_eq!(st_x.board[9].damage, 80, "unshielded Active doubled from 40 -> 80");
    assert_eq!(st_x.board[sh_b].damage, 30, "shielded Bench stays 30");
    st_x.verify_invariants().unwrap();
}

#[test]
fn m7a_audit_p1_copy_bench_attack_fuel_continuation_and_legacy_effects() {
    // Short caller (CopyBenchAttack + Draw(1)) copies a longer bench program (5 instrs)
    // AND continues to Draw(1) after the copied program Halts.
    let mut spec = expansion_spec(vec![
        Instr::CopyBenchAttack {
            filter: BoardFilter::Any,
        },
        Instr::Draw {
            seat: RelSeat::Actor,
            count: 1,
        },
    ]);
    spec.programs.push(CompiledProgram::from_instrs(
        vec![Condition::HostExtraEnergyAtLeast(1)],
        vec![
            Instr::Noop,
            Instr::Noop,
            Instr::Noop,
            Instr::DealActiveDamage { base: 60 },
            Instr::Halt,
        ],
    ));
    spec.card_defs[0].attacks[0].as_mut().unwrap().program = Some(ProgramId(0));
    spec.card_defs[0].attacks[0].as_mut().unwrap().cost = EnergyCost::single(Element::Fire, 1, 0);
    // Also test HostExtraEnergyAtLeast directly as an attack precondition on slot 0 attack 1!
    spec.card_defs[0].attacks[1] = Some(AttackDef {
        usable_turn_one_going_first: false,
        cost: EnergyCost::single(Element::Fire, 1, 0),
        base_damage: 0,
        effect: AttackEffect::None,
        program: Some(ProgramId(1)),
    });
    spec.card_defs[1].attacks[0].as_mut().unwrap().program = Some(ProgramId(1));
    spec.card_defs[1].attacks[1] = Some(AttackDef {
        usable_turn_one_going_first: false,
        cost: EnergyCost::colorless(0),
        base_damage: 30,
        effect: AttackEffect::CoinFlipBonusDamage { bonus_damage: 40 },
        program: None,
    });

    let mut st = ready_main_state(&spec, 3);
    let b = move_def_deck_to_bench(&mut st, &spec, Seat::P0, CardDefId(1));
    attach_from_deck(&mut st, &spec, Seat::P0, 2, 0);
    // With 1 Energy (0 extra): direct attack 1 precondition fails; copy offers only legacy attack 1!
    assert!(!st.legal_actions(&spec).contains(&Action::Attack { attack_idx: 1 }));
    let mut st_legacy = st.snapshot();
    st_legacy.apply_action(&spec, Action::Attack { attack_idx: 0 }).unwrap();
    st_legacy.apply_action(&spec, Action::ChooseSlot { slot: b as u8 }).unwrap();
    // Legacy CoinFlipBonusDamage auto-selected (program 1 precondition failed) -> Chance node!
    assert_eq!(st_legacy.phase(), Phase::AwaitChance);
    let hand_before = st_legacy.piles[hand_pile(Seat::P0)].len;
    st_legacy.apply_chance(&spec, 1).unwrap(); // heads -> 30 + 40 = 70, then caller Draw(1)!
    assert_eq!(st_legacy.board[9].damage, 70);
    assert_eq!(st_legacy.piles[hand_pile(Seat::P0)].len, hand_before + 1);
    st_legacy.verify_invariants().unwrap();

    // With 2 Energy (1 extra): direct attack 1 precondition passes AND copied longer program runs
    // on fresh child fuel, then resumes caller's trailing Draw(1)!
    attach_from_deck(&mut st, &spec, Seat::P0, 2, 0);
    assert!(st.legal_actions(&spec).contains(&Action::Attack { attack_idx: 1 }));
    let hand0 = st.piles[hand_pile(Seat::P0)].len;
    st.apply_action(&spec, Action::Attack { attack_idx: 0 }).unwrap();
    st.apply_action(&spec, Action::ChooseSlot { slot: b as u8 }).unwrap();
    assert_eq!(
        st.legal_actions(&spec).as_slice(),
        &[Action::ChooseCount { count: 0 }, Action::ChooseCount { count: 1 }]
    );
    st.apply_action(&spec, Action::ChooseCount { count: 0 }).unwrap();
    assert_eq!(st.board[9].damage, 60);
    assert_eq!(st.piles[hand_pile(Seat::P0)].len, hand0 + 1, "caller Draw(1) ran after child Halt");
    st.verify_invariants().unwrap();
}

#[test]
fn m7a_audit_p1_ability_lock_no_energy_recursion_and_mode_cond_privacy() {
    // 1. Admission rejects DamagedActiveWithMinEnergy inside LockAbilitiesByFilter / WhileActive.
    let mut defs = expansion_spec(vec![]).card_defs;
    defs[3].passive = PassiveEffect::LockAbilitiesByFilter {
        filter: BoardFilter::DamagedActiveWithMinEnergy(1),
    };
    let deck = [0, 1, 1, 2, 1, 2, 3, 4, 5, 6, 0, 1, 1, 1].map(CardDefId);
    assert!(MatchSpec::with_programs(test_format(), defs.clone(), vec![], &deck, &deck).is_err());
    defs[3].passive = PassiveEffect::None;
    defs[1].passive = PassiveEffect::LockAbilitiesWhileActive {
        filter: BoardFilter::DamagedActiveWithMinEnergy(1),
        opp_active_only: false,
    };
    assert!(MatchSpec::with_programs(test_format(), defs, vec![], &deck, &deck).is_err());

    // 2. Admission rejects ChooseMode inspecting hidden Deck/Hand/CanEvolutionSkip,
    // attack preconditions inspecting hidden Deck/Hand, and CopyBenchAttack inside RevealOppHand.
    for bad_cond in [
        Condition::HasZoneMatching {
            seat: RelSeat::Actor,
            zone: PickZone::Deck,
            filter: CardFilter::BasicEnergy,
            min: 1,
        },
        Condition::HasZoneMatching {
            seat: RelSeat::Actor,
            zone: PickZone::Hand,
            filter: CardFilter::BasicEnergy,
            min: 1,
        },
        Condition::CanEvolutionSkip,
    ] {
        assert!(
            try_expansion_spec(vec![
                Instr::ChooseMode {
                    count: 2,
                    jump_targets: [1, 2, 0],
                    mode_conds: [Some(bad_cond), None, None],
                },
                Instr::Noop,
                Instr::Noop,
            ])
            .is_err(),
            "{bad_cond:?} must be rejected in ChooseMode"
        );
    }
    // Attack precondition reading Deck or Hand must be rejected by MatchSpec admission.
    let mut atk_defs = expansion_spec(vec![]).card_defs;
    atk_defs[0].attacks[0].as_mut().unwrap().program = Some(ProgramId(0));
    let bad_atk_prog = CompiledProgram::from_instrs(
        vec![Condition::HasZoneMatching {
            seat: RelSeat::Actor,
            zone: PickZone::Deck,
            filter: CardFilter::BasicEnergy,
            min: 1,
        }],
        vec![Instr::DealActiveDamage { base: 30 }, Instr::Halt],
    );
    assert!(MatchSpec::with_programs(
        test_format(),
        atk_defs,
        vec![bad_atk_prog],
        &deck,
        &deck,
    )
    .is_err());
    // CopyBenchAttack inside open RevealOppHand must be rejected.
    assert!(try_expansion_spec(vec![
        Instr::RevealOppHand { active: true },
        Instr::CopyBenchAttack {
            filter: BoardFilter::Any,
        },
        Instr::RevealOppHand { active: false },
    ])
    .is_err());
}

#[test]
fn m7a_audit_p1_cross_seat_host_and_p2_shuffle_to_bottom_knowledge() {
    // 1. Cross-seat host (actor = P0, host = P1 Active): MoveOwnEnergyToHost is a safe no-op,
    // and MoveHostEnergy routes P1's Energy to P1's Hand (not P0's).
    let spec = expansion_spec(vec![
        Instr::MoveOwnEnergyToHost {
            switch_host_to_active: true,
        },
        Instr::MoveHostEnergy {
            min: 1,
            max: u8::MAX,
            filter: CardFilter::BasicEnergy,
            to_hand: true,
            to_deck: false,
        },
    ]);
    let mut st = ready_main_state(&spec, 3);
    attach_from_deck(&mut st, &spec, Seat::P1, 2, 9);
    let p0_hand0 = st.piles[hand_pile(Seat::P0)].len;
    let p1_hand0 = st.piles[hand_pile(Seat::P1)].len;
    st.start_vm_program(
        &spec,
        ProgramId(0),
        Seat::P0,
        9,
        9,
        st.board[9].incarnation,
        st.board[9].root_card,
        VmContext::Main,
    );
    assert_eq!(st.piles[hand_pile(Seat::P0)].len, p0_hand0, "P0 hand unchanged");
    assert_eq!(st.piles[hand_pile(Seat::P1)].len, p1_hand0 + 1, "P1 Energy returned to P1 hand");
    st.verify_invariants().unwrap();

    // 2. ShuffleToBottom with 1 unpicked card keeps exact reveal_bit_for(actor);
    // with 2+ unpicked cards marks REVEAL_OWNER_KNOWN_NOT_PRIZE so actor resampling never
    // swaps them into Prizes.
    let spec_s = expansion_spec(vec![Instr::TopDeckPick {
        look: 2,
        min: 0,
        max: 1,
        filter: CardFilter::Any,
        dest: PickDest::ActorHand,
        rest_dest: TopDeckRest::ShuffleToBottom,
        reveal_public: false,
    }]);
    let mut st_s = ready_main_state(&spec_s, 3);
    // Put 1 Energy + 1 non-Energy on top: picking Energy leaves 1 card -> no shuffle, keeps exact mask!
    let c1 = take_from_deck(&mut st_s, &spec_s, Seat::P0, 1);
    let e1 = take_from_deck(&mut st_s, &spec_s, Seat::P0, 2);
    st_s.push_pile_front(deck_pile(Seat::P0), c1, Zone::Deck, 0);
    st_s.push_pile_front(deck_pile(Seat::P0), e1, Zone::Deck, 0);
    let mut st_two = st_s.snapshot();
    run_main_program(&mut st_s, &spec_s);
    st_s.apply_action(&spec_s, Action::ChooseCardDef { def_id: CardDefId(2) }).unwrap();
    assert_eq!(st_s.phase(), Phase::Main, "1 unpicked card skips trivial shuffle");
    assert_ne!(st_s.cards[c1.0 as usize].reveal_mask & reveal_bit_for(Seat::P0), 0);
    st_s.verify_invariants().unwrap();

    // Declining on st_two leaves 2 cards ({c1, e1}) in group 1; a second ShuffleToBottom
    // puts 2 more cards ({c2, c3}) in group 2 strictly AFTER group 1!
    run_main_program(&mut st_two, &spec_s);
    st_two.apply_action(&spec_s, Action::Done).unwrap();
    st_two.apply_chance(&spec_s, 0).unwrap();
    let mut deck_order = [CardId(0); MAX_CARDS];
    let dn = st_two.collect_pile(deck_pile(Seat::P0), &mut deck_order);
    let (c2, c3) = (deck_order[0], deck_order[1]);
    assert!(dn >= 6);
    run_main_program(&mut st_two, &spec_s);
    st_two.apply_action(&spec_s, Action::Done).unwrap();
    st_two.apply_chance(&spec_s, 0).unwrap();
    for seed in 1..=10u64 {
        let resampled = st_two.clone_with_permuted_hidden(&spec_s, Seat::P0, seed);
        assert_eq!(resampled.cards[c1.0 as usize].zone, Zone::Deck as u8);
        assert_eq!(resampled.cards[e1.0 as usize].zone, Zone::Deck as u8);
        assert_eq!(resampled.cards[c2.0 as usize].zone, Zone::Deck as u8);
        assert_eq!(resampled.cards[c3.0 as usize].zone, Zone::Deck as u8);
        let mut order = [CardId(0); MAX_CARDS];
        let n = resampled.collect_pile(deck_pile(Seat::P0), &mut order);
        let group1 = &order[n - 4..n - 2];
        let group2 = &order[n - 2..n];
        assert!(group1.contains(&c1) && group1.contains(&e1), "group 1 stays strictly before group 2");
        assert!(group2.contains(&c2) && group2.contains(&c3), "group 2 stays strictly at the bottom");
    }
    // Opponent-perspective resampling clears private bottom-group IDs so it never manufactures
    // owner bottom knowledge on swapped cards!
    let opp_resampled = st_two.clone_with_permuted_hidden(&spec_s, Seat::P1, 42);
    for cid_u8 in 0..spec_s.card_count {
        if opp_resampled.cards[cid_u8 as usize].owner == Seat::P0 as u8 {
            assert_eq!(
                opp_resampled.cards[cid_u8 as usize].flags,
                0,
                "opponent resampling must clear owner bottom-group IDs"
            );
        }
    }
    // Verify Astra's 3 exact P2-2 regression probes:
    // (a) removing a singleton separator between two bottom groups never merges them;
    // (b) a publicly revealed 1-card hand bottomed via ShuffleHandToBottomDeck stays fixed for both seats;
    // (c) opponent resampling at pending ChanceKind::ShuffleHandToBottom still tags the bottomed group for owner.
    let single_card = st_two.pop_pile_front(deck_pile(Seat::P0)).unwrap();
    st_two.push_pile_back(
        hand_pile(Seat::P0),
        single_card,
        Zone::Hand,
        REVEAL_PUBLIC | reveal_bit_for(Seat::P0),
    );
    let spec_sh = expansion_spec(vec![Instr::ShuffleHandToBottomDeck {
        seat: RelSeat::Actor,
    }]);
    run_main_program(&mut st_two, &spec_sh);
    st_two.apply_chance(&spec_sh, 0).unwrap();
    // (b) Both owner AND opponent resampling keep the publicly revealed singleton fixed at bottom!
    for seed in 0..=8u64 {
        for viewer in [Seat::P0, Seat::P1] {
            let res = st_two.clone_with_permuted_hidden(&spec_s, viewer, seed);
            let mut order = [CardId(0); MAX_CARDS];
            let n = res.collect_pile(deck_pile(Seat::P0), &mut order);
            assert_eq!(order[n - 1], single_card, "public singleton stays fixed for {viewer:?}");
        }
    }
    // Bottom another 2-card group {h1, h2} AFTER single_card, then test (c) opponent resample at pending chance
    // AND (a) removing single_card so {c2,c3} and {h1,h2} physically touch!
    let h1 = st_two.pop_pile_front(deck_pile(Seat::P0)).unwrap();
    let h2 = st_two.pop_pile_front(deck_pile(Seat::P0)).unwrap();
    st_two.push_pile_back(hand_pile(Seat::P0), h1, Zone::Hand, reveal_bit_for(Seat::P0));
    st_two.push_pile_back(hand_pile(Seat::P0), h2, Zone::Hand, reveal_bit_for(Seat::P0));
    run_main_program(&mut st_two, &spec_sh);
    // (c) Opponent resamples while pending ShuffleHandToBottom, then chance resolves -> owner still keeps bottom pair!
    let mut opp_at_chance = st_two.clone_with_permuted_hidden(&spec_sh, Seat::P1, 0);
    let mut buf_cards = [CardId(0); MAX_CARDS];
    let bn = opp_at_chance.collect_pile(shuffle_buf_pile(Seat::P0), &mut buf_cards);
    assert_eq!(bn, 2);
    opp_at_chance.apply_chance(&spec_sh, 0).unwrap();
    for seed in 0..=8u64 {
        let own_res = opp_at_chance.clone_with_permuted_hidden(&spec_sh, Seat::P0, seed);
        let mut order = [CardId(0); MAX_CARDS];
        let n = own_res.collect_pile(deck_pile(Seat::P0), &mut order);
        let bot = &order[n - 2..n];
        assert!(
            bot.contains(&buf_cards[0]) && bot.contains(&buf_cards[1]),
            "opponent resample at pending ShuffleHandToBottom must not erase owner bottom group"
        );
    }
    // Resolve chance on st_two, then (a) remove single_card from deck without shuffling -> {c2,c3} touches {h1,h2}
    st_two.apply_chance(&spec_sh, 0).unwrap();
    st_two.remove_from_pile(deck_pile(Seat::P0), single_card);
    st_two.push_pile_back(
        hand_pile(Seat::P0),
        single_card,
        Zone::Hand,
        REVEAL_PUBLIC | reveal_bit_for(Seat::P0),
    );
    for seed in 0..=10u64 {
        let resampled = st_two.clone_with_permuted_hidden(&spec_s, Seat::P0, seed);
        let mut order = [CardId(0); MAX_CARDS];
        let n = resampled.collect_pile(deck_pile(Seat::P0), &mut order);
        let g2 = &order[n - 4..n - 2];
        let g_hand = &order[n - 2..n];
        assert!(g2.contains(&c2) && g2.contains(&c3), "removing separator must not merge bottom groups");
        assert!(g_hand.contains(&h1) && g_hand.contains(&h2), "later hand bottom group stays distinct");
    }
    // Verify Astra's 5 v5 synthetic probes:
    // (1) TopDeckPick(look=1) preserves REVEAL_PUBLIC on declined bottomed top card.
    let mut st_pub_top = st_two.snapshot();
    let top_c = st_pub_top.piles[deck_pile(Seat::P0)].head;
    st_pub_top.cards[top_c as usize].reveal_mask |= REVEAL_PUBLIC;
    let spec_look1 = expansion_spec(vec![Instr::TopDeckPick {
        look: 1,
        min: 0,
        max: 1,
        filter: CardFilter::Any,
        reveal_public: false,
        rest_dest: TopDeckRest::ShuffleToBottom,
        dest: PickDest::ActorHand,
    }]);
    run_main_program(&mut st_pub_top, &spec_look1);
    st_pub_top.apply_action(&spec_look1, Action::Done).unwrap();
    for seed in 0..=5u64 {
        let res = st_pub_top.clone_with_permuted_hidden(&spec_look1, Seat::P1, seed);
        assert_eq!(res.piles[deck_pile(Seat::P0)].tail, top_c, "publicly known top card stays fixed for opp after look=1 decline");
    }
    // (2) Singleton revealed via RevealOppHand (seat bit, not REVEAL_PUBLIC) stays fixed for opp after bottoming.
    let mut st_rev_hand = st_two.snapshot();
    while let Some(c) = st_rev_hand.pop_pile_front(hand_pile(Seat::P1)) {
        st_rev_hand.push_pile_back(discard_pile(Seat::P1), c, Zone::Discard, REVEAL_PUBLIC | REVEAL_P0 | REVEAL_P1);
    }
    let p1_sole = st_rev_hand.pop_pile_front(deck_pile(Seat::P1)).unwrap();
    st_rev_hand.push_pile_back(hand_pile(Seat::P1), p1_sole, Zone::Hand, reveal_bit_for(Seat::P1));
    let spec_rev_sh = expansion_spec(vec![
        Instr::RevealOppHand { active: true },
        Instr::ShuffleHandToBottomDeck { seat: RelSeat::Opponent },
        Instr::RevealOppHand { active: false },
    ]);
    run_main_program(&mut st_rev_hand, &spec_rev_sh);
    st_rev_hand.apply_chance(&spec_rev_sh, 0).unwrap();
    for seed in 0..=5u64 {
        let res = st_rev_hand.clone_with_permuted_hidden(&spec_rev_sh, Seat::P0, seed);
        assert_eq!(res.piles[deck_pile(Seat::P1)].tail, p1_sole.0, "RevealOppHand singleton stays fixed for opp");
    }
    // (3) Publicly revealed 2-card hand shuffled to bottom stays as a known bottom pair for opp too.
    let mut st_pub2 = st_two.snapshot();
    while let Some(c) = st_pub2.pop_pile_front(hand_pile(Seat::P0)) {
        st_pub2.push_pile_back(discard_pile(Seat::P0), c, Zone::Discard, REVEAL_PUBLIC | REVEAL_P0 | REVEAL_P1);
    }
    let pa = st_pub2.pop_pile_front(deck_pile(Seat::P0)).unwrap();
    let pb = st_pub2.pop_pile_front(deck_pile(Seat::P0)).unwrap();
    st_pub2.push_pile_back(hand_pile(Seat::P0), pa, Zone::Hand, REVEAL_PUBLIC | reveal_bit_for(Seat::P0));
    st_pub2.push_pile_back(hand_pile(Seat::P0), pb, Zone::Hand, REVEAL_PUBLIC | reveal_bit_for(Seat::P0));
    run_main_program(&mut st_pub2, &spec_sh);
    st_pub2.apply_chance(&spec_sh, 0).unwrap();
    for seed in 0..=8u64 {
        let res = st_pub2.clone_with_permuted_hidden(&spec_sh, Seat::P1, seed);
        let mut order = [CardId(0); MAX_CARDS];
        let n = res.collect_pile(deck_pile(Seat::P0), &mut order);
        let bot = &order[n - 2..n];
        assert!(bot.contains(&pa) && bot.contains(&pb), "public 2-card hand stays as opp-known bottom pair");
    }
    // (4) Distinct owner-known bottom groups produce distinct owner infoset_hash, while internal order is hidden.
    let mut st_info_a = st_two.snapshot();
    let mut st_info_b = st_two.snapshot();
    let n_cur = st_info_a.piles[deck_pile(Seat::P0)].len;
    assert!(n_cur >= 4);
    // Flip the last two cards (same bottom group) on st_info_a -> identical owner infoset_hash!
    let last1 = st_info_a.pop_pile_back(deck_pile(Seat::P0)).unwrap();
    let last2 = st_info_a.pop_pile_back(deck_pile(Seat::P0)).unwrap();
    let gflag = st_info_a.cards[last1.0 as usize].flags;
    let m1 = st_info_a.cards[last1.0 as usize].reveal_mask;
    let m2 = st_info_a.cards[last2.0 as usize].reveal_mask;
    st_info_a.cards[last1.0 as usize].flags = gflag;
    st_info_a.cards[last2.0 as usize].flags = gflag;
    st_info_a.push_pile_back(deck_pile(Seat::P0), last1, Zone::Deck, m1);
    st_info_a.push_pile_back(deck_pile(Seat::P0), last2, Zone::Deck, m2);
    assert_eq!(
        st_info_a.player_view(&spec_s, Seat::P0).infoset_hash(),
        st_info_b.player_view(&spec_s, Seat::P0).infoset_hash(),
        "internal order within a bottom group must not leak into infoset_hash"
    );
    // Swap one card of the bottom group with an upper-deck card of different CardDefId -> distinct infoset_hash!
    let mut diff_upper = None;
    let mut cur = st_info_b.piles[deck_pile(Seat::P0)].head;
    let bot_def = spec_s.def_id_of(last1);
    while cur != NONE_U8 {
        if st_info_b.cards[cur as usize].flags == 0 && spec_s.def_id_of(CardId(cur)) != bot_def {
            diff_upper = Some(CardId(cur));
            break;
        }
        cur = st_info_b.cards[cur as usize].next;
    }
    if let Some(u_card) = diff_upper {
        let b_card = st_info_b.pop_pile_back(deck_pile(Seat::P0)).unwrap();
        let bf = st_info_b.cards[b_card.0 as usize].flags;
        let bm = st_info_b.cards[b_card.0 as usize].reveal_mask;
        st_info_b.remove_from_pile(deck_pile(Seat::P0), u_card);
        st_info_b.cards[b_card.0 as usize].flags = 0;
        st_info_b.push_pile_front(deck_pile(Seat::P0), b_card, Zone::Deck, 0);
        st_info_b.cards[u_card.0 as usize].flags = bf;
        st_info_b.push_pile_back(deck_pile(Seat::P0), u_card, Zone::Deck, bm);
        assert_ne!(
            st_info_a.player_view(&spec_s, Seat::P0).infoset_hash(),
            st_info_b.player_view(&spec_s, Seat::P0).infoset_hash(),
            "distinct owner-known bottom group multisets must have distinct owner infoset_hash"
        );
    }
    // (5) Full shuffle of a 1-card deck preserves exact public visibility.
    let mut st_one = st_two.snapshot();
    while st_one.piles[deck_pile(Seat::P0)].len > 1 {
        let c = st_one.pop_pile_front(deck_pile(Seat::P0)).unwrap();
        st_one.push_pile_back(discard_pile(Seat::P0), c, Zone::Discard, REVEAL_PUBLIC | REVEAL_P0 | REVEAL_P1);
    }
    let sole_deck_card = CardId(st_one.piles[deck_pile(Seat::P0)].head);
    st_one.cards[sole_deck_card.0 as usize].reveal_mask |= REVEAL_PUBLIC;
    st_one.shuffle_pile(deck_pile(Seat::P0), Zone::Deck, RngDomain::DeckShuffle);
    for seed in 0..=5u64 {
        let res = st_one.clone_with_permuted_hidden(&spec_s, Seat::P1, seed);
        assert_eq!(res.piles[deck_pile(Seat::P0)].head, sole_deck_card.0, "1-card deck shuffle preserves exact visibility");
    }
    // Verify Astra's 6 v6 synthetic probes:
    // (v6-1) Hidden draw from a public unordered bottom pair {pa, pb} never leaks which card was drawn.
    let mut st_draw_a = st_pub2.snapshot();
    while st_draw_a.piles[deck_pile(Seat::P0)].len > 2 {
        let c = st_draw_a.pop_pile_front(deck_pile(Seat::P0)).unwrap();
        st_draw_a.push_pile_back(discard_pile(Seat::P0), c, Zone::Discard, REVEAL_PUBLIC | REVEAL_P0 | REVEAL_P1);
    }
    let mut st_draw_b = st_draw_a.snapshot();
    // Flip the 2-card deck order [x, y] -> [y, x] while preserving the same public pair flags.
    let dx = st_draw_b.pop_pile_front(deck_pile(Seat::P0)).unwrap();
    let dy = st_draw_b.pop_pile_front(deck_pile(Seat::P0)).unwrap();
    let fx = st_draw_b.cards[dx.0 as usize].flags;
    let fy = st_draw_b.cards[dy.0 as usize].flags;
    let mx = st_draw_b.cards[dx.0 as usize].reveal_mask;
    let my = st_draw_b.cards[dy.0 as usize].reveal_mask;
    st_draw_b.cards[dy.0 as usize].flags = fy;
    st_draw_b.push_pile_back(deck_pile(Seat::P0), dy, Zone::Deck, my);
    st_draw_b.cards[dx.0 as usize].flags = fx;
    st_draw_b.push_pile_back(deck_pile(Seat::P0), dx, Zone::Deck, mx);
    assert_eq!(
        st_draw_a.player_view(&spec_sh, Seat::P1),
        st_draw_b.player_view(&spec_sh, Seat::P1),
        "identical opp view before draw"
    );
    let spec_draw1 = expansion_spec(vec![Instr::Draw { seat: RelSeat::Actor, count: 1 }]);
    run_main_program(&mut st_draw_a, &spec_draw1);
    run_main_program(&mut st_draw_b, &spec_draw1);
    assert_eq!(
        st_draw_a.player_view(&spec_draw1, Seat::P1),
        st_draw_b.player_view(&spec_draw1, Seat::P1),
        "private draw from public bottom pair must not reveal drawn card to opp"
    );
    // (v6-4) Shuffling the resulting 1-card deck preserves owner knowledge of the remaining card.
    let rem_card = CardId(st_draw_a.piles[deck_pile(Seat::P0)].head);
    st_draw_a.shuffle_pile(deck_pile(Seat::P0), Zone::Deck, RngDomain::DeckShuffle);
    assert_eq!(
        st_draw_a.player_view(&spec_draw1, Seat::P0).own_deck_known_top,
        vec![spec_draw1.def_id_of(rem_card)],
        "1-card shuffle preserves owner bottom-group knowledge"
    );
    // (v6-2) Private TopDeckPick(look=2, reveal_public=false, rest=Bottom) on public top cards never leaks pick.
    let spec_pick2 = expansion_spec(vec![Instr::TopDeckPick {
        look: 2,
        min: 1,
        max: 1,
        filter: CardFilter::Any,
        reveal_public: false,
        rest_dest: TopDeckRest::Bottom,
        dest: PickDest::ActorHand,
    }]);
    let mut st_p2_a = ready_main_state(&spec_pick2, 17);
    let t_a = take_from_deck(&mut st_p2_a, &spec_pick2, Seat::P0, 0);
    let t_b = take_from_deck(&mut st_p2_a, &spec_pick2, Seat::P0, 2);
    st_p2_a.push_pile_front(deck_pile(Seat::P0), t_b, Zone::Deck, REVEAL_PUBLIC | REVEAL_P0 | REVEAL_P1);
    st_p2_a.push_pile_front(deck_pile(Seat::P0), t_a, Zone::Deck, REVEAL_PUBLIC | REVEAL_P0 | REVEAL_P1);
    let mut st_p2_b = st_p2_a.snapshot();
    run_main_program(&mut st_p2_a, &spec_pick2);
    run_main_program(&mut st_p2_b, &spec_pick2);
    st_p2_a.apply_action(&spec_pick2, Action::ChooseCardDef { def_id: CardDefId(0) }).unwrap();
    st_p2_b.apply_action(&spec_pick2, Action::ChooseCardDef { def_id: CardDefId(2) }).unwrap();
    assert_eq!(
        st_p2_a.player_view(&spec_pick2, Seat::P1),
        st_p2_b.player_view(&spec_pick2, Seat::P1),
        "private TopDeckPick(look=2, rest=Bottom) must not reveal pick via opp_deck_known_bottom_groups"
    );
    // (v6-5) Taking the sole publicly known card with TopDeckPick(look=1, reveal_public=false) preserves opp_revealed_hand.
    let mut st_take1 = ready_main_state(&spec_look1, 19);
    let sole_top = take_from_deck(&mut st_take1, &spec_look1, Seat::P0, 2);
    st_take1.push_pile_front(deck_pile(Seat::P0), sole_top, Zone::Deck, REVEAL_PUBLIC | REVEAL_P0 | REVEAL_P1);
    run_main_program(&mut st_take1, &spec_look1);
    st_take1.apply_action(&spec_look1, Action::ChooseCardDef { def_id: CardDefId(2) }).unwrap();
    assert!(
        st_take1.player_view(&spec_look1, Seat::P1).opp_revealed_hand.contains(&CardDefId(2)),
        "taking sole publicly known card must preserve opp_revealed_hand"
    );
    // (v6-3 & v6-6) Partially revealed 2-card hand keeps public card inside bottom pair on opp resampling,
    // and distinct pending public pairs have distinct opp infoset_hash at AwaitChance.
    let mut st_part = ready_main_state(&spec_sh, 23);
    while let Some(c) = st_part.pop_pile_front(hand_pile(Seat::P0)) {
        st_part.push_pile_back(discard_pile(Seat::P0), c, Zone::Discard, REVEAL_PUBLIC | REVEAL_P0 | REVEAL_P1);
    }
    let pub_c = take_from_deck(&mut st_part, &spec_sh, Seat::P0, 2);
    let hid_c = take_from_deck(&mut st_part, &spec_sh, Seat::P0, 0);
    st_part.push_pile_back(hand_pile(Seat::P0), pub_c, Zone::Hand, REVEAL_PUBLIC | reveal_bit_for(Seat::P0));
    st_part.push_pile_back(hand_pile(Seat::P0), hid_c, Zone::Hand, reveal_bit_for(Seat::P0));
    let mut st_pend_a = st_part.snapshot();
    st_pend_a.cards[hid_c.0 as usize].reveal_mask |= REVEAL_PUBLIC;
    let mut st_pend_b = ready_main_state(&spec_sh, 23);
    while let Some(c) = st_pend_b.pop_pile_front(hand_pile(Seat::P0)) {
        st_pend_b.push_pile_back(discard_pile(Seat::P0), c, Zone::Discard, REVEAL_PUBLIC | REVEAL_P0 | REVEAL_P1);
    }
    let pub_c2 = take_from_deck(&mut st_pend_b, &spec_sh, Seat::P0, 2);
    let pub_c3 = take_from_deck(&mut st_pend_b, &spec_sh, Seat::P0, 2);
    st_pend_b.push_pile_back(hand_pile(Seat::P0), pub_c2, Zone::Hand, REVEAL_PUBLIC | reveal_bit_for(Seat::P0));
    st_pend_b.push_pile_back(hand_pile(Seat::P0), pub_c3, Zone::Hand, REVEAL_PUBLIC | reveal_bit_for(Seat::P0));
    run_main_program(&mut st_pend_a, &spec_sh);
    run_main_program(&mut st_pend_b, &spec_sh);
    assert_ne!(
        st_pend_a.player_view(&spec_sh, Seat::P1).infoset_hash(),
        st_pend_b.player_view(&spec_sh, Seat::P1).infoset_hash(),
        "distinct pending public hands in shuffle_buf must have distinct opp infoset_hash"
    );
    run_main_program(&mut st_part, &spec_sh);
    st_part.apply_chance(&spec_sh, 0).unwrap();
    for seed in 0..=10u64 {
        let res = st_part.clone_with_permuted_hidden(&spec_sh, Seat::P1, seed);
        let mut order = [CardId(0); MAX_CARDS];
        let n = res.collect_pile(deck_pile(Seat::P0), &mut order);
        let bot = &order[n - 2..n];
        assert!(bot.contains(&pub_c), "partial public hand card must stay inside bottom pair on opp resample (seed {seed})");
    }
    assert_opp_noninterference(&st_part, &spec_sh, Seat::P1);
    assert_opp_noninterference(&st_two, &spec_s, Seat::P1);
    st_two.verify_invariants().unwrap();

    // 3. Cross-owner attached Energy moved to deck shuffles the card owner's deck (P1), not P0's!
    let spec_cross = expansion_spec(vec![Instr::MoveHostEnergy {
        min: 1,
        max: u8::MAX,
        filter: CardFilter::BasicEnergy,
        to_hand: false,
        to_deck: true,
    }]);
    let mut st_cross = ready_main_state(&spec_cross, 3);
    let p1_e = take_from_deck(&mut st_cross, &spec_cross, Seat::P1, 2);
    st_cross.attach_card_to_slot(0, p1_e, Zone::AttachedEnergy);
    run_main_program(&mut st_cross, &spec_cross);
    assert_eq!(st_cross.phase(), Phase::AwaitChance);
    assert_eq!(st_cross.pending_shuffle_seat(), Seat::P1, "must shuffle P1's deck, not P0's");
    st_cross.apply_chance(&spec_cross, 0).unwrap();
    assert_eq!(st_cross.cards[p1_e.0 as usize].zone, Zone::Deck as u8);
    st_cross.verify_invariants().unwrap();
}

#[test]
fn m7a_audit_p2_multiply_done_u16_energy_filter_switch_tera_and_settled() {
    // 1. MultiplyOppCounters offers Done, uses u16 arithmetic, and operates on complete counters
    // (15 damage = 1 counter -> doubling adds 10 -> 25; 20 damage * 200 -> 4000).
    let mut spec_m = expansion_spec(vec![Instr::MultiplyOppCounters {
        min_targets: 0,
        max_targets: 2,
        multiplier: 2,
    }]);
    spec_m.card_defs[0].attacks[0].as_mut().unwrap().program = Some(ProgramId(0));
    spec_m.card_defs[0].hp = 5000;
    let mut st_m = ready_main_state(&spec_m, 3);
    let _b = move_def_deck_to_bench(&mut st_m, &spec_m, Seat::P1, CardDefId(1));
    st_m.board[9].damage = 15;
    st_m.apply_action(&spec_m, Action::Attack { attack_idx: 0 }).unwrap();
    assert!(st_m.legal_actions(&spec_m).contains(&Action::Done));
    st_m.apply_action(&spec_m, Action::ChooseSlot { slot: 9 }).unwrap();
    st_m.apply_action(&spec_m, Action::Done).unwrap();
    assert_eq!(st_m.board[9].damage, 25, "15 damage has 1 complete counter -> +10 = 25");
    st_m.verify_invariants().unwrap();

    let mut spec_m2 = expansion_spec(vec![Instr::MultiplyOppCounters {
        min_targets: 0,
        max_targets: 2,
        multiplier: 200,
    }]);
    spec_m2.card_defs[0].attacks[0].as_mut().unwrap().program = Some(ProgramId(0));
    spec_m2.card_defs[0].hp = 5000;
    let mut st_m2 = ready_main_state(&spec_m2, 3);
    st_m2.board[9].damage = 20;
    st_m2.apply_action(&spec_m2, Action::Attack { attack_idx: 0 }).unwrap();
    st_m2.apply_action(&spec_m2, Action::ChooseSlot { slot: 9 }).unwrap();
    assert_eq!(st_m2.board[9].damage, 4000, "u16 multiplication avoids u8 2550 cap");
    st_m2.verify_invariants().unwrap();

    // 2. EnergyProviding off-board excludes Stage2AnyDual for non-Colorless elements.
    let mut neo = special_energy(4, 15, Element::Colorless);
    neo.energy_provision = crate::spec::EnergyProvision::Stage2AnyDual;
    assert!(!neo.matches_filter(CardFilter::EnergyProviding(Element::Fire)));
    assert!(neo.matches_filter(CardFilter::EnergyProviding(Element::Colorless)));

    // 3. Switch-before-damage with Tera attacker still credits Tera for ExtraPrizeOnActiveKoIfTera.
    let mut spec_t = expansion_spec(vec![
        Instr::SwitchActive { seat: RelSeat::Actor },
        Instr::DealActiveDamage { base: 200 },
    ]);
    spec_t.programs.push(CompiledProgram::from_instrs(
        vec![],
        vec![
            Instr::AddSeatLock {
                kind: EffectKind::ExtraPrizeOnActiveKoIfTera,
                turns_ahead: 1,
            },
            Instr::Halt,
        ],
    ));
    spec_t.card_defs[0].is_tera = true;
    spec_t.card_defs[1].is_tera = false;
    spec_t.card_defs[0].attacks[0].as_mut().unwrap().program = Some(ProgramId(0));
    spec_t.card_defs[5] = trainer_card(5, 16, TrainerKind::Supporter, Some(ProgramId(1)));
    let mut st_t = ready_main_state(&spec_t, 3);
    let b0 = move_def_deck_to_bench(&mut st_t, &spec_t, Seat::P0, CardDefId(1));
    let _b1 = move_def_deck_to_bench(&mut st_t, &spec_t, Seat::P1, CardDefId(1));
    let sup = take_from_deck(&mut st_t, &spec_t, Seat::P0, 5);
    st_t.push_pile_back(hand_pile(Seat::P0), sup, Zone::Hand, reveal_bit_for(Seat::P0));
    st_t.apply_action(&spec_t, Action::PlayTrainer { def_id: CardDefId(5) }).unwrap();
    // Verify active_effects_view exports ExtraPrizeOnActiveKoIfTera (not None!).
    assert_eq!(st_t.active_effects_view()[0].kind, EffectKind::ExtraPrizeOnActiveKoIfTera);
    // Tera P0 Active switches to non-Tera bench BEFORE dealing damage -> still takes 2 Prizes (Terminal)!
    st_t.apply_action(&spec_t, Action::Attack { attack_idx: 0 }).unwrap();
    st_t.apply_action(&spec_t, Action::ChooseSlot { slot: b0 as u8 }).unwrap();
    assert_eq!(st_t.piles[prize_pile(Seat::P0)].len, 0);
    assert_eq!(st_t.phase(), Phase::Terminal);
    st_t.verify_invariants().unwrap();

    // 4. Combined Stadium exposes stadium_partner in PlayerView/VisibleCardRefs and
    // round-trips through SettledMainSnapshot alongside cant_evolve_this_turn and effects!
    let mut left_def = trainer_card(4, 90, TrainerKind::Stadium, None);
    left_def.is_combined_stadium = true;
    let mut right_def = trainer_card(5, 90, TrainerKind::Stadium, None);
    right_def.is_combined_stadium = true;
    let defs_c = vec![
        base_creature(0, 11, Stage::Basic, Element::Fire, 180),
        base_creature(1, 12, Stage::Basic, Element::Water, 180),
        CardDef::basic_energy(CardDefId(2), 13, Element::Fire),
        trainer_card(3, 14, TrainerKind::Stadium, None),
        left_def,
        right_def,
    ];
    let deck_c = [0, 1, 2, 3, 4, 5, 0, 1, 1, 1, 2, 2, 0, 1].map(CardDefId);
    let boost_prog = CompiledProgram::from_instrs(
        vec![],
        vec![
            Instr::Noop,
            Instr::AddTurnDamageBoost {
                attacker_filter: BoardFilter::Any,
                defender_filter: BoardFilter::Any,
                amount: 30,
            },
            Instr::Halt,
        ],
    );
    let spec_c =
        MatchSpec::with_programs(test_format(), defs_c, vec![boost_prog], &deck_c, &deck_c)
            .unwrap();
    let mut st_c = ready_main_state(&spec_c, 3);
    let l = take_from_deck(&mut st_c, &spec_c, Seat::P0, 4);
    let r = take_from_deck(&mut st_c, &spec_c, Seat::P0, 5);
    st_c.play_combined_stadium(&spec_c, Seat::P0, r, l);
    assert_eq!(st_c.player_view(&spec_c, Seat::P0).stadium, Some((CardDefId(4), Seat::P0)));
    assert_eq!(st_c.player_view(&spec_c, Seat::P0).stadium_partner, Some(CardDefId(5)));
    let ext_map = [0i32; MAX_CARDS];
    assert_eq!(
        st_c.visible_card_refs(&spec_c, Seat::P0, &ext_map).stadium_partner.map(|x| x.def_id),
        Some(CardDefId(5))
    );
    // Round-trip via SettledMainSnapshot with stadium_partner + cant_evolve_this_turn + ReduceDamageTakenHost!
    let mut slots = [crate::SettledBoardSlot::default(); crate::MAX_BOARD_SLOTS];
    slots[0] = crate::SettledBoardSlot {
        root: Some((CardDefId(0), 10)),
        turn_entered: 1,
        cant_evolve_this_turn: true,
        ..crate::SettledBoardSlot::default()
    };
    slots[9] = crate::SettledBoardSlot {
        root: Some((CardDefId(0), 20)),
        turn_entered: 2,
        ..crate::SettledBoardSlot::default()
    };
    let d0: Vec<(CardDefId, i32)> = [1, 2, 3, 0, 1, 1, 1, 2, 2, 1].iter().map(|&d| (CardDefId(d), 0)).collect();
    let p0: Vec<(CardDefId, i32)> = [0].iter().map(|&d| (CardDefId(d), 0)).collect();
    let d1: Vec<(CardDefId, i32)> = [1, 2, 3, 4, 5, 0, 1, 1, 1, 2, 2, 1].iter().map(|&d| (CardDefId(d), 0)).collect();
    let p1: Vec<(CardDefId, i32)> = [0].iter().map(|&d| (CardDefId(d), 0)).collect();
    let effs = [
        crate::SettledEffect {
            kind: EffectKind::ReduceDamageTakenHost,
            subject_seat: Seat::P0,
            subject_slot: Some(0),
            expiry_turn: 5,
            expiry_phase: Phase::TurnStartDraw,
            param: 30,
            extra: 0,
            source_slot: Some(0),
        },
        crate::SettledEffect {
            kind: EffectKind::TurnDamageBoost,
            subject_seat: Seat::P0,
            subject_slot: None,
            expiry_turn: 4,
            expiry_phase: Phase::TurnStartDraw,
            param: 0,
            extra: 1,
            source_slot: None,
        },
    ];
    let snap = crate::SettledMainSnapshot {
        run_seed: 1,
        episode_id: 1,
        turn: 3,
        first_seat: Seat::P0,
        active_seat: Seat::P0,
        flags: [0, 0],
        bench_limit: [5, 5],
        ability_group_used: [0, 0],
        effects: &effs,
        stadium: Some((CardDefId(4), 40, Seat::P0)),
        stadium_partner: Some((CardDefId(5), 50)),
        second_attack_only: true,
        board_slots: &slots,
        hand: [&[], &[]],
        discard: [&[], &[]],
        lost: [&[], &[]],
        deck: [&d0, &d1],
        prizes: [&p0, &p1],
    };
    let (rebuilt, _) = MatchState::from_settled_main_snapshot(&spec_c, &snap).unwrap();
    let history = crate::SettledMainHistory {
        played_supporter_traits: 0,
        ko_traits: [3, 8],
        ko_attack_traits: [1, 0],
        ko_by_attack: [true, false],
    };
    let mut observed = snap;
    observed.flags = [
        crate::state::SEAT_FLAG_KO_DURING_OPP_LAST_TURN | crate::state::STADIUM_ABILITY_USED,
        crate::state::SEAT_FLAG_KO_BY_OPP_THIS_TURN,
    ];
    observed.ability_group_used = [1 << 31, 0];
    let (with_history, _) = MatchState::from_settled_main_snapshot_with_history(&spec_c, &observed, history).unwrap();
    for seat in [Seat::P0, Seat::P1] {
        let view = with_history.player_view(&spec_c, seat);
        assert_eq!(view.ko_history, history);
        assert_eq!(view.ability_group_used, [1 << 31, 0]);
        assert_ne!(view.infoset_hash(), rebuilt.player_view(&spec_c, seat).infoset_hash());
        assert_opp_noninterference(&with_history, &spec_c, seat);
    }
    with_history.verify_invariants().unwrap();
    assert_eq!(with_history.seat_flags(Seat::P0), observed.flags[0]);
    for invalid in [
        crate::SettledMainSnapshot { turn: 1, ..observed },
        crate::SettledMainSnapshot { flags: [0, 0], ..observed },
        crate::SettledMainSnapshot { flags: [crate::state::SEAT_FLAG_KO_BY_OPP_THIS_TURN, 0], ..observed },
        crate::SettledMainSnapshot { flags: [0, crate::state::SEAT_FLAG_KO_DURING_OPP_LAST_TURN], ..observed },
    ] {
        assert!(MatchState::from_settled_main_snapshot_with_history(&spec_c, &invalid, history).is_err());
    }
    let mut invalid_slots = slots;
    invalid_slots[0].ability_used_mask = 4;
    let invalid = crate::SettledMainSnapshot { board_slots: &invalid_slots, ..snap };
    assert!(MatchState::from_settled_main_snapshot(&spec_c, &invalid).is_err());
    assert_eq!(rebuilt.stadium_partner(&spec_c), Some(CardDefId(5)));
    assert_ne!(rebuilt.board[0].flags & crate::state::SLOT_CANT_EVOLVE_THIS_TURN, 0);
    assert!(rebuilt.player_view(&spec_c, Seat::P0).board[0].as_ref().unwrap().cant_evolve_this_turn);
    assert!(rebuilt.player_view(&spec_c, Seat::P0).second_attack_only);
    assert_eq!(rebuilt.active_effects_view()[0].kind, EffectKind::ReduceDamageTakenHost);
    assert_eq!(rebuilt.active_effects_view()[1].extra, 1, "TurnDamageBoost PC preserved");
    // Invalid TurnDamageBoost PC (0 is Noop, not AddTurnDamageBoost) or OOB program is rejected!
    let bad_pc = [crate::SettledEffect {
        kind: EffectKind::TurnDamageBoost,
        subject_seat: Seat::P0,
        subject_slot: None,
        expiry_turn: 4,
        expiry_phase: Phase::TurnStartDraw,
        param: 0,
        extra: 0,
        source_slot: None,
    }];
    let bad_snap = crate::SettledMainSnapshot { effects: &bad_pc, ..snap };
    assert!(MatchState::from_settled_main_snapshot(&spec_c, &bad_snap).is_err());
    // Verify infoset_hash distinguishes second_attack_only Main from ordinary Main!
    let snap_ordinary = crate::SettledMainSnapshot { second_attack_only: false, ..snap };
    let (rebuilt_ord, _) = MatchState::from_settled_main_snapshot(&spec_c, &snap_ordinary).unwrap();
    assert_ne!(
        rebuilt.player_view(&spec_c, Seat::P0).infoset_hash(),
        rebuilt_ord.player_view(&spec_c, Seat::P0).infoset_hash(),
        "infoset_hash must distinguish bonus-attack Main from ordinary Main"
    );
    // Verify equal-definition combined Stadium partner prefers publicly revealed copy regardless of hand order!
    let mut st_pub = ready_main_state(&spec_c, 3);
    let l_hand = take_from_deck(&mut st_pub, &spec_c, Seat::P0, 4);
    let r_priv = take_from_deck(&mut st_pub, &spec_c, Seat::P0, 5);
    // Put a second copy of def 5 (from P1's deck? No, build a deck with 2 copies of def 5!).
    let _ = (l_hand, r_priv);
    let deck_dup = [0, 1, 2, 3, 4, 5, 5, 1, 1, 1, 2, 2, 0, 1].map(CardDefId);
    let spec_dup = MatchSpec::with_programs(
        test_format(),
        spec_c.card_defs.clone(),
        vec![],
        &deck_dup,
        &deck_dup,
    )
    .unwrap();
    for rev_first in [false, true] {
        let mut st_d = ready_main_state(&spec_dup, 3);
        let lh = take_from_deck(&mut st_d, &spec_dup, Seat::P0, 4);
        let r_a = take_from_deck(&mut st_d, &spec_dup, Seat::P0, 5);
        let r_b = take_from_deck(&mut st_d, &spec_dup, Seat::P0, 5);
        st_d.push_pile_back(hand_pile(Seat::P0), lh, Zone::Hand, reveal_bit_for(Seat::P0));
        if rev_first {
            st_d.push_pile_back(hand_pile(Seat::P0), r_a, Zone::Hand, REVEAL_PUBLIC | REVEAL_P0 | REVEAL_P1);
            st_d.push_pile_back(hand_pile(Seat::P0), r_b, Zone::Hand, reveal_bit_for(Seat::P0));
        } else {
            st_d.push_pile_back(hand_pile(Seat::P0), r_b, Zone::Hand, reveal_bit_for(Seat::P0));
            st_d.push_pile_back(hand_pile(Seat::P0), r_a, Zone::Hand, REVEAL_PUBLIC | REVEAL_P0 | REVEAL_P1);
        }
        st_d.apply_action(&spec_dup, Action::PlayTrainer { def_id: CardDefId(4) }).unwrap();
        assert!(
            st_d.player_view(&spec_dup, Seat::P1).opp_revealed_hand.is_empty(),
            "publicly revealed partner copy must always be consumed first (rev_first={rev_first})"
        );
        st_d.verify_invariants().unwrap();
    }
    // Two publicly revealed copies of the same partner CardDefId always consume the min CardId
    // regardless of hand order (zero printing/ext_id leak!).
    let mut chosen_partners = [NONE_U8; 2];
    for (idx, a_first) in [true, false].into_iter().enumerate() {
        let mut st_d = ready_main_state(&spec_dup, 3);
        let lh = take_from_deck(&mut st_d, &spec_dup, Seat::P0, 4);
        let r_a = take_from_deck(&mut st_d, &spec_dup, Seat::P0, 5);
        let r_b = take_from_deck(&mut st_d, &spec_dup, Seat::P0, 5);
        st_d.push_pile_back(hand_pile(Seat::P0), lh, Zone::Hand, reveal_bit_for(Seat::P0));
        if a_first {
            st_d.push_pile_back(hand_pile(Seat::P0), r_a, Zone::Hand, REVEAL_PUBLIC | REVEAL_P0 | REVEAL_P1);
            st_d.push_pile_back(hand_pile(Seat::P0), r_b, Zone::Hand, REVEAL_PUBLIC | REVEAL_P0 | REVEAL_P1);
        } else {
            st_d.push_pile_back(hand_pile(Seat::P0), r_b, Zone::Hand, REVEAL_PUBLIC | REVEAL_P0 | REVEAL_P1);
            st_d.push_pile_back(hand_pile(Seat::P0), r_a, Zone::Hand, REVEAL_PUBLIC | REVEAL_P0 | REVEAL_P1);
        }
        st_d.apply_action(&spec_dup, Action::PlayTrainer { def_id: CardDefId(4) }).unwrap();
        chosen_partners[idx] = st_d.cards[st_d.header.stadium_card as usize].next;
        st_d.verify_invariants().unwrap();
    }
    assert_eq!(chosen_partners[0], chosen_partners[1], "equal-def public partner selection is order-independent");
    rebuilt.verify_invariants().unwrap();
}

#[test]
fn m7a_second_attack_condition_shield_stadium_and_lock_suppression() {
    let mut spec = expansion_spec(vec![]);
    spec.card_defs[0].passive = PassiveEffect::AllowSecondAttackWhileConditionShieldStadium;
    spec.card_defs[0].attacks[0].as_mut().unwrap().base_damage = 200;
    spec.card_defs[0].attacks[0].as_mut().unwrap().cost = EnergyCost::colorless(0);
    spec.card_defs[3].passive = PassiveEffect::ClearAndPreventConditionsWithEnergyStadium;
    let mut st = ready_main_state(&spec, 3);
    let b1 = move_def_deck_to_bench(&mut st, &spec, Seat::P1, CardDefId(1));
    let stad = take_from_deck(&mut st, &spec, Seat::P0, 3);
    st.play_stadium(&spec, Seat::P0, stad);
    // Move a Basic to P0 hand to verify hand plays are disallowed during the 2nd-attack window.
    move_def_deck_to_hand(&mut st, &spec, Seat::P0, CardDefId(1));

    // 1. Attack #1 KOs P1 Active -> P0 takes 1 Prize -> P1 promotes b1 -> P0 enters 2nd-attack window!
    let mut st_locked = st.snapshot();
    st.apply_action(&spec, Action::Attack { attack_idx: 0 }).unwrap();
    // Drain prize/promote prompts.
    while st.phase() == Phase::AwaitPrompt {
        let act = st.legal_actions(&spec).as_slice()[0];
        st.apply_action(&spec, act).unwrap();
    }
    assert_eq!(st.phase(), Phase::Main);
    assert_eq!(st.active_seat(), Seat::P0);
    assert_eq!(
        st.legal_actions(&spec).as_slice(),
        &[Action::Attack { attack_idx: 0 }, Action::EndTurn],
        "second-attack window permits only Attack and EndTurn"
    );
    // Attack #2 KOs the newly promoted P1 Active -> P0 takes 2nd Prize and wins!
    let mut st_decline = st.snapshot();
    st.apply_action(&spec, Action::Attack { attack_idx: 0 }).unwrap();
    assert_eq!(st.phase(), Phase::Terminal);
    st.verify_invariants().unwrap();

    // Declining the 2nd attack via EndTurn advances cleanly to P1's turn.
    st_decline.apply_action(&spec, Action::EndTurn).unwrap();
    assert_eq!(st_decline.active_seat(), Seat::P1);
    assert_eq!(st_decline.phase(), Phase::Main);
    st_decline.verify_invariants().unwrap();

    // 2. If P1 promotes a creature locking all Abilities, 2nd-attack window is suppressed!
    spec.card_defs[1].passive = PassiveEffect::LockAbilitiesWhileActive {
        filter: BoardFilter::Any,
        opp_active_only: false,
    };
    let _ = b1;
    st_locked.apply_action(&spec, Action::Attack { attack_idx: 0 }).unwrap();
    while st_locked.phase() == Phase::AwaitPrompt {
        let act = st_locked.legal_actions(&spec).as_slice()[0];
        st_locked.apply_action(&spec, act).unwrap();
    }
    assert_eq!(st_locked.active_seat(), Seat::P1, "ability lock suppresses 2nd attack");
    st_locked.verify_invariants().unwrap();
}

#[test]
fn v9_closes_all_v8_and_private_hand_top_deck_probes() {
    let pick_ins = |bottom: bool, min: u8, filter: CardFilter| {
        if bottom {
            Instr::BottomDeckPick {
                look: 2,
                min,
                max: 2,
                filter,
                rest_dest: TopDeckRest::Discard,
                reveal_public: false,
            }
        } else {
            Instr::TopDeckPick {
                look: 2,
                min,
                max: 2,
                filter,
                rest_dest: TopDeckRest::Discard,
                reveal_public: false,
                dest: PickDest::ActorHand,
            }
        }
    };
    let prep = |spec: &MatchSpec, bottom: bool, a: (u16, bool), b: (u16, bool)| {
        let mut st = ready_main_state(spec, 23);
        for (id, public) in [b, a] {
            let c = take_from_deck(&mut st, spec, Seat::P0, id);
            let mask = if public {
                REVEAL_PUBLIC | REVEAL_P0 | REVEAL_P1
            } else {
                0
            };
            if bottom {
                st.push_pile_back(deck_pile(Seat::P0), c, Zone::Deck, mask);
            } else {
                st.push_pile_front(deck_pile(Seat::P0), c, Zone::Deck, mask);
            }
        }
        st
    };
    let eq_view = |a: &MatchState, b: &MatchState, spec: &MatchSpec, v: Seat| {
        let av = a.player_view(spec, v);
        let bv = b.player_view(spec, v);
        assert_eq!(av.infoset_hash(), bv.infoset_hash());
        assert_eq!(av, bv);
    };

    // 1. P1-1: forced private pick order never leaks mid-prompt, then settles both public.
    for bottom in [false, true] {
        let spec = expansion_spec(vec![pick_ins(bottom, 2, CardFilter::Any)]);
        let mut a = prep(&spec, bottom, (5, true), (6, true));
        run_main_program(&mut a, &spec);
        let mut b = a.snapshot();
        a.apply_action(&spec, Action::ChooseCardDef { def_id: CardDefId(5) })
            .unwrap();
        b.apply_action(&spec, Action::ChooseCardDef { def_id: CardDefId(6) })
            .unwrap();
        eq_view(&a, &b, &spec, Seat::P1);
        assert!(a.player_view(&spec, Seat::P1).opp_revealed_hand.is_empty());
        for seed in 0..16 {
            let ca = a.clone_with_permuted_hidden(&spec, Seat::P1, seed);
            let cb = b.clone_with_permuted_hidden(&spec, Seat::P1, seed);
            eq_view(&ca, &cb, &spec, Seat::P1);
            eq_view(&ca, &cb, &spec, Seat::P0);
        }
        a.apply_action(&spec, Action::ChooseCardDef { def_id: CardDefId(6) })
            .unwrap();
        b.apply_action(&spec, Action::ChooseCardDef { def_id: CardDefId(5) })
            .unwrap();
        eq_view(&a, &b, &spec, Seat::P1);
        assert_eq!(
            a.player_view(&spec, Seat::P1).opp_revealed_hand,
            vec![CardDefId(5), CardDefId(6)]
        );
    }

    // 2. P1-2: private filtered top/bottom deck picks into hand are rejected at admission.
    for bottom in [false, true] {
        assert!(try_expansion_spec(vec![pick_ins(bottom, 2, CardFilter::AnyCreature)]).is_err());
    }

    // 3. P1-3: public discard of duplicate in partial bottom group preserves prize support.
    {
        let spec_shuf = expansion_spec(vec![Instr::ShuffleHandToBottomDeck {
            seat: RelSeat::Actor,
        }]);
        let mut a = ready_main_state(&spec_shuf, 23);
        for pub_flag in [true, false] {
            let c = take_from_deck(&mut a, &spec_shuf, Seat::P0, 2);
            a.push_pile_back(
                hand_pile(Seat::P0),
                c,
                Zone::Hand,
                REVEAL_P0 | if pub_flag { REVEAL_PUBLIC } else { 0 },
            );
        }
        run_main_program(&mut a, &spec_shuf);
        a.apply_chance(&spec_shuf, 0).unwrap();
        let spec_disc = expansion_spec(vec![Instr::DiscardTopDeck {
            seat: RelSeat::Actor,
            count: 1,
        }]);
        let d = deck_pile(Seat::P0);
        a.draw_cards(Seat::P0, usize::from(a.piles[d].len) - 2);
        let mut b = a.snapshot();
        let c = b.pop_pile_front(d).unwrap();
        let m = b.cards[c.0 as usize].reveal_mask;
        let f = b.cards[c.0 as usize].flags;
        b.push_pile_back(d, c, Zone::Deck, m);
        b.cards[c.0 as usize].flags = f;
        eq_view(&a, &b, &spec_disc, Seat::P1);
        run_main_program(&mut a, &spec_disc);
        run_main_program(&mut b, &spec_disc);
        eq_view(&a, &b, &spec_disc, Seat::P1);
        for seed in 0..64 {
            let x = a.clone_with_permuted_hidden(&spec_disc, Seat::P1, seed);
            let y = b.clone_with_permuted_hidden(&spec_disc, Seat::P1, seed);
            let px = x
                .find_first_in_pile_by_def(&spec_disc, prize_pile(Seat::P0), CardDefId(2))
                .is_some();
            let py = y
                .find_first_in_pile_by_def(&spec_disc, prize_pile(Seat::P0), CardDefId(2))
                .is_some();
            assert_eq!(px, py, "seed {seed}");
        }
    }

    // 4. P1-4: random hand discard of duplicate never leaks physical hand order.
    {
        let spec = expansion_spec(vec![Instr::DiscardRandomHand {
            seat: RelSeat::Actor,
            count: 1,
        }]);
        let mut a = ready_main_state(&spec, 23);
        for pubbit in [REVEAL_PUBLIC, 0] {
            let c = take_from_deck(&mut a, &spec, Seat::P0, 2);
            a.push_pile_back(hand_pile(Seat::P0), c, Zone::Hand, REVEAL_P0 | pubbit);
        }
        run_main_program(&mut a, &spec);
        let mut b = a.snapshot();
        let h = hand_pile(Seat::P0);
        let c = b.pop_pile_front(h).unwrap();
        let m = b.cards[c.0 as usize].reveal_mask;
        b.push_pile_back(h, c, Zone::Hand, m);
        eq_view(&a, &b, &spec, Seat::P1);
        a.apply_chance(&spec, 0).unwrap();
        b.apply_chance(&spec, 0).unwrap();
        eq_view(&a, &b, &spec, Seat::P1);
        assert!(a.player_view(&spec, Seat::P1).opp_revealed_hand.is_empty());
    }

    // 5. P2-1 & P2-2: optional private pick over public pair never discards outside {5,6}
    // and deduces the surviving hand card once the other is discarded.
    for bottom in [false, true] {
        let spec = expansion_spec(vec![pick_ins(bottom, 1, CardFilter::Any)]);
        let mut a = prep(&spec, bottom, (5, true), (6, true));
        run_main_program(&mut a, &spec);
        let mut b = a.snapshot();
        a.apply_action(&spec, Action::ChooseCardDef { def_id: CardDefId(5) })
            .unwrap();
        b.apply_action(&spec, Action::ChooseCardDef { def_id: CardDefId(6) })
            .unwrap();
        eq_view(&a, &b, &spec, Seat::P1);
        for seed in 0..32 {
            let mut x = a.clone_with_permuted_hidden(&spec, Seat::P1, seed);
            let mut y = b.clone_with_permuted_hidden(&spec, Seat::P1, seed);
            eq_view(&x, &y, &spec, Seat::P0);
            eq_view(&x, &y, &spec, Seat::P1);
            x.apply_action(&spec, Action::Done).unwrap();
            y.apply_action(&spec, Action::Done).unwrap();
            eq_view(&x, &y, &spec, Seat::P1);
            let disc = x.player_view(&spec, Seat::P1).opp_discard[0];
            assert!(
                disc == CardDefId(5) || disc == CardDefId(6),
                "impossible discard {disc:?}"
            );
        }
        a.apply_action(&spec, Action::Done).unwrap();
        let av = a.player_view(&spec, Seat::P1);
        assert_eq!(av.opp_discard, vec![CardDefId(6)]);
        assert_eq!(av.opp_revealed_hand, vec![CardDefId(5)]);
    }

    // 6. P2-2: deterministic draws & full public bottom group keep REVEAL_PUBLIC in hand.
    for ins in [Instr::Draw { seat: RelSeat::Actor, count: 1 }, Instr::TopDeckSplit { look: 1 }] {
        let spec = expansion_spec(vec![ins]);
        let mut st = prep(&spec, false, (5, true), (6, false));
        run_main_program(&mut st, &spec);
        assert_eq!(
            st.player_view(&spec, Seat::P1).opp_revealed_hand,
            vec![CardDefId(5)]
        );
    }
    {
        let spec = expansion_spec(vec![Instr::Draw {
            seat: RelSeat::Actor,
            count: 1,
        }]);
        let mut draw = prep(&spec, false, (5, true), (6, false));
        draw.header.phase = Phase::TurnStartDraw as u8;
        draw.advance(&spec);
        assert_eq!(
            draw.player_view(&spec, Seat::P1).opp_revealed_hand,
            vec![CardDefId(5)]
        );
    }
    {
        let spec_shuf = expansion_spec(vec![Instr::ShuffleHandToBottomDeck {
            seat: RelSeat::Actor,
        }]);
        let mut grp = ready_main_state(&spec_shuf, 23);
        for def in [5, 6] {
            let c = take_from_deck(&mut grp, &spec_shuf, Seat::P0, def);
            grp.push_pile_back(hand_pile(Seat::P0), c, Zone::Hand, REVEAL_P0 | REVEAL_PUBLIC);
        }
        run_main_program(&mut grp, &spec_shuf);
        grp.apply_chance(&spec_shuf, 0).unwrap();
        let spec = expansion_spec(vec![pick_ins(true, 2, CardFilter::Any)]);
        run_main_program(&mut grp, &spec);
        grp.apply_action(&spec, Action::ChooseCardDef { def_id: CardDefId(5) })
            .unwrap();
        grp.apply_action(&spec, Action::ChooseCardDef { def_id: CardDefId(6) })
            .unwrap();
        assert_eq!(
            grp.player_view(&spec, Seat::P1).opp_revealed_hand,
            vec![CardDefId(5), CardDefId(6)]
        );
    }

    // 7. P2-3: own_pending_bottom stays empty during AttachToChosenActorSlots.
    {
        let spec = expansion_spec(vec![Instr::TopDeckPick {
            look: 1,
            min: 1,
            max: 1,
            filter: CardFilter::BasicEnergy,
            rest_dest: TopDeckRest::Bottom,
            reveal_public: false,
            dest: PickDest::AttachToChosenActorSlots,
        }]);
        let mut st = prep(&spec, false, (2, false), (5, false));
        run_main_program(&mut st, &spec);
        st.apply_action(&spec, Action::ChooseCardDef { def_id: CardDefId(2) })
            .unwrap();
        assert!(st.player_view(&spec, Seat::P0).own_pending_bottom.is_empty());
    }

    // 8. Private hand-to-top-deck P1 & P2: moving 1 card privately from hand to top of
    // deck never leaks which card moved (len>1) and preserves opp_deck_known_top when forced (len==1).
    {
        let spec = expansion_spec(vec![Instr::PickFromZone {
            zone_owner: RelSeat::Actor,
            src: PickZone::Hand,
            filter: CardFilter::Any,
            min: 1,
            max: 1,
            dest: PickDest::ActorTopDeckOrdered,
            reveal_public: false,
            distinct_elements: false,
        }]);
        // P1: 2-card hand [5 (public), 2 (hidden)]
        let mut a = ready_main_state(&spec, 23);
        let c5 = take_from_deck(&mut a, &spec, Seat::P0, 5);
        let c2 = take_from_deck(&mut a, &spec, Seat::P0, 2);
        a.push_pile_back(hand_pile(Seat::P0), c5, Zone::Hand, REVEAL_P0 | REVEAL_PUBLIC);
        a.push_pile_back(hand_pile(Seat::P0), c2, Zone::Hand, REVEAL_P0);
        run_main_program(&mut a, &spec);
        let mut b = a.snapshot();
        a.apply_action(&spec, Action::ChooseCardDef { def_id: CardDefId(5) })
            .unwrap();
        b.apply_action(&spec, Action::ChooseCardDef { def_id: CardDefId(2) })
            .unwrap();
        eq_view(&a, &b, &spec, Seat::P1);
        assert!(a.player_view(&spec, Seat::P1).opp_revealed_hand.is_empty());
        assert!(a.player_view(&spec, Seat::P1).opp_deck_known_top.is_empty());

        // P2: 1-card hand [5 (public)] -> forced onto known top of deck
        let mut sole = ready_main_state(&spec, 23);
        let c5s = take_from_deck(&mut sole, &spec, Seat::P0, 5);
        sole.push_pile_back(
            hand_pile(Seat::P0),
            c5s,
            Zone::Hand,
            REVEAL_P0 | REVEAL_PUBLIC,
        );
        run_main_program(&mut sole, &spec);
        sole.apply_action(&spec, Action::ChooseCardDef { def_id: CardDefId(5) })
            .unwrap();
        assert_eq!(
            sole.player_view(&spec, Seat::P1).opp_deck_known_top,
            vec![CardDefId(5)]
        );
    }
}

#[test]
fn v10_closes_all_v9_p1_and_p2_probes() {
    let eq_view = |a: &MatchState, b: &MatchState, spec: &MatchSpec, v: Seat| {
        let av = a.player_view(spec, v);
        let bv = b.player_view(spec, v);
        assert_eq!(av.infoset_hash(), bv.infoset_hash());
        assert_eq!(av, bv);
    };
    let pick_ins = |bottom: bool, min: u8, filter: CardFilter| {
        if bottom {
            Instr::BottomDeckPick {
                look: 2,
                min,
                max: 2,
                filter,
                rest_dest: TopDeckRest::Discard,
                reveal_public: false,
            }
        } else {
            Instr::TopDeckPick {
                look: 2,
                min,
                max: 2,
                filter,
                rest_dest: TopDeckRest::Discard,
                reveal_public: false,
                dest: PickDest::ActorHand,
            }
        }
    };
    let prep = |spec: &MatchSpec, bottom: bool, a: (u16, bool), b: (u16, bool)| {
        let mut st = ready_main_state(spec, 23);
        for (id, public) in [b, a] {
            let c = take_from_deck(&mut st, spec, Seat::P0, id);
            let mask = if public {
                REVEAL_PUBLIC | REVEAL_P0 | REVEAL_P1
            } else {
                0
            };
            if bottom {
                st.push_pile_back(deck_pile(Seat::P0), c, Zone::Deck, mask);
            } else {
                st.push_pile_front(deck_pile(Seat::P0), c, Zone::Deck, mask);
            }
        }
        st
    };

    // P1-1a & P1-1b: returned card loses opp visibility bit on private hand-to-top and random discard.
    {
        let ret = Instr::MoveHostEnergy {
            min: 0,
            max: u8::MAX,
            filter: CardFilter::BasicEnergy,
            to_hand: true,
            to_deck: false,
        };
        let spec = expansion_spec(vec![
            ret,
            Instr::PickFromZone {
                zone_owner: RelSeat::Actor,
                src: PickZone::Hand,
                filter: CardFilter::Any,
                min: 1,
                max: 1,
                dest: PickDest::ActorTopDeckOrdered,
                reveal_public: false,
                distinct_elements: false,
            },
        ]);
        let mut a = ready_main_state(&spec, 23);
        attach_from_deck(&mut a, &spec, Seat::P0, 2, 0);
        let c5 = take_from_deck(&mut a, &spec, Seat::P0, 5);
        a.push_pile_back(hand_pile(Seat::P0), c5, Zone::Hand, REVEAL_P0);
        run_main_program(&mut a, &spec);
        let mut b = a.snapshot();
        a.apply_action(&spec, Action::ChooseCardDef { def_id: CardDefId(2) })
            .unwrap();
        b.apply_action(&spec, Action::ChooseCardDef { def_id: CardDefId(5) })
            .unwrap();
        eq_view(&a, &b, &spec, Seat::P1);

        let spec_r = expansion_spec(vec![
            ret,
            Instr::DiscardRandomHand {
                seat: RelSeat::Actor,
                count: 1,
            },
        ]);
        let mut ra = ready_main_state(&spec_r, 23);
        attach_from_deck(&mut ra, &spec_r, Seat::P0, 2, 0);
        let c2 = take_from_deck(&mut ra, &spec_r, Seat::P0, 2);
        ra.push_pile_back(hand_pile(Seat::P0), c2, Zone::Hand, REVEAL_P0);
        run_main_program(&mut ra, &spec_r);
        let mut rb = ra.snapshot();
        let h = hand_pile(Seat::P0);
        let c = rb.pop_pile_front(h).unwrap();
        let m = rb.cards[c.0 as usize].reveal_mask;
        rb.push_pile_back(h, c, Zone::Hand, m);
        eq_view(&ra, &rb, &spec_r, Seat::P1);
        ra.apply_chance(&spec_r, 0).unwrap();
        rb.apply_chance(&spec_r, 0).unwrap();
        eq_view(&ra, &rb, &spec_r, Seat::P1);
    }

    // P1-2: declining BottomDeckPick over public bottom group preserves unordered group.
    {
        let spec_sh = expansion_spec(vec![Instr::ShuffleHandToBottomDeck {
            seat: RelSeat::Actor,
        }]);
        let mut a = ready_main_state(&spec_sh, 23);
        for def in [5, 6] {
            let c = take_from_deck(&mut a, &spec_sh, Seat::P0, def);
            a.push_pile_back(hand_pile(Seat::P0), c, Zone::Hand, REVEAL_P0 | REVEAL_PUBLIC);
        }
        run_main_program(&mut a, &spec_sh);
        a.apply_chance(&spec_sh, 0).unwrap();
        let spec = expansion_spec(vec![Instr::BottomDeckPick {
            look: 2,
            min: 0,
            max: 1,
            filter: CardFilter::Any,
            rest_dest: TopDeckRest::Bottom,
            reveal_public: false,
        }]);
        let mut b = a.snapshot();
        let d = deck_pile(Seat::P0);
        let tail = b.pop_pile_back(d).unwrap();
        let prev = b.pop_pile_back(d).unwrap();
        for c in [tail, prev] {
            let m = b.cards[c.0 as usize].reveal_mask;
            let f = b.cards[c.0 as usize].flags;
            b.push_pile_back(d, c, Zone::Deck, m);
            b.cards[c.0 as usize].flags = f;
        }
        eq_view(&a, &b, &spec, Seat::P1);
        run_main_program(&mut a, &spec);
        run_main_program(&mut b, &spec);
        a.apply_action(&spec, Action::Done).unwrap();
        b.apply_action(&spec, Action::Done).unwrap();
        eq_view(&a, &b, &spec, Seat::P1);
    }

    // P1-3: concealed starred duplicate public discard (hand and deck) preserves prize support.
    {
        let spec = expansion_spec(vec![Instr::DiscardRandomHand {
            seat: RelSeat::Actor,
            count: 1,
        }]);
        let mut a = ready_main_state(&spec, 23);
        for extra in [crate::state::REVEAL_KNOWN_NOT_PRIZE, 0] {
            let c = take_from_deck(&mut a, &spec, Seat::P0, 2);
            a.push_pile_back(hand_pile(Seat::P0), c, Zone::Hand, REVEAL_P0 | extra);
        }
        let mut b = a.snapshot();
        let h = hand_pile(Seat::P0);
        let c = b.pop_pile_front(h).unwrap();
        let m = b.cards[c.0 as usize].reveal_mask;
        b.push_pile_back(h, c, Zone::Hand, m);
        run_main_program(&mut a, &spec);
        run_main_program(&mut b, &spec);
        a.apply_chance(&spec, 0).unwrap();
        b.apply_chance(&spec, 0).unwrap();
        for seed in 0..64 {
            let x = a.clone_with_permuted_hidden(&spec, Seat::P1, seed);
            let y = b.clone_with_permuted_hidden(&spec, Seat::P1, seed);
            assert_eq!(
                x.find_first_in_pile_by_def(&spec, prize_pile(Seat::P0), CardDefId(2)).is_some(),
                y.find_first_in_pile_by_def(&spec, prize_pile(Seat::P0), CardDefId(2)).is_some(),
                "hand seed {seed}"
            );
        }

        let spec_d = expansion_spec(vec![Instr::DiscardTopDeck {
            seat: RelSeat::Actor,
            count: 1,
        }]);
        let mut da = ready_main_state(&spec_d, 23);
        let d = deck_pile(Seat::P0);
        let k = take_from_deck(&mut da, &spec_d, Seat::P0, 2);
        let u = take_from_deck(&mut da, &spec_d, Seat::P0, 2);
        let mut db = da.snapshot();
        for (s, ord) in [(&mut da, [k, u]), (&mut db, [u, k])] {
            for c in ord {
                s.push_pile_front(
                    d,
                    c,
                    Zone::Deck,
                    if c == k { crate::state::REVEAL_KNOWN_NOT_PRIZE } else { 0 },
                );
            }
        }
        run_main_program(&mut da, &spec_d);
        run_main_program(&mut db, &spec_d);
        for seed in 0..64 {
            let x = da.clone_with_permuted_hidden(&spec_d, Seat::P1, seed);
            let y = db.clone_with_permuted_hidden(&spec_d, Seat::P1, seed);
            assert_eq!(
                x.find_first_in_pile_by_def(&spec_d, prize_pile(Seat::P0), CardDefId(2)).is_some(),
                y.find_first_in_pile_by_def(&spec_d, prize_pile(Seat::P0), CardDefId(2)).is_some(),
                "deck seed {seed}"
            );
        }
    }

    // P1-4: resampling never promotes an unrelated private bottom-group card to public.
    {
        let sh = expansion_spec(vec![Instr::ShuffleHandToBottomDeck {
            seat: RelSeat::Actor,
        }]);
        let spec = expansion_spec(vec![pick_ins(false, 2, CardFilter::Any)]);
        let build = |id| {
            let mut s = ready_main_state(&sh, 23);
            for def in [id, 1] {
                let c = take_from_deck(&mut s, &sh, Seat::P0, def);
                s.push_pile_back(hand_pile(Seat::P0), c, Zone::Hand, REVEAL_P0);
            }
            run_main_program(&mut s, &sh);
            s.apply_chance(&sh, 0).unwrap();
            for (def, m) in [(2, 0), (6, REVEAL_PUBLIC | REVEAL_P0)] {
                let c = take_from_deck(&mut s, &spec, Seat::P0, def);
                s.push_pile_front(deck_pile(Seat::P0), c, Zone::Deck, m);
            }
            run_main_program(&mut s, &spec);
            s
        };
        let a = build(5);
        let b = build(0);
        eq_view(&a, &b, &spec, Seat::P1);
        for seed in 0..64 {
            let mut sa = a.clone_with_permuted_hidden(&spec, Seat::P1, seed);
            let mut sb = b.clone_with_permuted_hidden(&spec, Seat::P1, seed);
            for s in [&mut sa, &mut sb] {
                let defs = s.player_view(&spec, Seat::P0).own_revealed;
                for d in defs {
                    s.apply_action(&spec, Action::ChooseCardDef { def_id: d }).unwrap();
                }
            }
            eq_view(&sa, &sb, &spec, Seat::P1);
        }
    }

    // P1-5: public deck search conceals known deck top before shuffle.
    {
        let spec = expansion_spec(vec![Instr::PickFromZone {
            zone_owner: RelSeat::Actor,
            src: PickZone::Deck,
            filter: CardFilter::BasicEnergy,
            min: 1,
            max: 1,
            dest: PickDest::ActorHand,
            reveal_public: true,
            distinct_elements: false,
        }]);
        let mut a = ready_main_state(&spec, 23);
        let d = deck_pile(Seat::P0);
        let known = take_from_deck(&mut a, &spec, Seat::P0, 6);
        let hidden = take_from_deck(&mut a, &spec, Seat::P0, 2);
        let tool = take_from_deck(&mut a, &spec, Seat::P0, 5);
        let mut b = a.snapshot();
        for (s, seq) in [(&mut a, [hidden, known, tool]), (&mut b, [tool, known, hidden])] {
            for c in seq.into_iter().rev() {
                s.push_pile_front(
                    d,
                    c,
                    Zone::Deck,
                    if c == known { REVEAL_PUBLIC | REVEAL_P0 } else { 0 },
                );
            }
        }
        run_main_program(&mut a, &spec);
        run_main_program(&mut b, &spec);
        a.apply_action(&spec, Action::ChooseCardDef { def_id: CardDefId(2) })
            .unwrap();
        b.apply_action(&spec, Action::ChooseCardDef { def_id: CardDefId(2) })
            .unwrap();
        eq_view(&a, &b, &spec, Seat::P1);
    }

    // P1-6: optional hand effects enter AwaitPrompt uniformly without revealing matches.
    for ins in [
        Instr::AttachToDistinctTargets {
            src: PickZone::Hand,
            card_filter: CardFilter::BasicEnergy,
            board_filter: BoardFilter::Any,
            min_targets: 0,
            max_targets: 1,
            counters_on_attached: 0,
            poison_if_active: false,
            heal_amount: 0,
        },
        Instr::PickFromZone {
            zone_owner: RelSeat::Actor,
            src: PickZone::Hand,
            filter: CardFilter::BasicEnergy,
            min: 0,
            max: 1,
            dest: PickDest::ActorDiscard,
            reveal_public: true,
            distinct_elements: false,
        },
    ] {
        let spec = expansion_spec(vec![ins]);
        let mut a = ready_main_state(&spec, 23);
        let mut b = a.snapshot();
        let c2 = take_from_deck(&mut a, &spec, Seat::P0, 2);
        a.push_pile_back(hand_pile(Seat::P0), c2, Zone::Hand, REVEAL_P0);
        let c5 = take_from_deck(&mut b, &spec, Seat::P0, 5);
        b.push_pile_back(hand_pile(Seat::P0), c5, Zone::Hand, REVEAL_P0);
        run_main_program(&mut a, &spec);
        run_main_program(&mut b, &spec);
        eq_view(&a, &b, &spec, Seat::P1);
        assert_eq!(a.phase(), Phase::AwaitPrompt);
    }

    // P2-1: private filtered top/bottom deck picks into hand are rejected at admission.
    for bottom in [false, true] {
        assert!(try_expansion_spec(vec![pick_ins(bottom, 1, CardFilter::AnyCreature)]).is_err());
    }

    // P2-2 & P2-3: partial-public look pins public card pre-pick and deduces survivor post-discard.
    for bottom in [false, true] {
        let spec = expansion_spec(vec![pick_ins(bottom, 1, CardFilter::Any)]);
        let mut s = prep(&spec, bottom, (6, true), (5, false));
        run_main_program(&mut s, &spec);
        for seed in 0..32 {
            let w = s.clone_with_permuted_hidden(&spec, Seat::P1, seed);
            assert!(w.player_view(&spec, Seat::P0).own_revealed.contains(&CardDefId(6)));
        }
        s.apply_action(&spec, Action::ChooseCardDef { def_id: CardDefId(6) })
            .unwrap();
        s.apply_action(&spec, Action::Done).unwrap();
        let v = s.player_view(&spec, Seat::P1);
        assert_eq!(v.opp_discard, vec![CardDefId(5)]);
        assert_eq!(v.opp_revealed_hand, vec![CardDefId(6)]);
    }

    // P2-4: owner remembers deterministic private placement onto ActorDeck.
    {
        let spec = expansion_spec(vec![Instr::PickFromZone {
            zone_owner: RelSeat::Actor,
            src: PickZone::Hand,
            filter: CardFilter::Any,
            min: 1,
            max: 1,
            dest: PickDest::ActorDeck,
            reveal_public: false,
            distinct_elements: false,
        }]);
        let mut s = ready_main_state(&spec, 23);
        let c5 = take_from_deck(&mut s, &spec, Seat::P0, 5);
        s.push_pile_back(hand_pile(Seat::P0), c5, Zone::Hand, REVEAL_P0);
        run_main_program(&mut s, &spec);
        s.apply_action(&spec, Action::ChooseCardDef { def_id: CardDefId(5) })
            .unwrap();
        let d = deck_pile(Seat::P0);
        for seed in 0..32 {
            let w = s.clone_with_permuted_hidden(&spec, Seat::P0, seed);
            assert_eq!(spec.def_id_of(CardId(w.piles[d].tail)), CardDefId(5));
        }
    }
}

#[test]
fn v11_closes_all_v10_probes() {
    let eq_view = |a: &MatchState, b: &MatchState, spec: &MatchSpec, v: Seat| {
        let av = a.player_view(spec, v);
        let bv = b.player_view(spec, v);
        assert_eq!(av.infoset_hash(), bv.infoset_hash());
        assert_eq!(av.legal_actions, bv.legal_actions);
        assert_eq!(av, bv);
    };
    let push_hand = |s: &mut MatchState, spec: &MatchSpec, def: u16, extra: u8| {
        let c = take_from_deck(s, spec, Seat::P0, def);
        s.push_pile_back(hand_pile(Seat::P0), c, Zone::Hand, REVEAL_P0 | extra);
    };
    let push_tail = |s: &mut MatchState, spec: &MatchSpec, defs: &[u16]| {
        for &id in defs {
            let c = take_from_deck(s, spec, Seat::P0, id);
            let m = s.cards[c.0 as usize].reveal_mask;
            s.push_pile_back(deck_pile(Seat::P0), c, Zone::Deck, m);
        }
    };
    let choose = |s: &mut MatchState, spec: &MatchSpec, id: u16| {
        s.apply_action(spec, Action::ChooseCardDef { def_id: CardDefId(id) })
            .unwrap();
        s.verify_invariants().unwrap();
    };
    let pick_ins = |bottom: bool, min: u8, filter: CardFilter| {
        if bottom {
            Instr::BottomDeckPick {
                look: 2,
                min,
                max: 2,
                filter,
                rest_dest: TopDeckRest::Discard,
                reveal_public: false,
            }
        } else {
            Instr::TopDeckPick {
                look: 2,
                min,
                max: 2,
                filter,
                rest_dest: TopDeckRest::Discard,
                reveal_public: false,
                dest: PickDest::ActorHand,
            }
        }
    };
    let prep = |spec: &MatchSpec, bottom: bool, a: (u16, bool), b: (u16, bool)| {
        let mut st = ready_main_state(spec, 23);
        for (id, public) in [b, a] {
            let c = take_from_deck(&mut st, spec, Seat::P0, id);
            let mask = if public { REVEAL_PUBLIC | REVEAL_P0 | REVEAL_P1 } else { 0 };
            if bottom {
                st.push_pile_back(deck_pile(Seat::P0), c, Zone::Deck, mask);
            } else {
                st.push_pile_front(deck_pile(Seat::P0), c, Zone::Deck, mask);
            }
        }
        st.verify_invariants().unwrap();
        st
    };
    let bottom_pair = |a_def: u16, b_def: u16, both_public: bool| {
        let spec = expansion_spec(vec![Instr::ShuffleHandToBottomDeck { seat: RelSeat::Actor }]);
        let mut st = ready_main_state(&spec, 23);
        for (d, public) in [(a_def, true), (b_def, both_public)] {
            push_hand(&mut st, &spec, d, if public { REVEAL_PUBLIC } else { 0 });
        }
        run_main_program(&mut st, &spec);
        st.apply_chance(&spec, 0).unwrap();
        st.verify_invariants().unwrap();
        (spec, st)
    };
    let legacy_spec = |effect: SimpleEffect| {
        let mut spec = expansion_spec(vec![]);
        let mut item = trainer_card(3, 14, TrainerKind::Item, None);
        item.trainer_effect = Some(effect);
        spec.card_defs[3] = item;
        spec
    };

    // 1. witness10_mixed_decline: declining BottomDeckPick over mixed hidden + bottom-group cards
    //    must not promote the hidden card into the public bottom group.
    {
        let spec = expansion_spec(vec![
            Instr::ShuffleHandToBottomDeck { seat: RelSeat::Actor },
            Instr::BottomDeckPick {
                look: 3,
                min: 0,
                max: 1,
                filter: CardFilter::Any,
                rest_dest: TopDeckRest::Bottom,
                reveal_public: false,
            },
        ]);
        let build = |id: u16| {
            let mut s = ready_main_state(&spec, 23);
            push_tail(&mut s, &spec, &[id]);
            for d in [5, 6] {
                push_hand(&mut s, &spec, d, REVEAL_PUBLIC);
            }
            s
        };
        let mut a = build(2);
        let mut b = build(0);
        eq_view(&a, &b, &spec, Seat::P1);
        for s in [&mut a, &mut b] {
            run_main_program(s, &spec);
            s.apply_chance(&spec, 0).unwrap();
        }
        eq_view(&a, &b, &spec, Seat::P1);
        for s in [&mut a, &mut b] {
            s.apply_action(&spec, Action::Done).unwrap();
            s.verify_invariants().unwrap();
        }
        assert_eq!(
            a.player_view(&spec, Seat::P1).opp_deck_known_bottom_groups,
            b.player_view(&spec, Seat::P1).opp_deck_known_bottom_groups
        );
        eq_view(&a, &b, &spec, Seat::P1);
    }

    // 2. witness10_public_pick_group: public BottomDeckPick over unordered bottom group
    //    restores remaining group members as unordered, not ordered tail.
    {
        let sh = expansion_spec(vec![Instr::ShuffleHandToBottomDeck { seat: RelSeat::Actor }]);
        let spec = expansion_spec(vec![Instr::BottomDeckPick {
            look: 3,
            min: 0,
            max: 1,
            filter: CardFilter::Any,
            rest_dest: TopDeckRest::Bottom,
            reveal_public: true,
        }]);
        let mut a = ready_main_state(&sh, 23);
        for d in [2, 5, 6] {
            push_hand(&mut a, &sh, d, REVEAL_PUBLIC);
        }
        run_main_program(&mut a, &sh);
        a.apply_chance(&sh, 0).unwrap();
        let mut b = a.snapshot();
        push_tail(&mut a, &spec, &[5, 6]);
        push_tail(&mut b, &spec, &[6, 5]);
        eq_view(&a, &b, &spec, Seat::P1);
        for s in [&mut a, &mut b] {
            run_main_program(s, &spec);
            choose(s, &spec, 2);
        }
        eq_view(&a, &b, &spec, Seat::P1);
    }

    // 3. witness10_search_duplicate: public PickFromZone(Deck) consumes cross-pile starred duplicate.
    {
        let spec = expansion_spec(vec![Instr::PickFromZone {
            zone_owner: RelSeat::Actor,
            src: PickZone::Deck,
            filter: CardFilter::BasicEnergy,
            min: 1,
            max: 1,
            dest: PickDest::ActorHand,
            reveal_public: true,
            distinct_elements: false,
        }]);
        let mut a = ready_main_state(&spec, 23);
        let d = deck_pile(Seat::P0);
        let k = take_from_deck(&mut a, &spec, Seat::P0, 2);
        let u = take_from_deck(&mut a, &spec, Seat::P0, 2);
        let mut b = a.snapshot();
        for (s, ord) in [(&mut a, [k, u]), (&mut b, [u, k])] {
            for c in ord {
                s.push_pile_front(
                    d,
                    c,
                    Zone::Deck,
                    if c == k { crate::state::REVEAL_KNOWN_NOT_PRIZE } else { 0 },
                );
            }
        }
        eq_view(&a, &b, &spec, Seat::P1);
        for s in [&mut a, &mut b] {
            run_main_program(s, &spec);
            choose(s, &spec, 2);
        }
        eq_view(&a, &b, &spec, Seat::P1);
        for seed in 0..128 {
            let ha = a
                .clone_with_permuted_hidden(&spec, Seat::P1, seed)
                .find_first_in_pile_by_def(&spec, prize_pile(Seat::P0), CardDefId(2))
                .is_some();
            let hb = b
                .clone_with_permuted_hidden(&spec, Seat::P1, seed)
                .find_first_in_pile_by_def(&spec, prize_pile(Seat::P0), CardDefId(2))
                .is_some();
            assert_eq!(ha, hb, "search duplicate seed {seed}");
        }
    }

    // 4 & 5. witness10_optional_second_pick & witness10_optional_second_attach.
    for attach in [false, true] {
        let op = if attach {
            Instr::AttachToDistinctTargets {
                src: PickZone::Hand,
                card_filter: CardFilter::BasicEnergy,
                board_filter: BoardFilter::Any,
                min_targets: 1,
                max_targets: 2,
                counters_on_attached: 0,
                poison_if_active: false,
                heal_amount: 0,
            }
        } else {
            Instr::PickFromZone {
                zone_owner: RelSeat::Actor,
                src: PickZone::Hand,
                filter: CardFilter::BasicEnergy,
                min: 1,
                max: 2,
                dest: PickDest::ActorDiscard,
                reveal_public: true,
                distinct_elements: false,
            }
        };
        let spec = expansion_spec(vec![op]);
        let build = |id: u16| {
            let mut s = ready_main_state(&spec, 23);
            move_def_deck_to_bench(&mut s, &spec, Seat::P0, CardDefId(1));
            push_hand(&mut s, &spec, 2, REVEAL_PUBLIC);
            push_hand(&mut s, &spec, id, 0);
            s
        };
        let mut a = build(2);
        let mut b = build(5);
        eq_view(&a, &b, &spec, Seat::P1);
        for s in [&mut a, &mut b] {
            run_main_program(s, &spec);
            if attach {
                s.apply_action(&spec, Action::ChooseSlot { slot: 0 }).unwrap();
            }
            choose(s, &spec, 2);
        }
        assert_eq!(a.phase(), b.phase());
        eq_view(&a, &b, &spec, Seat::P1);
    }

    // 6. witness10_partial_filtered_hand: private filtered top-deck picks into hand are rejected at admission.
    assert!(try_expansion_spec(vec![pick_ins(false, 1, CardFilter::AnyCreature)]).is_err());

    // 7. witness10_legacy_search: legacy SearchDeckToHand conceals known deck top before shuffle.
    {
        let spec = legacy_spec(SimpleEffect::SearchDeckToHand {
            filter: CardFilter::BasicEnergy,
            min_count: 1,
            max_count: 1,
            reveal_public: true,
        });
        let mut a = ready_main_state(&spec, 23);
        push_hand(&mut a, &spec, 3, 0);
        let d = deck_pile(Seat::P0);
        let k = take_from_deck(&mut a, &spec, Seat::P0, 6);
        let h = take_from_deck(&mut a, &spec, Seat::P0, 2);
        let t = take_from_deck(&mut a, &spec, Seat::P0, 5);
        let mut b = a.snapshot();
        for (s, order) in [(&mut a, [h, k, t]), (&mut b, [t, k, h])] {
            for c in order.into_iter().rev() {
                s.push_pile_front(
                    d,
                    c,
                    Zone::Deck,
                    if c == k { REVEAL_PUBLIC | REVEAL_P0 } else { 0 },
                );
            }
        }
        eq_view(&a, &b, &spec, Seat::P1);
        for s in [&mut a, &mut b] {
            s.apply_action(&spec, Action::PlayTrainer { def_id: CardDefId(3) })
                .unwrap();
            choose(s, &spec, 2);
        }
        assert_eq!(a.phase(), Phase::AwaitChance);
        eq_view(&a, &b, &spec, Seat::P1);
    }

    // 8. witness10_legacy_draw: legacy TopDeckSplit { look: 1 } preserves public top-deck knowledge.
    {
        let spec = legacy_spec(SimpleEffect::TopDeckSplit { look: 1 });
        let mut s = prep(&spec, false, (6, true), (5, false));
        push_hand(&mut s, &spec, 3, 0);
        assert_eq!(s.player_view(&spec, Seat::P1).opp_deck_known_top, [CardDefId(6)]);
        s.apply_action(&spec, Action::PlayTrainer { def_id: CardDefId(3) })
            .unwrap();
        assert_eq!(s.player_view(&spec, Seat::P0).own_hand, [CardDefId(6)]);
        assert_eq!(s.player_view(&spec, Seat::P1).opp_revealed_hand, [CardDefId(6)]);
    }

    // 9. witness10_held_element: hidden distinct-element attachment never leaks held element via resample.
    {
        let spec = expansion_spec(vec![Instr::PickFromZone {
            zone_owner: RelSeat::Actor,
            src: PickZone::Deck,
            filter: CardFilter::AnyEnergy,
            min: 1,
            max: 2,
            dest: PickDest::AttachToChosenActorSlots,
            reveal_public: false,
            distinct_elements: true,
        }]);
        let mut a = ready_main_state(&spec, 23);
        run_main_program(&mut a, &spec);
        let mut b = a.snapshot();
        choose(&mut a, &spec, 2);
        choose(&mut b, &spec, 4);
        eq_view(&a, &b, &spec, Seat::P1);
        for seed in 0..32 {
            let mut wa = a.clone_with_permuted_hidden(&spec, Seat::P1, seed);
            let mut wb = b.clone_with_permuted_hidden(&spec, Seat::P1, seed);
            for w in [&mut wa, &mut wb] {
                w.apply_action(&spec, Action::ChooseSlot { slot: 0 }).unwrap();
                w.verify_invariants().unwrap();
            }
            assert_eq!(
                wa.player_view(&spec, Seat::P1).board[0].as_ref().unwrap().attached_energy,
                wb.player_view(&spec, Seat::P1).board[0].as_ref().unwrap().attached_energy,
                "held element seed {seed}"
            );
        }
    }

    // 10. witness10_cross_zone_public_pop: drawing + discarding unstarred copy consumes starred copy in deck.
    {
        let spec = expansion_spec(vec![
            Instr::Draw { seat: RelSeat::Actor, count: 1 },
            Instr::DiscardRandomHand { seat: RelSeat::Actor, count: 1 },
        ]);
        let mut a = ready_main_state(&spec, 23);
        let k = take_from_deck(&mut a, &spec, Seat::P0, 2);
        let u = take_from_deck(&mut a, &spec, Seat::P0, 2);
        let mut b = a.snapshot();
        for (s, ord) in [(&mut a, [k, u]), (&mut b, [u, k])] {
            for c in ord {
                s.push_pile_front(
                    deck_pile(Seat::P0),
                    c,
                    Zone::Deck,
                    if c == k { crate::state::REVEAL_KNOWN_NOT_PRIZE } else { 0 },
                );
            }
        }
        eq_view(&a, &b, &spec, Seat::P1);
        for s in [&mut a, &mut b] {
            run_main_program(s, &spec);
            s.apply_chance(&spec, 0).unwrap();
            s.verify_invariants().unwrap();
        }
        eq_view(&a, &b, &spec, Seat::P1);
        for seed in 0..128 {
            let ha = a
                .clone_with_permuted_hidden(&spec, Seat::P1, seed)
                .find_first_in_pile_by_def(&spec, prize_pile(Seat::P0), CardDefId(2))
                .is_some();
            let hb = b
                .clone_with_permuted_hidden(&spec, Seat::P1, seed)
                .find_first_in_pile_by_def(&spec, prize_pile(Seat::P0), CardDefId(2))
                .is_some();
            assert_eq!(ha, hb, "cross-zone pop seed {seed}");
        }
    }

    // 11. witness10_partial_support_after_pick: pinned public card stays inside the split slots after a pick.
    {
        let spec = expansion_spec(vec![pick_ins(false, 1, CardFilter::Any)]);
        let mut s = prep(&spec, false, (6, true), (5, false));
        run_main_program(&mut s, &spec);
        choose(&mut s, &spec, 5);
        for seed in 0..32 {
            let sample = s.clone_with_permuted_hidden(&spec, Seat::P1, seed);
            let v = sample.player_view(&spec, Seat::P0);
            assert!(
                v.own_hand.contains(&CardDefId(6)) || v.own_revealed.contains(&CardDefId(6)),
                "partial support seed {seed}"
            );
        }
    }

    // 12. witness10_private_deck_to_bottom_group: private Deck -> ActorDeck clears stale bottom-group flags.
    {
        let (_, mut a) = bottom_pair(5, 6, true);
        let spec = expansion_spec(vec![Instr::PickFromZone {
            zone_owner: RelSeat::Actor,
            src: PickZone::Deck,
            filter: CardFilter::Any,
            min: 1,
            max: 1,
            dest: PickDest::ActorDeck,
            reveal_public: false,
            distinct_elements: false,
        }]);
        run_main_program(&mut a, &spec);
        let mut b = a.snapshot();
        eq_view(&a, &b, &spec, Seat::P1);
        choose(&mut a, &spec, 5);
        choose(&mut b, &spec, 2);
        eq_view(&a, &b, &spec, Seat::P1);
    }

    // 13. witness10_settled_duplicate_deduction: discarding 1 of 2 publicly known duplicates deduces 1 in hand.
    {
        let spec = expansion_spec(vec![Instr::TopDeckPick {
            look: 3,
            min: 0,
            max: 2,
            filter: CardFilter::Any,
            rest_dest: TopDeckRest::Discard,
            reveal_public: false,
            dest: PickDest::ActorHand,
        }]);
        let mut s = ready_main_state(&spec, 23);
        let removed = [5, 2, 2].map(|id| take_from_deck(&mut s, &spec, Seat::P0, id));
        for (c, pubbit) in removed.into_iter().zip([0, REVEAL_PUBLIC, REVEAL_PUBLIC]) {
            s.push_pile_front(deck_pile(Seat::P0), c, Zone::Deck, pubbit);
        }
        assert_eq!(
            s.player_view(&spec, Seat::P1).opp_deck_known_top,
            [CardDefId(2), CardDefId(2)]
        );
        run_main_program(&mut s, &spec);
        choose(&mut s, &spec, 5);
        choose(&mut s, &spec, 2);
        let v = s.player_view(&spec, Seat::P1);
        assert_eq!(v.opp_discard, [CardDefId(2)]);
        assert_eq!(v.opp_revealed_hand, [CardDefId(2)]);
    }

    // 14. witness10_member_full_take: full-take BottomDeckPick over partial-public bottom group preserves public member.
    {
        let (_, mut s) = bottom_pair(5, 6, false);
        let spec = expansion_spec(vec![pick_ins(true, 2, CardFilter::Any)]);
        assert_eq!(
            s.player_view(&spec, Seat::P1).opp_deck_known_bottom_groups[0].2,
            [CardDefId(5)]
        );
        run_main_program(&mut s, &spec);
        choose(&mut s, &spec, 5);
        choose(&mut s, &spec, 6);
        assert_eq!(s.player_view(&spec, Seat::P1).opp_revealed_hand, [CardDefId(5)]);
    }
}

#[test]
fn wave5_ruling_fixes_and_unit_energy_discard() {
    // 1. DiscardHostEnergyByUnits with element filter & HostEnergyUnitsAtLeast
    //    and with to_deck: true.
    {
        let mut spec = expansion_spec(vec![
            Instr::JumpIf {
                cond: Condition::HostEnergyUnitsAtLeast { element: Some(Element::Metal), min: 3 },
                target_pc: 2,
            },
            Instr::Halt,
            Instr::DiscardHostEnergyByUnits { min_units: 3, element: Some(Element::Metal), to_deck: false },
            Instr::DiscardHostEnergyByUnits { min_units: 3, element: None, to_deck: true },
            Instr::Halt,
        ]);
        // def 4: 2-unit wildcard energy (2 Metal units); def 2: Basic Metal (1 Metal unit);
        // def 5: 1-unit Water energy (ignored by Metal filter).
        spec.card_defs[4].energy_provision = crate::spec::EnergyProvision::AnyElement(2);
        spec.card_defs[2].energy_provides = Element::Metal;
        spec.card_defs[5].supertype = Supertype::Energy;
        spec.card_defs[5].energy_provides = Element::Water;
        spec.card_defs[5].energy_amount = 1;
        spec.card_defs[5].energy_provision = crate::spec::EnergyProvision::Standard;
        let mut st = ready_main_state(&spec, 3);
        attach_from_deck(&mut st, &spec, Seat::P0, 4, 0); // 2 Metal units
        attach_from_deck(&mut st, &spec, Seat::P0, 2, 0); // 1 Metal unit -> 3 Metal units total
        attach_from_deck(&mut st, &spec, Seat::P0, 5, 0); // 1 Water unit
        let deck_before = st.piles[deck_pile(Seat::P0)].len;
        run_main_program(&mut st, &spec);
        // Only def 4 and def 2 (Metal-providing) are legal; def 5 (Water) is excluded!
        assert!(!st.legal_actions(&spec).contains(&Action::ChooseCardDef { def_id: CardDefId(5) }));
        assert!(st.legal_actions(&spec).contains(&Action::ChooseCardDef { def_id: CardDefId(4) }));
        assert!(st.legal_actions(&spec).contains(&Action::ChooseCardDef { def_id: CardDefId(2) }));
        st.apply_action(&spec, Action::ChooseCardDef { def_id: CardDefId(4) }).unwrap(); // 2 units -> 1 remaining
        assert_eq!(st.legal_actions(&spec).as_slice(), &[Action::ChooseCardDef { def_id: CardDefId(2) }]);
        st.apply_action(&spec, Action::ChooseCardDef { def_id: CardDefId(2) }).unwrap(); // 3 units -> 0 remaining, no more Metal
        // Now inside DiscardHostEnergyByUnits { min_units: 3, element: None, to_deck: true } with 1 Water unit left (def 5).
        assert_eq!(st.legal_actions(&spec).as_slice(), &[Action::ChooseCardDef { def_id: CardDefId(5) }]);
        st.apply_action(&spec, Action::ChooseCardDef { def_id: CardDefId(5) }).unwrap();
        assert_eq!(st.phase(), Phase::AwaitChance);
        st.apply_chance(&spec, 0).unwrap();
        assert_eq!(st.phase(), Phase::Main);
        assert_eq!(st.piles[deck_pile(Seat::P0)].len, deck_before + 1);
        assert_eq!(st.attached_energy_units(&spec, 0), 0);
        st.verify_invariants().unwrap();
    }

    // 2. MoveOppEnergyBetweenOppSlots & MoveOppActiveEnergyToBench: attack-effect-protected recipient
    //    is selectable during an attack, and the moved energy detaches to owner's discard pile.
    for instr in [Instr::MoveOppEnergyBetweenOppSlots, Instr::MoveOppActiveEnergyToBench] {
        let mut spec = expansion_spec(vec![instr]);
        spec.card_defs[0].attacks[0].as_mut().unwrap().cost = EnergyCost::colorless(0);
        spec.card_defs[0].attacks[0].as_mut().unwrap().program = Some(ProgramId(0));
        spec.card_defs[4].passive = PassiveEffect::PreventOppAttackEffects;
        let mut st = ready_main_state(&spec, 3);
        let opp_bench = move_def_deck_to_bench(&mut st, &spec, Seat::P1, CardDefId(1));
        attach_from_deck(&mut st, &spec, Seat::P1, 4, opp_bench);
        attach_from_deck(&mut st, &spec, Seat::P1, 2, 9);
        let disc_before = st.piles[discard_pile(Seat::P1)].len;
        st.apply_action(&spec, Action::Attack { attack_idx: 0 }).unwrap();
        if instr == Instr::MoveOppEnergyBetweenOppSlots {
            st.apply_action(&spec, Action::ChooseSlot { slot: 9 }).unwrap();
        }
        st.apply_action(&spec, Action::ChooseCardDef { def_id: CardDefId(2) }).unwrap();
        assert_eq!(st.legal_actions(&spec).as_slice(), &[Action::ChooseSlot { slot: opp_bench as u8 }]);
        st.apply_action(&spec, Action::ChooseSlot { slot: opp_bench as u8 }).unwrap();
        assert_eq!(st.active_seat(), Seat::P1);
        assert_eq!(st.attached_energy_units(&spec, 9), 0);
        assert_eq!(st.attached_energy_units(&spec, opp_bench), 1);
        assert_eq!(st.piles[discard_pile(Seat::P1)].len, disc_before + 1);
        st.verify_invariants().unwrap();
    }

    // 3. Copied attack skips HostLockKind::CantUseAttackSlot on the copier.
    {
        let mut spec = expansion_spec(vec![
            Instr::DealActiveDamage { base: 30 },
            Instr::ApplyHostLock { kind: HostLockKind::CantUseAttackSlot, turns_ahead: 3 },
        ]);
        let copy_pid = ProgramId(spec.programs.len() as u16);
        spec.programs.push(CompiledProgram::from_instrs(
            vec![],
            vec![Instr::CopyOppAttack { filter: BoardFilter::Any }, Instr::Halt],
        ));
        spec.card_defs[0].attacks[0].as_mut().unwrap().cost = EnergyCost::colorless(0);
        spec.card_defs[0].attacks[0].as_mut().unwrap().program = Some(copy_pid);
        spec.card_defs[1].attacks[0].as_mut().unwrap().cost = EnergyCost::colorless(0);
        spec.card_defs[1].attacks[0].as_mut().unwrap().program = Some(ProgramId(0));
        let mut st = ready_main_state(&spec, 3);
        let p1_b = move_def_deck_to_bench(&mut st, &spec, Seat::P1, CardDefId(1));
        st.swap_active_with_bench(Seat::P1, p1_b);
        st.apply_action(&spec, Action::Attack { attack_idx: 0 }).unwrap();
        if st.phase() == Phase::AwaitPrompt {
            st.apply_action(&spec, Action::ChooseCount { count: 0 }).unwrap();
        }
        assert_eq!(st.board[9].damage, 30, "copied attack executed its damage");
        assert_eq!(st.active_seat(), Seat::P1);
        // Direct use by P1 locks P1's own attack 0 on P1's next turn, while P0's copied use did NOT lock P0!
        st.apply_action(&spec, Action::Attack { attack_idx: 0 }).unwrap();
        assert_eq!(st.active_seat(), Seat::P0);
        assert!(st.legal_actions(&spec).contains(&Action::Attack { attack_idx: 0 }));
        st.apply_action(&spec, Action::EndTurn).unwrap();
        assert_eq!(st.active_seat(), Seat::P1);
        assert!(!st.legal_actions(&spec).contains(&Action::Attack { attack_idx: 0 }), "direct use locks slot");
        st.verify_invariants().unwrap();
    }

    // 4. SelfAttackDamage applies OutgoingDamagePenalty on host.
    {
        let mut spec = expansion_spec(vec![
            Instr::ApplyHostLock { kind: HostLockKind::OppOutgoingDamagePenalty(30), turns_ahead: 2 },
            Instr::Halt,
        ]);
        let self_dmg_pid = ProgramId(spec.programs.len() as u16);
        spec.programs.push(CompiledProgram::from_instrs(
            vec![],
            vec![Instr::SelfAttackDamage { damage: 20 }, Instr::Halt],
        ));
        spec.card_defs[0].attacks[0].as_mut().unwrap().cost = EnergyCost::colorless(0);
        spec.card_defs[0].attacks[0].as_mut().unwrap().program = Some(ProgramId(0));
        spec.card_defs[1].attacks[0].as_mut().unwrap().cost = EnergyCost::colorless(0);
        spec.card_defs[1].attacks[0].as_mut().unwrap().program = Some(self_dmg_pid);
        let mut st = ready_main_state(&spec, 3);
        let p1_b = move_def_deck_to_bench(&mut st, &spec, Seat::P1, CardDefId(1));
        st.swap_active_with_bench(Seat::P1, p1_b);
        st.apply_action(&spec, Action::Attack { attack_idx: 0 }).unwrap();
        assert_eq!(st.active_seat(), Seat::P1);
        let dmg_before = st.board[9].damage;
        st.apply_action(&spec, Action::Attack { attack_idx: 0 }).unwrap();
        assert_eq!(st.board[9].damage, dmg_before);
        st.verify_invariants().unwrap();
    }

    // 5. SwitchActiveFiltered with opponent chooser (forced switch-out during an attack) allows effect-protected bench replacement.
    {
        let mut spec = expansion_spec(vec![Instr::SwitchActiveFiltered {
            seat: RelSeat::Opponent,
            chooser: RelSeat::Opponent,
            filter: BoardFilter::Any,
        }]);
        spec.card_defs[0].attacks[0].as_mut().unwrap().cost = EnergyCost::colorless(0);
        spec.card_defs[0].attacks[0].as_mut().unwrap().program = Some(ProgramId(0));
        spec.card_defs[4].passive = PassiveEffect::PreventOppAttackEffects;
        let mut st = ready_main_state(&spec, 3);
        let opp_bench = move_def_deck_to_bench(&mut st, &spec, Seat::P1, CardDefId(1));
        attach_from_deck(&mut st, &spec, Seat::P1, 4, opp_bench);
        st.apply_action(&spec, Action::Attack { attack_idx: 0 }).unwrap();
        assert_eq!(st.chooser(), Seat::P1);
        assert_eq!(st.legal_actions(&spec).as_slice(), &[Action::ChooseSlot { slot: opp_bench as u8 }]);
        st.apply_action(&spec, Action::ChooseSlot { slot: opp_bench as u8 }).unwrap();
        assert_eq!(st.active_seat(), Seat::P1);
        st.verify_invariants().unwrap();
    }

    // 6. LockChosenOppAttackSlot & second-attack stadium passive ignore inherited pre-evolution attacks (attack_idx >= 2).
    {
        let mut spec = expansion_spec(vec![Instr::LockChosenOppAttackSlot]);
        // def 6 (Stage 1 evolving from def 0) has second-attack passive + 1 printed attack; def 1 is a bench CanUsePreEvolutionAttacks creature.
        spec.card_defs[6].stage = Some(Stage::Stage1);
        spec.card_defs[6].evolves_from_species = Some(spec.card_defs[0].species_id);
        spec.card_defs[6].passive = PassiveEffect::AllowSecondAttackWhileConditionShieldStadium;
        spec.card_defs[6].attacks[0].as_mut().unwrap().cost = EnergyCost::colorless(0);
        spec.card_defs[6].attacks[0].as_mut().unwrap().base_damage = 10;
        spec.card_defs[6].attacks[1] = None;
        spec.card_defs[0].attacks[0].as_mut().unwrap().cost = EnergyCost::colorless(0);
        spec.card_defs[0].attacks[0].as_mut().unwrap().base_damage = 10;
        spec.card_defs[1].passive = PassiveEffect::CanUsePreEvolutionAttacks;
        spec.card_defs[3].passive = PassiveEffect::ClearAndPreventConditionsWithEnergyStadium;

        let mut st = ready_main_state(&spec, 3);
        let stad = take_from_deck(&mut st, &spec, Seat::P0, 3);
        st.play_stadium(&spec, Seat::P0, stad);
        // Evolve P0 Active (def 0 -> def 6) and bench def 1.
        let evo0 = take_from_deck(&mut st, &spec, Seat::P0, 6);
        st.evolve_slot(&spec, 0, evo0);
        move_def_deck_to_bench(&mut st, &spec, Seat::P0, CardDefId(1));
        // Also evolve P1 Active (def 0 -> def 6) and bench def 1 so LockChosenOppAttackSlot sees pre-evo attack.
        let evo1 = take_from_deck(&mut st, &spec, Seat::P1, 6);
        st.evolve_slot(&spec, 9, evo1);
        move_def_deck_to_bench(&mut st, &spec, Seat::P1, CardDefId(1));

        // LockChosenOppAttackSlot must offer ONLY printed attack 0 (NOT inherited pre-evo attack 2).
        let mut lock_st = st.snapshot();
        run_main_program(&mut lock_st, &spec);
        assert_eq!(lock_st.legal_actions(&spec).as_slice(), &[Action::ChooseCount { count: 0 }]);

        // Using printed attack 0 triggers 2nd-attack window offering ONLY printed attack 0 (not 2).
        let mut printed_st = st.snapshot();
        assert!(printed_st.legal_actions(&spec).contains(&Action::Attack { attack_idx: 2 }));
        printed_st.apply_action(&spec, Action::Attack { attack_idx: 0 }).unwrap();
        assert_eq!(printed_st.active_seat(), Seat::P0);
        assert_eq!(
            printed_st.legal_actions(&spec).as_slice(),
            &[Action::Attack { attack_idx: 0 }, Action::EndTurn],
            "2nd attack window must exclude pre-evo attacks"
        );

        // Using inherited pre-evo attack 2 must NOT trigger 2nd-attack window!
        let mut pre_evo_st = st.snapshot();
        pre_evo_st.apply_action(&spec, Action::Attack { attack_idx: 2 }).unwrap();
        assert_eq!(pre_evo_st.active_seat(), Seat::P1, "pre-evo attack must not trigger 2nd attack");
        pre_evo_st.verify_invariants().unwrap();
    }
}
