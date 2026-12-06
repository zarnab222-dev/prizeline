//! Audit remediation and re-audit residual regressions (one per finding).

use super::*;

// --- Audit remediation regressions (one per finding) ---

fn sorted_pile_defs(st: &MatchState, spec: &MatchSpec, pile: usize) -> Vec<CardDefId> {
    let mut out = pile_defs(st, spec, pile);
    out.sort_unstable();
    out
}

#[test]
fn audit_f1_filtered_deck_search_phase_is_independent_of_hidden_matches() {
    let spec = expansion_spec(vec![Instr::PickFromZone {
        zone_owner: RelSeat::Actor,
        src: PickZone::Deck,
        filter: CardFilter::BasicEnergy,
        min: 1,
        max: 1,
        distinct_elements: false,
        dest: PickDest::ActorHand,
        reveal_public: true,
    }]);
    let actor = Seat::P0;
    let with_match = ready_main_state(&spec, 3);
    // Same public state, but both Basic Energy hidden in Prizes instead of the deck.
    let mut no_match = with_match.snapshot();
    let mut swapped = Vec::new();
    while let Some(p) = no_match.pop_pile_front(prize_pile(actor)) {
        swapped.push(p);
    }
    for _ in 0..2 {
        let energy = take_from_deck(&mut no_match, &spec, actor, 2);
        no_match.push_pile_back(prize_pile(actor), energy, Zone::Prizes, 0);
    }
    for p in swapped {
        no_match.push_pile_back(deck_pile(actor), p, Zone::Deck, 0);
    }
    no_match.verify_invariants().unwrap();

    let mut runs = [with_match, no_match];
    for st in &mut runs {
        run_main_program(st, &spec);
        assert_eq!(st.phase(), Phase::AwaitPrompt);
        assert_eq!(st.prompt_kind(), PromptKind::VmChooseCardDef);
        assert_opp_noninterference(st, &spec, actor.opponent());
    }
    let [mut with_match, mut no_match] = runs;
    assert_eq!(
        with_match.player_view(&spec, actor.opponent()),
        no_match.player_view(&spec, actor.opponent())
    );
    assert_eq!(
        with_match.player_view(&spec, actor.opponent()).infoset_hash(),
        no_match.player_view(&spec, actor.opponent()).infoset_hash()
    );
    // The chooser must take an available match, and may stop only when none remain.
    assert_eq!(
        with_match.legal_actions(&spec).as_slice(),
        &[Action::ChooseCardDef { def_id: CardDefId(2) }]
    );
    assert_eq!(no_match.legal_actions(&spec).as_slice(), &[Action::Done]);
    with_match
        .apply_action(&spec, Action::ChooseCardDef { def_id: CardDefId(2) })
        .unwrap();
    no_match.apply_action(&spec, Action::Done).unwrap();
    assert_eq!(with_match.phase(), Phase::Main);
    assert_eq!(no_match.phase(), Phase::Main);
    assert_eq!(no_match.top_frame(), None);
}

fn ordered_pick_spec(filter: CardFilter, reveal_public: bool) -> MatchSpec {
    expansion_spec(vec![Instr::PickFromZone {
        zone_owner: RelSeat::Actor,
        src: PickZone::Deck,
        filter,
        min: 0,
        max: 2,
        distinct_elements: false,
        dest: PickDest::ActorTopDeckOrdered,
        reveal_public,
    }])
}

#[test]
fn audit_f2_actor_resample_keeps_searched_deck_apart_from_prizes_through_shuffle() {
    let spec = ordered_pick_spec(CardFilter::Any, false);
    let actor = Seat::P0;
    let mut st = ready_main_state(&spec, 3);
    run_main_program(&mut st, &spec);
    st.apply_action(&spec, Action::ChooseCardDef { def_id: CardDefId(4) }).unwrap();
    st.apply_action(&spec, Action::Done).unwrap();
    assert_eq!(st.phase(), Phase::AwaitChance);
    let deck = sorted_pile_defs(&st, &spec, deck_pile(actor));
    let prizes = sorted_pile_defs(&st, &spec, prize_pile(actor));
    assert_ne!(deck, prizes);
    for seed in 0..64 {
        let copy = st.clone_with_permuted_hidden(&spec, actor, seed);
        copy.verify_invariants().unwrap();
        assert_eq!(sorted_pile_defs(&copy, &spec, deck_pile(actor)), deck, "seed {seed}");
        assert_eq!(sorted_pile_defs(&copy, &spec, prize_pile(actor)), prizes, "seed {seed}");
        assert_eq!(pile_defs(&copy, &spec, reveal_pile(actor)), [CardDefId(4)]);
        assert_eq!(st.player_view(&spec, actor), copy.player_view(&spec, actor));
    }
    assert_opp_noninterference(&st, &spec, actor.opponent());
}

#[test]
fn audit_f2_opponent_resample_never_breaks_a_selection_filter() {
    // Private filtered ordered picks cannot be resampled consistently: rejected.
    for (filter, distinct) in [(CardFilter::AnyEnergy, false), (CardFilter::Any, true)] {
        let instr = Instr::PickFromZone {
            zone_owner: RelSeat::Actor,
            src: PickZone::Deck,
            filter,
            min: 0,
            max: 2,
            distinct_elements: distinct,
            dest: PickDest::ActorTopDeckOrdered,
            reveal_public: false,
        };
        assert_eq!(
            try_expansion_spec(vec![instr]).unwrap_err(),
            "private top-of-deck pick must be unconstrained"
        );
    }
    // A filtered ordered pick that reveals keeps every held and placed card fixed for
    // the opponent; a private unconstrained one is exchangeable with their hidden pool.
    for (filter, reveal) in [(CardFilter::AnyEnergy, true), (CardFilter::Any, false)] {
        let spec = ordered_pick_spec(filter, reveal);
        let (actor, opp) = (Seat::P0, Seat::P1);
        let mut st = ready_main_state(&spec, 3);
        run_main_program(&mut st, &spec);
        st.apply_action(&spec, Action::ChooseCardDef { def_id: CardDefId(4) }).unwrap();
        let held = |st: &MatchState| pile_defs(st, &spec, reveal_pile(actor));
        for seed in 0..32 {
            let copy = st.clone_with_permuted_hidden(&spec, opp, seed);
            if reveal {
                assert_eq!(held(&copy), [CardDefId(4)], "held card stays filter-matching");
            }
            assert_eq!(st.player_view(&spec, opp), copy.player_view(&spec, opp));
        }
        st.apply_action(&spec, Action::ChooseCardDef { def_id: CardDefId(2) }).unwrap();
        st.apply_chance(&spec, 0).unwrap();
        assert_eq!(st.phase(), Phase::Main);
        for seed in 0..32 {
            let copy = st.clone_with_permuted_hidden(&spec, opp, seed);
            copy.verify_invariants().unwrap();
            if reveal {
                let top = &pile_defs(&copy, &spec, deck_pile(actor))[..2];
                assert_eq!(top, [CardDefId(4), CardDefId(2)]);
                assert!(top.iter().all(|&d| spec.def(d).matches_filter(filter)));
            }
            assert_eq!(st.player_view(&spec, opp), copy.player_view(&spec, opp));
        }
    }
}

#[test]
fn audit_f3_actor_infoset_distinguishes_chosen_top_order_and_opponent_does_not() {
    let spec = ordered_pick_spec(CardFilter::Any, false);
    let (actor, opp) = (Seat::P0, Seat::P1);
    let start = ready_main_state(&spec, 3);
    let run = |order: [u16; 2]| {
        let mut st = start.snapshot();
        run_main_program(&mut st, &spec);
        for d in order {
            st.apply_action(&spec, Action::ChooseCardDef { def_id: CardDefId(d) }).unwrap();
        }
        st.apply_chance(&spec, 0).unwrap();
        assert_eq!(st.phase(), Phase::Main);
        st
    };
    let ab = run([4, 2]);
    let ba = run([2, 4]);
    let (va, vb) = (ab.player_view(&spec, actor), ba.player_view(&spec, actor));
    assert_eq!(va.own_deck_known_top, [CardDefId(4), CardDefId(2)]);
    assert_eq!(vb.own_deck_known_top, [CardDefId(2), CardDefId(4)]);
    assert_ne!(va.infoset_hash(), vb.infoset_hash());
    let (oa, ob) = (ab.player_view(&spec, opp), ba.player_view(&spec, opp));
    assert!(oa.opp_deck_known_top.is_empty());
    assert_eq!(oa, ob);
    assert_eq!(oa.infoset_hash(), ob.infoset_hash());
    for st in [&ab, &ba] {
        assert_opp_noninterference(st, &spec, opp);
        for seed in [5, 19] {
            let copy = st.clone_with_permuted_hidden(&spec, actor, seed);
            assert_eq!(st.player_view(&spec, actor), copy.player_view(&spec, actor));
        }
    }
}

#[test]
fn audit_f4_bottom_deck_pick_returns_unpicked_cards_in_original_order() {
    let spec = expansion_spec(vec![Instr::BottomDeckPick {
        look: 3,
        min: 0,
        max: 1,
        filter: CardFilter::Any,
        rest_dest: TopDeckRest::Bottom,
        reveal_public: false,
    }]);
    let actor = Seat::P0;
    let mut st = ready_main_state(&spec, 3);
    for id in [2, 3, 5] {
        let card = take_from_deck(&mut st, &spec, actor, id);
        st.push_pile_back(deck_pile(actor), card, Zone::Deck, 0);
    }
    let before = pile_defs(&st, &spec, deck_pile(actor));
    assert_eq!(before[before.len() - 3..], [CardDefId(2), CardDefId(3), CardDefId(5)]);
    run_main_program(&mut st, &spec);
    assert_eq!(st.prompt_kind(), PromptKind::VmChooseCardDef);
    st.apply_action(&spec, Action::Done).unwrap();
    assert_eq!(st.phase(), Phase::Main);
    assert_eq!(pile_defs(&st, &spec, deck_pile(actor)), before);
    st.verify_invariants().unwrap();
}

#[test]
fn audit_f5_suppressed_active_lock_does_not_lock_benches_for_either_seat() {
    let mut spec = expansion_spec(vec![]);
    let opp_only = PassiveEffect::LockAbilitiesWhileActive { filter: BoardFilter::Any, opp_active_only: true };
    let board_wide = PassiveEffect::LockAbilitiesWhileActive {
        filter: BoardFilter::HasSpecies(12),
        opp_active_only: false,
    };
    spec.card_defs[0].passive = opp_only;
    spec.card_defs[1].passive = board_wide;
    for locker in [Seat::P0, Seat::P1] {
        let other = locker.opponent();
        let mut st = ready_main_state(&spec, 3);
        // The locker's Active is def 0; the other seat's Active becomes def 1.
        let promoted = move_def_deck_to_bench(&mut st, &spec, other, CardDefId(1));
        st.swap_active_with_bench(other, promoted);
        let other_bench = move_def_deck_to_bench(&mut st, &spec, other, CardDefId(1));
        let locker_bench = move_def_deck_to_bench(&mut st, &spec, locker, CardDefId(1));
        let mut resolved = [None, None];
        resolved[locker as usize] = Some(opp_only);
        assert_eq!(st.resolved_active_ability_locks(&spec), resolved, "{locker:?}");
        assert!(st.abilities_locked(&spec, active_slot(other)), "{locker:?}");
        assert!(!st.abilities_locked(&spec, other_bench), "{locker:?}");
        assert!(!st.abilities_locked(&spec, locker_bench), "{locker:?}");
        assert!(!st.abilities_locked(&spec, active_slot(locker)), "{locker:?}");
        assert_eq!(st.root_passive(&spec, active_slot(other)), PassiveEffect::None);
        // Once the suppressing Active leaves, the board-wide lock is back in force; the
        // promoted identical board-wide lock source is exempt from it.
        st.swap_active_with_bench(locker, locker_bench);
        assert!(st.abilities_locked(&spec, other_bench), "{locker:?}");
        assert!(!st.abilities_locked(&spec, active_slot(locker)), "{locker:?}");
    }
}

#[test]
fn audit_f6_end_of_turn_energy_leaves_with_its_owner_turn_only() {
    let mut spec = expansion_spec(vec![]);
    spec.card_defs[4].energy_provision = crate::spec::EnergyProvision::EvolutionTripleColorlessEndOfTurnDiscard;
    let mut st = ready_main_state(&spec, 3);
    attach_from_deck(&mut st, &spec, Seat::P0, 4, 0);
    attach_from_deck(&mut st, &spec, Seat::P1, 4, 9);
    let discards = [st.piles[discard_pile(Seat::P0)].len, st.piles[discard_pile(Seat::P1)].len];
    st.apply_action(&spec, Action::EndTurn).unwrap();
    st.advance(&spec);
    assert_eq!(st.active_seat(), Seat::P1);
    assert!(!st.slot_has_attached_energy(&spec, 0, false), "P0's copy left at P0's turn end");
    assert!(st.slot_has_attached_energy(&spec, 9, false), "P1's copy stays");
    assert_eq!(st.piles[discard_pile(Seat::P0)].len, discards[0] + 1);
    assert_eq!(st.piles[discard_pile(Seat::P1)].len, discards[1]);
    st.verify_invariants().unwrap();
    st.apply_action(&spec, Action::EndTurn).unwrap();
    st.advance(&spec);
    assert_eq!(st.active_seat(), Seat::P0);
    assert!(!st.slot_has_attached_energy(&spec, 9, false), "P1's copy left at P1's turn end");
    assert_eq!(st.piles[discard_pile(Seat::P1)].len, discards[1] + 1);
    st.verify_invariants().unwrap();
}

#[test]
fn audit_f7_protected_bench_is_a_legal_destination_that_receives_nothing() {
    let mut spec = expansion_spec(vec![Instr::MoveOppDamageCounters { max_counters: 1 }]);
    spec.card_defs[3].passive = PassiveEffect::PreventBenchCountersStadium;
    let mut st = ready_main_state(&spec, 3);
    let bench = move_def_deck_to_bench(&mut st, &spec, Seat::P1, CardDefId(1));
    st.board[9].damage = 30;
    let stadium = take_from_deck(&mut st, &spec, Seat::P0, 3);
    st.play_stadium(&spec, Seat::P0, stadium);
    run_main_program(&mut st, &spec);
    assert_eq!(st.legal_actions(&spec).as_slice(), &[Action::Done, Action::ChooseSlot { slot: 9 }]);
    st.apply_action(&spec, Action::ChooseSlot { slot: 9 }).unwrap();
    assert_eq!(st.legal_actions(&spec).as_slice(), &[Action::ChooseSlot { slot: bench as u8 }]);
    st.apply_action(&spec, Action::ChooseSlot { slot: bench as u8 }).unwrap();
    assert_eq!(st.phase(), Phase::Main);
    assert_eq!(st.board[9].damage, 20, "source loses the counter");
    assert_eq!(st.board[bench].damage, 0, "protected Bench gains nothing");
    st.verify_invariants().unwrap();
}

#[test]
fn audit_f8_prize_reduction_uses_the_cause_of_the_last_lethal_crossing() {
    let mut spec = expansion_spec(vec![
        Instr::DealActiveDamage { base: 20 },
        Instr::MoveOppDamageCounters { max_counters: 2 },
    ]);
    spec.card_defs[0].prize_value = 2;
    spec.card_defs[0].attacks[0].as_mut().unwrap().program = Some(ProgramId(0));
    spec.card_defs[5].passive = PassiveEffect::ReducePrizeTakenByOneForTrait { trait_mask: 1 << 27 };
    let mut st = ready_main_state(&spec, 3);
    let bench = move_def_deck_to_bench(&mut st, &spec, Seat::P1, CardDefId(1));
    attach_from_deck(&mut st, &spec, Seat::P1, 5, 9);
    st.board[9].damage = 180;
    st.apply_action(&spec, Action::Attack { attack_idx: 0 }).unwrap();
    assert_eq!(st.board[9].damage, 200, "attack damage crosses lethal");
    assert_ne!(st.board[9].flags & crate::state::SLOT_KO_BY_ATTACK_DAMAGE, 0);
    st.apply_action(&spec, Action::ChooseSlot { slot: 9 }).unwrap();
    st.apply_action(&spec, Action::ChooseSlot { slot: bench as u8 }).unwrap();
    assert_eq!(st.board[9].damage, 190);
    assert_eq!(st.board[9].flags & crate::state::SLOT_KO_BY_ATTACK_DAMAGE, 0, "marker cleared below lethal");
    st.apply_action(&spec, Action::ChooseSlot { slot: bench as u8 }).unwrap();
    st.apply_action(&spec, Action::ChooseSlot { slot: 9 }).unwrap();
    // Lethal again from a moved counter, not attack damage: no reduction, 2 Prizes.
    assert_eq!(st.piles[prize_pile(Seat::P0)].len, 0);
    assert_eq!(st.outcome(), Some(MatchOutcome::Winner(Seat::P0)));
    st.verify_invariants().unwrap();
}

#[test]
fn audit_f9_hand_bench_condition_admission_requires_evolution_stage_and_public_predicate() {
    let base = expansion_spec(vec![]);
    let deck = [0, 1, 1, 2, 1, 2, 3, 4, 5, 6, 0, 1, 1, 1].map(CardDefId);
    let public = Condition::HasBoardMatching { seat: RelSeat::Actor, filter: BoardFilter::Any };
    let admit = |idx: usize, stage: Option<Stage>, cond: Condition| {
        let mut defs = base.card_defs.clone();
        defs[idx].stage = stage;
        defs[idx].hand_bench_condition = Some(cond);
        MatchSpec::new(test_format(), defs, &deck, &deck).map(|_| ())
    };
    let stage_err = Err("hand_bench_condition requires a Stage 1 or Stage 2 creature");
    assert_eq!(admit(6, None, public), stage_err);
    assert_eq!(admit(0, Some(Stage::Basic), public), stage_err);
    assert_eq!(admit(3, None, public), stage_err, "non-creature");
    assert_eq!(admit(6, Some(Stage::Stage2), public), Ok(()));
    assert_eq!(admit(6, Some(Stage::Stage1), public), Ok(()));
    let hidden_err = Err("hand_bench_condition must be a public predicate");
    for zone in [PickZone::Hand, PickZone::Deck] {
        let own = Condition::HasZoneMatching { seat: RelSeat::Actor, zone, filter: CardFilter::Any, min: 1 };
        assert_eq!(admit(6, Some(Stage::Stage2), own), hidden_err, "{zone:?}");
        // Opponent hidden zones are already rejected by the generic condition check.
        let opp = Condition::HasZoneMatching { seat: RelSeat::Opponent, zone, filter: CardFilter::Any, min: 1 };
        assert!(admit(6, Some(Stage::Stage2), opp).is_err(), "{zone:?}");
    }
    assert_eq!(admit(6, Some(Stage::Stage2), Condition::CanEvolutionSkip), hidden_err);
}

#[test]
fn audit_f10_discard_tools_asks_which_tool_on_a_multi_tool_host() {
    let mut spec = expansion_spec(vec![Instr::DiscardTools {
        seat: RelSeat::Opponent,
        both_players: false,
        min: 0,
        max: 1,
    }]);
    spec.card_defs[3].trainer_kind = Some(TrainerKind::Tool);
    let mut st = ready_main_state(&spec, 3);
    attach_from_deck(&mut st, &spec, Seat::P1, 3, 9);
    attach_from_deck(&mut st, &spec, Seat::P1, 5, 9);
    run_main_program(&mut st, &spec);
    st.apply_action(&spec, Action::ChooseSlot { slot: 9 }).unwrap();
    assert_eq!(st.prompt_kind(), PromptKind::VmChooseCardDef);
    assert_eq!(st.prompt_context(&spec), Some([2, 9, NONE_U8]));
    assert_eq!(
        st.legal_actions(&spec).as_slice(),
        &[Action::ChooseCardDef { def_id: CardDefId(3) }, Action::ChooseCardDef { def_id: CardDefId(5) }]
    );
    st.apply_action(&spec, Action::ChooseCardDef { def_id: CardDefId(5) }).unwrap();
    assert_eq!(st.phase(), Phase::Main);
    let tools: Vec<_> = st.attachments(9).map(|c| spec.def_id_of(c)).collect();
    assert_eq!(tools, [CardDefId(3)], "the unchosen Tool stays attached");
    let tail = st.piles[discard_pile(Seat::P1)].tail;
    assert_eq!(spec.def_id_of(CardId(tail)), CardDefId(5));
    st.verify_invariants().unwrap();

    // A single distinct Tool definition is discarded without a prompt.
    let mut st = ready_main_state(&spec, 3);
    attach_from_deck(&mut st, &spec, Seat::P1, 5, 9);
    run_main_program(&mut st, &spec);
    st.apply_action(&spec, Action::ChooseSlot { slot: 9 }).unwrap();
    assert_eq!(st.phase(), Phase::Main);
    assert_eq!(st.attachments(9).count(), 0);
}

// --- Re-audit residual regressions ---

#[test]
fn reaudit_r1_private_search_hides_which_publicly_stacked_card_was_picked() {
    let spec = expansion_spec(vec![
        Instr::PickFromZone {
            zone_owner: RelSeat::Actor,
            src: PickZone::Deck,
            filter: CardFilter::Any,
            min: 0,
            max: 2,
            distinct_elements: false,
            dest: PickDest::ActorTopDeckOrdered,
            reveal_public: true,
        },
        Instr::PickFromZone {
            zone_owner: RelSeat::Actor,
            src: PickZone::Deck,
            filter: CardFilter::Any,
            min: 0,
            max: 2,
            distinct_elements: false,
            dest: PickDest::ActorHand,
            reveal_public: false,
        },
    ]);
    let (actor, opp) = (Seat::P0, Seat::P1);
    let mut stacked = ready_main_state(&spec, 3);
    run_main_program(&mut stacked, &spec);
    for d in [4, 5] {
        stacked.apply_action(&spec, Action::ChooseCardDef { def_id: CardDefId(d) }).unwrap();
    }
    // Peek the public stack right after placement, before the private search opens.
    let mut peek = stacked.snapshot();
    peek.apply_chance(&spec, 0).unwrap();
    assert_eq!(peek.phase(), Phase::AwaitPrompt);
    stacked.apply_chance(&spec, 0).unwrap();
    // The private search has opened: public positions are void for the opponent.
    assert!(stacked.player_view(&spec, opp).opp_deck_known_top.is_empty());
    let pick = |d: u16| {
        let mut st = stacked.snapshot();
        st.apply_action(&spec, Action::ChooseCardDef { def_id: CardDefId(d) }).unwrap();
        assert_eq!(st.phase(), Phase::AwaitPrompt, "still in the multi-pick prompt");
        st
    };
    let (took_stacked, took_other) = (pick(4), pick(2));
    let (va, vb) = (took_stacked.player_view(&spec, opp), took_other.player_view(&spec, opp));
    assert_eq!(va, vb);
    assert_eq!(va.infoset_hash(), vb.infoset_hash());
    for st in [&took_stacked, &took_other] {
        assert_opp_noninterference(st, &spec, opp);
        assert!(st.player_view(&spec, actor).own_deck_known_multiset.len() > 1);
    }
}

#[test]
fn reaudit_r2_actor_prize_multiset_survives_ordered_placement() {
    let spec = ordered_pick_spec(CardFilter::Any, false);
    let actor = Seat::P0;
    let mut st = ready_main_state(&spec, 3);
    run_main_program(&mut st, &spec);
    st.apply_action(&spec, Action::ChooseCardDef { def_id: CardDefId(4) }).unwrap();
    st.apply_action(&spec, Action::Done).unwrap();
    st.apply_chance(&spec, 0).unwrap();
    assert_eq!(st.phase(), Phase::Main);
    assert_eq!(st.top_frame(), None, "placement completed");
    let deck = sorted_pile_defs(&st, &spec, deck_pile(actor));
    let prizes = sorted_pile_defs(&st, &spec, prize_pile(actor));
    assert_eq!(st.player_view(&spec, actor).own_deck_known_multiset, deck);
    for seed in 0..64 {
        let copy = st.clone_with_permuted_hidden(&spec, actor, seed);
        copy.verify_invariants().unwrap();
        assert_eq!(sorted_pile_defs(&copy, &spec, prize_pile(actor)), prizes, "seed {seed}");
        assert_eq!(sorted_pile_defs(&copy, &spec, deck_pile(actor)), deck, "seed {seed}");
        assert_eq!(st.player_view(&spec, actor), copy.player_view(&spec, actor));
    }
    // Knowledge persists after later draws.
    st.draw_cards(actor, 1);
    let prizes = sorted_pile_defs(&st, &spec, prize_pile(actor));
    for seed in 0..16 {
        let copy = st.clone_with_permuted_hidden(&spec, actor, seed);
        assert_eq!(sorted_pile_defs(&copy, &spec, prize_pile(actor)), prizes);
    }
    assert_opp_noninterference(&st, &spec, actor.opponent());
}

#[test]
fn reaudit_r3_mutual_locks_follow_first_player_and_identical_locks_exempt_each_other() {
    let opp_only = PassiveEffect::LockAbilitiesWhileActive { filter: BoardFilter::Any, opp_active_only: true };
    let board_wide = PassiveEffect::LockAbilitiesWhileActive { filter: BoardFilter::Any, opp_active_only: false };
    let mut mutual = expansion_spec(vec![]);
    mutual.card_defs[0].passive = opp_only;
    mutual.card_defs[1].passive = board_wide;
    for first in [Seat::P0, Seat::P1] {
        let mut st = ready_main_state(&mutual, 3);
        st.header.first_seat = first as u8;
        let promoted = move_def_deck_to_bench(&mut st, &mutual, Seat::P1, CardDefId(1));
        st.swap_active_with_bench(Seat::P1, promoted);
        let p0_bench = move_def_deck_to_bench(&mut st, &mutual, Seat::P0, CardDefId(1));
        // P0's Active holds the opp-Active lock, P1's the board-wide one; each covers the other.
        let resolved = st.resolved_active_ability_locks(&mutual);
        let mut expect = [None, None];
        expect[first as usize] = Some(if first == Seat::P0 { opp_only } else { board_wide });
        assert_eq!(resolved, expect, "first {first:?}");
        assert!(st.abilities_locked(&mutual, active_slot(first.opponent())));
        assert!(!st.abilities_locked(&mutual, active_slot(first)));
        assert_eq!(st.abilities_locked(&mutual, p0_bench), first == Seat::P1);
    }

    // Identical opp-Active locks: neither disables the other, so an ability-based shield
    // still sees the attacker as having an ability.
    let mut same = expansion_spec(vec![]);
    same.card_defs[0].passive = opp_only;
    same.card_defs[5].passive = PassiveEffect::PreventDamageFromOppWithAbility;
    let mut st = ready_main_state(&same, 3);
    attach_from_deck(&mut st, &same, Seat::P1, 5, 9);
    assert_eq!(st.resolved_active_ability_locks(&same), [Some(opp_only), Some(opp_only)]);
    assert!(!st.abilities_locked(&same, 0) && !st.abilities_locked(&same, 9));
    assert_eq!(st.root_passive(&same, 0), opp_only);
    st.apply_action(&same, Action::Attack { attack_idx: 0 }).unwrap();
    assert_eq!(st.board[9].damage, 0, "ability-based shield applies");
    st.verify_invariants().unwrap();
}

#[test]
fn reaudit_r4_end_of_turn_energy_follows_the_host_board_not_the_card_owner() {
    let mut spec = expansion_spec(vec![]);
    spec.card_defs[4].energy_provision = crate::spec::EnergyProvision::EvolutionTripleColorlessEndOfTurnDiscard;
    let mut st = ready_main_state(&spec, 3);
    // P0's copy attached to P1's Active.
    attach_from_deck(&mut st, &spec, Seat::P0, 4, 9);
    let p0_discard = st.piles[discard_pile(Seat::P0)].len;
    st.apply_action(&spec, Action::EndTurn).unwrap();
    st.advance(&spec);
    assert_eq!(st.active_seat(), Seat::P1);
    assert!(st.slot_has_attached_energy(&spec, 9, false), "survives P0's turn end");
    assert_eq!(st.piles[discard_pile(Seat::P0)].len, p0_discard);
    st.apply_action(&spec, Action::EndTurn).unwrap();
    st.advance(&spec);
    assert!(!st.slot_has_attached_energy(&spec, 9, false), "discarded at P1's turn end");
    assert_eq!(st.piles[discard_pile(Seat::P0)].len, p0_discard + 1, "to its owner's discard");
    let tail = st.piles[discard_pile(Seat::P0)].tail;
    assert_eq!(spec.def_id_of(CardId(tail)), CardDefId(4));
    st.verify_invariants().unwrap();
}

#[test]
fn reaudit_r5_restored_hp_clears_the_attack_ko_marker() {
    let mut spec = expansion_spec(vec![
        Instr::DealActiveDamage { base: 20 },
        Instr::DiscardStadium,
        Instr::PlaceCountersOnSeatActive { seat: RelSeat::Opponent, counters: 3 },
    ]);
    spec.card_defs[0].attacks[0].as_mut().unwrap().program = Some(ProgramId(0));
    spec.card_defs[3].passive = PassiveEffect::Stage2HpModifierStadium { delta: -30 };
    spec.card_defs[5].passive = PassiveEffect::ReducePrizeTakenByOneForTrait { trait_mask: 1 << 27 };
    spec.card_defs[6].trait_mask = 1 << 27;
    spec.card_defs[6].prize_value = 2;
    let mut st = ready_main_state(&spec, 3);
    let stage2 = take_from_deck(&mut st, &spec, Seat::P1, 6);
    let bench = st.first_empty_bench_slot(Seat::P1).unwrap();
    st.place_basic_on_slot(bench, stage2, false);
    st.swap_active_with_bench(Seat::P1, bench);
    attach_from_deck(&mut st, &spec, Seat::P1, 5, 9);
    let stadium = take_from_deck(&mut st, &spec, Seat::P0, 3);
    st.play_stadium(&spec, Seat::P0, stadium);
    assert_eq!(st.effective_hp(&spec, 9), 200);
    st.board[9].damage = 180;
    // Attack: 200/200 (lethal by attack) -> Stadium leaves, 200/230 -> 3 counters KO.
    st.apply_action(&spec, Action::Attack { attack_idx: 0 }).unwrap();
    assert_eq!(st.piles[prize_pile(Seat::P0)].len, 0, "full 2 Prizes");
    assert_eq!(st.outcome(), Some(MatchOutcome::Winner(Seat::P0)));
    st.verify_invariants().unwrap();
}

#[test]
fn reaudit_r6_actor_sees_pending_ordered_picks_in_order_opponent_does_not() {
    let mut spec = ordered_pick_spec(CardFilter::Any, false);
    if let Instr::PickFromZone { max, .. } = &mut spec.programs[0].instrs[0] {
        *max = 3;
    }
    let (actor, opp) = (Seat::P0, Seat::P1);
    let start = ready_main_state(&spec, 3);
    let run = |order: [u16; 2], done: bool| {
        let mut st = start.snapshot();
        run_main_program(&mut st, &spec);
        for d in order {
            st.apply_action(&spec, Action::ChooseCardDef { def_id: CardDefId(d) }).unwrap();
        }
        assert_eq!(st.phase(), Phase::AwaitPrompt);
        if done {
            st.apply_action(&spec, Action::Done).unwrap();
            assert_eq!(st.phase(), Phase::AwaitChance);
        }
        st
    };
    for done in [false, true] {
        let (ab, ba) = (run([4, 2], done), run([2, 4], done));
        let (va, vb) = (ab.player_view(&spec, actor), ba.player_view(&spec, actor));
        assert_eq!(va.own_pending_top, [CardDefId(4), CardDefId(2)], "done {done}");
        assert_eq!(vb.own_pending_top, [CardDefId(2), CardDefId(4)]);
        assert_ne!(va.infoset_hash(), vb.infoset_hash());
        let (oa, ob) = (ab.player_view(&spec, opp), ba.player_view(&spec, opp));
        assert!(oa.own_pending_top.is_empty() && oa.opp_deck_known_top.is_empty());
        assert_eq!(oa, ob);
        assert_eq!(oa.infoset_hash(), ob.infoset_hash());
        let refs = ab.visible_card_refs(&spec, actor, &[0; crate::MAX_CARDS]);
        let defs: Vec<_> = refs.own_pending_top.iter().map(|r| r.def_id).collect();
        assert_eq!(defs, va.own_pending_top);
        for st in [&ab, &ba] {
            assert_opp_noninterference(st, &spec, opp);
            let copy = st.clone_with_permuted_hidden(&spec, actor, 7);
            assert_eq!(st.player_view(&spec, actor), copy.player_view(&spec, actor));
        }
    }
}

#[test]
fn final_r1_private_search_preserves_public_stack_on_opp_resample_and_decline() {
    let assert_never_in_prizes = |st: &MatchState, spec: &MatchSpec, cards: &[CardId]| {
        for seed in 0..64u64 {
            let perm = st.clone_with_permuted_hidden(spec, Seat::P1, seed);
            perm.verify_invariants().unwrap();
            assert_eq!(st.player_view(spec, Seat::P1), perm.player_view(spec, Seat::P1));
            let mut cur = perm.piles[prize_pile(Seat::P0)].head;
            while cur != NONE_U8 {
                assert!(
                    !cards.contains(&CardId(cur)),
                    "seed {seed} moved known-non-prize card {cur} into prizes"
                );
                cur = perm.cards[cur as usize].next;
            }
        }
    };

    // 1. No-shuffle VM private deck search: before pick, decline, and private picks of A / B / C.
    let spec = expansion_spec(vec![
        Instr::PickFromZone {
            zone_owner: RelSeat::Actor,
            src: PickZone::Deck,
            filter: CardFilter::Any,
            min: 0,
            max: 1,
            distinct_elements: false,
            dest: PickDest::ActorHand,
            reveal_public: false,
        },
    ]);
    let mut st = ready_main_state(&spec, 3);
    let c5 = take_from_deck(&mut st, &spec, Seat::P0, 5);
    let c6 = take_from_deck(&mut st, &spec, Seat::P0, 6);
    st.push_pile_front(deck_pile(Seat::P0), c6, Zone::Deck, REVEAL_PUBLIC | REVEAL_P0 | REVEAL_P1);
    st.push_pile_front(deck_pile(Seat::P0), c5, Zone::Deck, REVEAL_PUBLIC | REVEAL_P0 | REVEAL_P1);
    assert_eq!(
        st.player_view(&spec, Seat::P1).opp_deck_known_top,
        [CardDefId(5), CardDefId(6)]
    );
    run_main_program(&mut st, &spec);
    assert_eq!(st.phase(), Phase::AwaitPrompt);
    assert!(st.player_view(&spec, Seat::P1).opp_deck_known_top.is_empty());
    assert_never_in_prizes(&st, &spec, &[c5, c6]);

    // Decline with 0 picks (no shuffle): physical and opponent-known top [5, 6] preserved.
    let mut declined = st.snapshot();
    declined.apply_action(&spec, Action::Done).unwrap();
    assert_eq!(
        declined.player_view(&spec, Seat::P1).opp_deck_known_top,
        [CardDefId(5), CardDefId(6)]
    );
    declined.verify_invariants().unwrap();

    // Private pick of A (5), B (6), or unrevealed C (1) closing with NO shuffle:
    // opponent view must be bit-identical across all three, and c5/c6 never enter prizes.
    let mut views = Vec::new();
    for pick_def in [5u16, 6, 1] {
        let mut picked = st.snapshot();
        picked
            .apply_action(&spec, Action::ChooseCardDef { def_id: CardDefId(pick_def) })
            .unwrap();
        assert_eq!(picked.phase(), Phase::Main);
        let v = picked.player_view(&spec, Seat::P1);
        assert!(v.opp_deck_known_top.is_empty(), "pick {pick_def} leaked deck top");
        assert_never_in_prizes(&picked, &spec, &[c5, c6]);
        views.push(v);
    }
    assert_eq!(views[0], views[1]);
    assert_eq!(views[0], views[2]);

    // 2. Stage-2 attachment prompt (`AttachToChosenActorSlots`): private energy pick of A, B,
    // or unrevealed C into `VmChooseSlot` hides deck top and preserves non-prize exclusion.
    let mut spec_att = expansion_spec(vec![
        Instr::PickFromZone {
            zone_owner: RelSeat::Actor,
            src: PickZone::Deck,
            filter: CardFilter::AnyEnergy,
            min: 0,
            max: 1,
            distinct_elements: false,
            dest: PickDest::AttachToChosenActorSlots,
            reveal_public: false,
        },
    ]);
    // Turn def 5 into a third distinct Energy so we can pick unrevealed C (5) vs stacked A (2) / B (4).
    spec_att.card_defs[5] = CardDef::basic_energy(CardDefId(5), 16, Element::Water);
    let mut st_att = ready_main_state(&spec_att, 3);
    let e2 = take_from_deck(&mut st_att, &spec_att, Seat::P0, 2);
    let e4 = take_from_deck(&mut st_att, &spec_att, Seat::P0, 4);
    st_att.push_pile_front(deck_pile(Seat::P0), e4, Zone::Deck, REVEAL_PUBLIC | REVEAL_P0 | REVEAL_P1);
    st_att.push_pile_front(deck_pile(Seat::P0), e2, Zone::Deck, REVEAL_PUBLIC | REVEAL_P0 | REVEAL_P1);
    run_main_program(&mut st_att, &spec_att);
    let mut att_views = Vec::new();
    for pick_def in [2u16, 4, 5] {
        let mut s = st_att.snapshot();
        s.apply_action(&spec_att, Action::ChooseCardDef { def_id: CardDefId(pick_def) })
            .unwrap();
        assert_eq!(s.prompt_kind(), PromptKind::VmChooseSlot);
        let v = s.player_view(&spec_att, Seat::P1);
        assert!(v.opp_deck_known_top.is_empty());
        assert_never_in_prizes(&s, &spec_att, &[e2, e4]);
        att_views.push(v);
    }
    assert_eq!(att_views[0], att_views[1]);
    assert_eq!(att_views[0], att_views[2]);

    // 3. Legacy `SearchDeckToHand` awaiting shuffle (`Phase::AwaitChance`) and after shuffle.
    let mut spec_leg = expansion_spec(vec![]);
    spec_leg.card_defs[2] = trainer_card(2, 13, TrainerKind::Item, None);
    spec_leg.card_defs[2].trainer_effect = Some(crate::spec::SimpleEffect::SearchDeckToHand {
        filter: CardFilter::Any,
        min_count: 0,
        max_count: 1,
        reveal_public: false,
    });
    let mut st_leg = ready_main_state(&spec_leg, 3);
    let item = take_from_deck(&mut st_leg, &spec_leg, Seat::P0, 2);
    st_leg.push_pile_back(hand_pile(Seat::P0), item, Zone::Hand, REVEAL_P0);
    let l5 = take_from_deck(&mut st_leg, &spec_leg, Seat::P0, 5);
    let l6 = take_from_deck(&mut st_leg, &spec_leg, Seat::P0, 6);
    st_leg.push_pile_front(deck_pile(Seat::P0), l6, Zone::Deck, REVEAL_PUBLIC | REVEAL_P0 | REVEAL_P1);
    st_leg.push_pile_front(deck_pile(Seat::P0), l5, Zone::Deck, REVEAL_PUBLIC | REVEAL_P0 | REVEAL_P1);
    st_leg
        .apply_action(&spec_leg, Action::PlayTrainer { def_id: CardDefId(2) })
        .unwrap();
    let mut leg_pre_views = Vec::new();
    let mut leg_post_views = Vec::new();
    for pick_def in [5u16, 6, 1] {
        let mut s = st_leg.snapshot();
        s.apply_action(&spec_leg, Action::ChooseCardDef { def_id: CardDefId(pick_def) })
            .unwrap();
        assert_eq!(s.phase(), Phase::AwaitChance);
        let v_pre = s.player_view(&spec_leg, Seat::P1);
        assert!(v_pre.opp_deck_known_top.is_empty());
        assert_never_in_prizes(&s, &spec_leg, &[l5, l6]);
        leg_pre_views.push(v_pre);
        s.apply_chance(&spec_leg, 0).unwrap();
        assert_eq!(s.phase(), Phase::Main);
        let v_post = s.player_view(&spec_leg, Seat::P1);
        assert!(v_post.opp_deck_known_top.is_empty());
        assert_never_in_prizes(&s, &spec_leg, &[l5, l6]);
        leg_post_views.push(v_post);
    }
    assert_eq!(leg_pre_views[0], leg_pre_views[1]);
    assert_eq!(leg_pre_views[0], leg_pre_views[2]);
    assert_eq!(leg_post_views[0], leg_post_views[1]);
    assert_eq!(leg_post_views[0], leg_post_views[2]);

    // 4. Subsequent `TopDeckSplit` after a private non-shuffle pick must preserve non-prize
    // exclusion on A/B through TempReveal into Hand and bottom of Deck.
    let spec_split = expansion_spec(vec![
        Instr::PickFromZone {
            zone_owner: RelSeat::Actor,
            src: PickZone::Deck,
            filter: CardFilter::Any,
            min: 0,
            max: 1,
            distinct_elements: false,
            dest: PickDest::ActorHand,
            reveal_public: false,
        },
        Instr::TopDeckSplit { look: 2 },
    ]);
    let mut st_split = ready_main_state(&spec_split, 3);
    let s5 = take_from_deck(&mut st_split, &spec_split, Seat::P0, 5);
    let s6 = take_from_deck(&mut st_split, &spec_split, Seat::P0, 6);
    st_split.push_pile_front(deck_pile(Seat::P0), s6, Zone::Deck, REVEAL_PUBLIC | REVEAL_P0 | REVEAL_P1);
    st_split.push_pile_front(deck_pile(Seat::P0), s5, Zone::Deck, REVEAL_PUBLIC | REVEAL_P0 | REVEAL_P1);
    run_main_program(&mut st_split, &spec_split);
    st_split.apply_action(&spec_split, Action::ChooseCardDef { def_id: CardDefId(1) }).unwrap();
    assert_eq!(st_split.prompt_kind(), PromptKind::VmChooseCardDef);
    assert_never_in_prizes(&st_split, &spec_split, &[s5, s6]);
    st_split.apply_action(&spec_split, Action::ChooseCardDef { def_id: CardDefId(5) }).unwrap();
    assert_eq!(st_split.phase(), Phase::Main);
    assert_never_in_prizes(&st_split, &spec_split, &[s5, s6]);

    // 5. Public deck search -> hand shuffle (`ShuffleHandIntoDeck` and legacy `ShuffleHandAndDraw`)
    // preserves non-prize exclusion for the publicly revealed card.
    let spec_shuf = expansion_spec(vec![
        Instr::PickFromZone {
            zone_owner: RelSeat::Actor,
            src: PickZone::Deck,
            filter: CardFilter::Any,
            min: 1,
            max: 1,
            distinct_elements: false,
            dest: PickDest::ActorHand,
            reveal_public: true,
        },
        Instr::ShuffleHandIntoDeck { seat: RelSeat::Actor },
    ]);
    let mut st_shuf = ready_main_state(&spec_shuf, 3);
    let pub5 = st_shuf.find_first_in_pile_by_def(&spec_shuf, deck_pile(Seat::P0), CardDefId(5)).unwrap();
    run_main_program(&mut st_shuf, &spec_shuf);
    st_shuf.apply_action(&spec_shuf, Action::ChooseCardDef { def_id: CardDefId(5) }).unwrap();
    assert_eq!(st_shuf.phase(), Phase::AwaitChance);
    assert_never_in_prizes(&st_shuf, &spec_shuf, &[pub5]);
    st_shuf.apply_chance(&spec_shuf, 0).unwrap();
    assert_eq!(st_shuf.phase(), Phase::Main);
    assert_never_in_prizes(&st_shuf, &spec_shuf, &[pub5]);
}

#[test]
fn final_r2_legacy_deck_search_keeps_actor_prizes_fixed_on_resample() {
    let mut spec = expansion_spec(vec![]);
    spec.card_defs[2] = trainer_card(2, 13, TrainerKind::Item, None);
    spec.card_defs[2].trainer_effect = Some(crate::spec::SimpleEffect::SearchDeckToHand {
        filter: CardFilter::Any,
        min_count: 0,
        max_count: 1,
        reveal_public: false,
    });
    let mut st = ready_main_state(&spec, 3);
    let item = take_from_deck(&mut st, &spec, Seat::P0, 2);
    st.push_pile_back(hand_pile(Seat::P0), item, Zone::Hand, REVEAL_P0);
    st.apply_action(&spec, Action::PlayTrainer { def_id: CardDefId(2) }).unwrap();
    assert_eq!(st.prompt_kind(), PromptKind::ChooseDeckSearchCard);
    st.apply_action(&spec, Action::Done).unwrap();
    assert_eq!(st.phase(), Phase::AwaitChance);
    st.apply_chance(&spec, 0).unwrap();
    assert_eq!(st.phase(), Phase::Main);
    let base_prizes = sorted_pile_defs(&st, &spec, prize_pile(Seat::P0));
    for seed in 0..64u64 {
        let perm = st.clone_with_permuted_hidden(&spec, Seat::P0, seed);
        assert_eq!(
            sorted_pile_defs(&perm, &spec, prize_pile(Seat::P0)),
            base_prizes,
            "seed {seed} altered actor prizes after legacy deck search"
        );
    }
    st.verify_invariants().unwrap();
}

#[test]
fn final_r4_foreign_energy_returns_to_owner_discard_on_retreat_and_ko() {
    let mut spec = expansion_spec(vec![]);
    spec.card_defs[0].retreat_cost = 1;
    // Retreat path: P0's energy attached to P1's Active returns to P0's discard on P1 retreat.
    let mut st_retreat = ready_main_state(&spec, 3);
    let b = take_from_deck(&mut st_retreat, &spec, Seat::P1, 0);
    let bslot = st_retreat.first_empty_bench_slot(Seat::P1).unwrap();
    st_retreat.place_basic_on_slot(bslot, b, false);
    st_retreat.apply_action(&spec, Action::EndTurn).unwrap();
    assert_eq!(st_retreat.active_seat(), Seat::P1);
    assert_eq!(st_retreat.phase(), Phase::Main);
    attach_from_deck(&mut st_retreat, &spec, Seat::P0, 4, 9);
    let p0_disc = st_retreat.piles[discard_pile(Seat::P0)].len;
    let p1_disc = st_retreat.piles[discard_pile(Seat::P1)].len;
    st_retreat
        .apply_action(&spec, Action::Retreat { bench_slot: bslot as u8 })
        .unwrap();
    assert_eq!(st_retreat.piles[discard_pile(Seat::P0)].len, p0_disc + 1);
    assert_eq!(st_retreat.piles[discard_pile(Seat::P1)].len, p1_disc);
    st_retreat.verify_invariants().unwrap();

    // KO path: P0's energy attached to P1's Active returns to P0's discard on KO.
    let mut st_ko = ready_main_state(&spec, 3);
    attach_from_deck(&mut st_ko, &spec, Seat::P0, 4, 9);
    let p0_disc = st_ko.piles[discard_pile(Seat::P0)].len;
    let p1_disc = st_ko.piles[discard_pile(Seat::P1)].len;
    st_ko.board[9].damage = st_ko.effective_hp(&spec, 9) - 10;
    st_ko.apply_action(&spec, Action::Attack { attack_idx: 0 }).unwrap();
    assert_eq!(st_ko.piles[discard_pile(Seat::P0)].len, p0_disc + 1);
    assert_eq!(st_ko.piles[discard_pile(Seat::P1)].len, p1_disc + 1);
    st_ko.verify_invariants().unwrap();
}

#[test]
fn final_r5_loop_choice_restoring_hp_clears_stale_attack_ko_marker() {
    let mut spec = expansion_spec(vec![
        Instr::BenchSnipeDamage { damage: 20 },
        Instr::MoveOppDamageCounters { max_counters: 2 },
    ]);
    spec.card_defs[0].attacks[0].as_mut().unwrap().program = Some(ProgramId(0));
    spec.card_defs[5].passive = PassiveEffect::ReducePrizeTakenByOneForTrait { trait_mask: 1 << 27 };
    spec.card_defs[6].hp = 200;
    spec.card_defs[6].prize_value = 2;
    spec.card_defs[6].trait_mask = 1 << 27;
    let mut st = ready_main_state(&spec, 3);
    let def6 = take_from_deck(&mut st, &spec, Seat::P1, 6);
    let b10 = st.first_empty_bench_slot(Seat::P1).unwrap();
    st.place_basic_on_slot(b10, def6, false);
    attach_from_deck(&mut st, &spec, Seat::P1, 5, b10);
    st.board[b10].damage = 180;
    // Snipe b10 for 20 -> 200/200 with attack-KO marker, then MoveOppDamageCounters (max 2).
    st.apply_action(&spec, Action::Attack { attack_idx: 0 }).unwrap();
    st.apply_action(&spec, Action::ChooseSlot { slot: b10 as u8 }).unwrap();
    assert_ne!(st.board[b10].flags & crate::state::SLOT_KO_BY_ATTACK_DAMAGE, 0);
    // Iteration 1: move 1 counter OFF b10 -> slot 9 (b10 drops to 190 < 200).
    st.apply_action(&spec, Action::ChooseSlot { slot: b10 as u8 }).unwrap();
    st.apply_action(&spec, Action::ChooseSlot { slot: 9 }).unwrap();
    // `continue_vm_loop` MUST clear the stale attack-KO marker on b10.
    assert_eq!(
        st.board[b10].flags & crate::state::SLOT_KO_BY_ATTACK_DAMAGE,
        0,
        "continue_vm_loop must clear stale attack-KO marker when b10 drops below lethal"
    );
    // Iteration 2: move 1 counter FROM slot 9 BACK ONTO b10 (b10 returns to 200 by effect).
    st.apply_action(&spec, Action::ChooseSlot { slot: 9 }).unwrap();
    st.apply_action(&spec, Action::ChooseSlot { slot: b10 as u8 }).unwrap();
    assert_eq!(st.piles[prize_pile(Seat::P0)].len, 0, "full 2 Prizes awarded");
    assert_eq!(st.outcome(), Some(MatchOutcome::Winner(Seat::P0)));
    st.verify_invariants().unwrap();
}
