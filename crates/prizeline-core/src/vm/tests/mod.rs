include!("passive_tests.rs");
use super::*;
use crate::bytecode::{CompiledProgram, TriggerDef};
use crate::spec::{
    AbilityDef, AttackDef, AttackEffect, EnergyCost, EnergyKind, FormatConfig, PassiveEffect,
    SimpleEffect, TrainerKind,
};
use crate::state::{COND_CONFUSED, COND_POISONED, EffectKind, Header64, InPlay16, Pile4};
use crate::{ChanceSpec, StepOutcome};
use core::mem::{align_of, size_of};

fn test_format() -> FormatConfig {
    FormatConfig {
        ruleset: crate::RulesetVersion::Standard2026_02,
        deck_size_per_seat: 14,
        opening_hand_size: 4,
        prizes_per_seat: 2,
        bench_limit: 5,
        turn_limit: 0,
        allow_turn1_supporter: true,
        allow_turn1_attack: true,
    }
}

fn base_creature(id: u16, species: u16, stage: Stage, elem: Element, hp: u16) -> CardDef {
    CardDef {
        hand_bench_condition: None,
        setup_place_active: false,
        enter_only_via_effect: false,
        evolution_alias: None,
        allow_turn_one_first_supporter: false,
        is_combined_stadium: false,
        stage: Some(stage),
        retreat_cost: 1,
        attacks: [
            Some(AttackDef {
                usable_turn_one_going_first: false,
                cost: EnergyCost::FREE,
                base_damage: 20,
                effect: AttackEffect::None,
                program: None,
            }),
            None,
        ],
        ..CardDef::basic_creature(CardDefId(id), species, elem, hp)
    }
}

fn trainer_card(id: u16, species: u16, kind: TrainerKind, prog: Option<ProgramId>) -> CardDef {
    CardDef {
        hand_bench_condition: None,
        setup_place_active: false,
        enter_only_via_effect: false,
        evolution_alias: None,
        allow_turn_one_first_supporter: false,
        is_combined_stadium: false,
        id: CardDefId(id),
        species_id: species,
        supertype: Supertype::Trainer,
        stage: None,
        evolves_from_species: None,
        trainer_kind: Some(kind),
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
        energy_provision: crate::spec::EnergyProvision::Standard,
        trait_mask: 0,
        stadium_ability: None,
        energy_provides: Element::Colorless,
        energy_amount: 0,
        attacks: [None, None],
        ability: None,
        trainer_effect: None,
        trainer_program: prog,
        trigger: None,
        passive_when: None,
        second_passive: None,
        passive: PassiveEffect::None,
    }
}

fn special_energy(id: u16, species: u16, elem: Element) -> CardDef {
    CardDef {
        hand_bench_condition: None,
        setup_place_active: false,
        enter_only_via_effect: false,
        evolution_alias: None,
        allow_turn_one_first_supporter: false,
        is_combined_stadium: false,
        id: CardDefId(id),
        species_id: species,
        supertype: Supertype::Energy,
        stage: None,
        evolves_from_species: None,
        trainer_kind: None,
        energy_kind: Some(EnergyKind::Special),
        element: elem,
        hp: 0,
        weakness: None,
        resistance: None,
        retreat_cost: 0,
        prize_value: 0,
        has_rule_box: false,
        is_tera: false,
        is_ace_spec: false,
        energy_provision: crate::spec::EnergyProvision::Standard,
        trait_mask: 0,
        stadium_ability: None,
        energy_provides: elem,
        energy_amount: 1,
        attacks: [None, None],
        ability: None,
        trainer_effect: None,
        trainer_program: None,
        trigger: None,
        passive_when: None,
        second_passive: None,
        passive: PassiveEffect::None,
    }
}

/// Build a clean, deterministic Main-phase state with exact hands, decks, discards,
/// and board setups (preserving 100% card conservation across all 28 physical cards).
fn ready_main_state(spec: &MatchSpec, turn: u16) -> MatchState {
    let mut st = MatchState::new_initial(spec, 777, 1, Seat::P0);
    // Move each seat's first Basic from deck to Active, 2 cards to Prizes,
    // and leave the rest in Deck. Callers can then place specific cards into Hand/Discard/Bench.
    for seat in [Seat::P0, Seat::P1] {
        let mut active_cid = None;
        let mut cur = st.piles[deck_pile(seat)].head;
        while cur != NONE_U8 {
            if spec.def_of(CardId(cur)).is_basic_creature() {
                active_cid = Some(CardId(cur));
                break;
            }
            cur = st.cards[cur as usize].next;
        }
        let act = active_cid.expect("deck has basic");
        st.remove_from_pile(deck_pile(seat), act);
        st.place_basic_on_slot(active_slot(seat), act, false);

        for _ in 0..spec.format.prizes_per_seat {
            if let Some(p) = st.pop_pile_front(deck_pile(seat)) {
                st.push_pile_back(prize_pile(seat), p, Zone::Prizes, 0);
            }
        }
    }
    st.header.turn = turn;
    st.header.active_seat = Seat::P0 as u8;
    st.header.chooser = Seat::P0 as u8;
    st.header.phase = Phase::Main as u8;
    st.header.prompt_kind = PromptKind::MainAction as u8;
    st.header.chance_kind = ChanceKind::None as u8;
    st.verify_invariants().expect("initial main invariants");
    st
}

fn move_def_deck_to_hand(st: &mut MatchState, spec: &MatchSpec, seat: Seat, def_id: CardDefId) {
    let cid = st
        .find_first_in_pile_by_def(spec, deck_pile(seat), def_id)
        .expect("card in deck");
    st.remove_from_pile(deck_pile(seat), cid);
    st.push_pile_back(hand_pile(seat), cid, Zone::Hand, reveal_bit_for(seat));
}

fn move_def_deck_to_discard(
    st: &mut MatchState,
    spec: &MatchSpec,
    seat: Seat,
    def_id: CardDefId,
) {
    let cid = st
        .find_first_in_pile_by_def(spec, deck_pile(seat), def_id)
        .expect("card in deck");
    st.remove_from_pile(deck_pile(seat), cid);
    st.push_pile_back(
        discard_pile(seat),
        cid,
        Zone::Discard,
        REVEAL_PUBLIC | REVEAL_P0 | REVEAL_P1,
    );
}

fn move_def_deck_to_bench(
    st: &mut MatchState,
    spec: &MatchSpec,
    seat: Seat,
    def_id: CardDefId,
) -> usize {
    let cid = st
        .find_first_in_pile_by_def(spec, deck_pile(seat), def_id)
        .expect("card in deck");
    let slot = st.first_empty_bench_slot(seat).expect("open bench");
    st.remove_from_pile(deck_pile(seat), cid);
    st.place_basic_on_slot(slot, cid, false);
    slot
}

fn expansion_spec(instrs: Vec<Instr>) -> MatchSpec {
    try_expansion_spec(instrs).unwrap()
}

fn try_expansion_spec(mut instrs: Vec<Instr>) -> Result<MatchSpec, &'static str> {
    instrs.push(Instr::Halt);
    let mut body = base_creature(0, 11, Stage::Basic, Element::Fire, 200);
    body.trait_mask = 1 << 27;
    let mut evolved = base_creature(6, 22, Stage::Stage2, Element::Fire, 230);
    evolved.evolves_from_species = Some(body.species_id);
    let defs = vec![
        body,
        base_creature(1, 12, Stage::Basic, Element::Water, 180),
        CardDef::basic_energy(CardDefId(2), 13, Element::Fire),
        trainer_card(3, 14, TrainerKind::Stadium, None),
        special_energy(4, 15, Element::Colorless),
        trainer_card(5, 16, TrainerKind::Tool, None),
        evolved,
    ];
    let deck = [0, 1, 1, 2, 1, 2, 3, 4, 5, 6, 0, 1, 1, 1].map(CardDefId);
    MatchSpec::with_programs(
        test_format(),
        defs,
        vec![CompiledProgram::from_instrs(vec![], instrs)],
        &deck,
        &deck,
    )
}

fn take_from_deck(st: &mut MatchState, spec: &MatchSpec, seat: Seat, id: u16) -> CardId {
    let pile = deck_pile(seat);
    let card = st
        .find_first_in_pile_by_def(spec, pile, CardDefId(id))
        .unwrap();
    st.remove_from_pile(pile, card);
    card
}

fn run_main_program(st: &mut MatchState, spec: &MatchSpec) {
    let slot = active_slot(Seat::P0);
    st.start_vm_program(
        spec,
        ProgramId(0),
        Seat::P0,
        slot as u8,
        slot as u8,
        st.board[slot].incarnation,
        st.board[slot].root_card,
        VmContext::Main,
    );
}

#[test]
fn m7b_choose_all_hosts_before_looking_and_apply_condition_after_shuffle() {
    let actor = Seat::P0;
    for mask in [128, crate::COND_ASLEEP | crate::COND_PARALYZED] {
        assert!(try_expansion_spec(vec![Instr::SearchAttachToChosenBoard {
            board_filter: BoardFilter::Basic, energy: Element::Fire, max_hosts: 2,
            active_condition: mask,
        }]).is_err());
    }
    let spec = expansion_spec(vec![Instr::SearchAttachToChosenBoard {
        board_filter: BoardFilter::Basic, energy: Element::Fire, max_hosts: 2,
        active_condition: crate::COND_POISONED,
    }]);
    let mut st = ready_main_state(&spec, 3);
    let bench = move_def_deck_to_bench(&mut st, &spec, actor, CardDefId(1)) as u8;
    run_main_program(&mut st, &spec);
    assert!(!st.legal_actions(&spec).contains(&Action::Done));
    selection_step(&mut st, &spec, Action::ChooseSlot {slot: bench});
    assert!(st.legal_actions(&spec).contains(&Action::Done));
    let mut one_host = st.snapshot();
    selection_step(&mut one_host, &spec, Action::Done);
    assert!(one_host.deck_multiset_known(actor));
    assert_eq!(st.prompt_kind(), PromptKind::VmChooseSlot);
    assert!(st.player_view(&spec, actor).own_revealed.is_empty());
    assert!(!st.legal_actions(&spec).contains(&Action::ChooseSlot {slot: bench}));
    selection_step(&mut st, &spec, Action::ChooseSlot {slot: 0});
    assert!(st.deck_multiset_known(actor));
    for viewer in [actor, actor.opponent()] {
        let ranks = st.player_view(&spec, viewer).pending_attachment_hosts.unwrap();
        assert_eq!((ranks[bench as usize], ranks[0]), (1, 2));
        assert_opp_noninterference(&st, &spec, viewer);
    }
    assert_eq!(st.prompt_context(&spec), Some([2, NONE_U8, bench]));
    selection_step(&mut st, &spec, Action::Done);
    assert_eq!(st.prompt_context(&spec), Some([2, NONE_U8, 0]));
    selection_step(&mut st, &spec, Action::ChooseCardDef {def_id: CardDefId(2)});
    assert_eq!(st.board[0].special_conditions, 0);
    assert_eq!(st.phase(), Phase::AwaitChance);
    assert_eq!(st.attached_energy_units(&spec, 0), 1);
    st.apply_chance(&spec, 0).unwrap();
    assert_eq!(st.board[0].special_conditions, crate::COND_POISONED);
    st.verify_invariants().unwrap();
}

#[test]
fn m7b_public_search_never_identifies_the_position_of_a_duplicate() {
    let owner = Seat::P0;
    let viewer = owner.opponent();
    for op in [
        Instr::SearchAndEvolveFromDeck,
        Instr::SearchAttachToChosenBoard {
            board_filter: BoardFilter::Basic, energy: Element::Fire, max_hosts: 2,
            active_condition: 0,
        },
    ] {
        let mut spec = expansion_spec(vec![op]);
        if op == Instr::SearchAndEvolveFromDeck {
            spec.card_defs[2] = base_creature(2, 13, Stage::Stage1, Element::Water, 100);
            spec.card_defs[2].evolves_from_species = Some(spec.card_defs[0].species_id);
        }
        let deck = deck_pile(owner);
        let prizes = prize_pile(owner);
        let mut left = ready_main_state(&spec, 3);
        let bench = move_def_deck_to_bench(&mut left, &spec, owner, CardDefId(1));
        let known = take_from_deck(&mut left, &spec, owner, 2);
        let other = take_from_deck(&mut left, &spec, owner, 5);
        let duplicate = take_from_deck(&mut left, &spec, owner, 2);
        left.push_pile_front(deck, duplicate, Zone::Deck, 0);
        for card in [known, other] {
            left.push_pile_back(deck, card, Zone::Deck, 0);
            left.cards[card.0 as usize].flags = 1 | crate::state::BOTTOM_GROUP_PUBLIC;
        }
        let mut right = left.snapshot();
        right.remove_from_pile(deck, duplicate);
        let hidden_prize = right.pop_pile_front(prizes).unwrap();
        right.push_pile_front(deck, hidden_prize, Zone::Deck, 0);
        right.push_pile_front(prizes, duplicate, Zone::Prizes, 0);
        assert_eq!(left.player_view(&spec, viewer), right.player_view(&spec, viewer));

        for st in [&mut left, &mut right] {
            run_main_program(st, &spec);
            if op != Instr::SearchAndEvolveFromDeck {
                selection_step(st, &spec, Action::ChooseSlot { slot: 0 });
                selection_step(st, &spec, Action::ChooseSlot { slot: bench as u8 });
            }
            selection_step(st, &spec, Action::ChooseCardDef { def_id: CardDefId(2) });
            assert_eq!(st.phase(), Phase::AwaitPrompt);
            assert_opp_noninterference(st, &spec, viewer);
        }
        assert_eq!(left.player_view(&spec, viewer), right.player_view(&spec, viewer));
        for seed in 0..32 {
            let l = left.clone_with_permuted_hidden(&spec, viewer, seed);
            let r = right.clone_with_permuted_hidden(&spec, viewer, seed);
            assert_eq!(pile_defs(&l, &spec, prizes), pile_defs(&r, &spec, prizes));
        }
    }
}

#[test]
fn m7b_scratch_resets_between_host_search_and_board_discard_loops() {
    let search = Instr::SearchAttachToChosenBoard {
        board_filter: BoardFilter::Any, energy: Element::Fire, max_hosts: 1, active_condition: 0,
    };
    let pick = Instr::PickFromZone {
        zone_owner: RelSeat::Actor, src: PickZone::Hand, filter: CardFilter::Any,
        min: 1, max: 1, distinct_elements: false, dest: PickDest::ActorDiscard, reveal_public: true,
    };
    let spec = expansion_spec(vec![search, search, pick, Instr::DiscardOwnBoardEnergyFiltered {
        filter: CardFilter::AnyEnergy, board_filter: BoardFilter::Any, min: 1, max: 2,
    }]);
    let mut state = ready_main_state(&spec, 3);
    move_def_deck_to_hand(&mut state, &spec, Seat::P0, CardDefId(3));
    run_main_program(&mut state, &spec);
    for _ in 0..2 {
        selection_step(&mut state, &spec, Action::ChooseSlot { slot: 0 });
        selection_step(&mut state, &spec, Action::ChooseCardDef { def_id: CardDefId(2) });
        state.apply_chance(&spec, 0).unwrap();
    }
    selection_step(&mut state, &spec, Action::ChooseCardDef { def_id: CardDefId(3) });
    assert!(!state.legal_actions(&spec).contains(&Action::Done));
    selection_step(&mut state, &spec, Action::ChooseSlot { slot: 0 });
    // A unique definition on this host is discarded immediately.
    assert!(state.legal_actions(&spec).contains(&Action::Done));
    assert_eq!(state.attached_energy_units(&spec, 0), 1);
    selection_step(&mut state, &spec, Action::ChooseSlot { slot: 0 });
    assert_eq!(state.attached_energy_units(&spec, 0), 0);
    state.verify_invariants().unwrap();
}

#[test]
fn m7b_revealed_opposing_hand_card_goes_to_owners_known_bottom() {
    let pick = Instr::PickFromZone {
        zone_owner: RelSeat::Opponent, src: PickZone::Hand, filter: CardFilter::Any,
        min: 1, max: 1, distinct_elements: false, dest: PickDest::ZoneOwnerDeckBottom,
        reveal_public: false,
    };
    assert!(try_expansion_spec(vec![pick]).is_err());
    let spec = expansion_spec(vec![Instr::RevealOppHand { active: true }, pick,
        Instr::RevealOppHand { active: false }]);
    let mut st = ready_main_state(&spec, 3);
    move_def_deck_to_hand(&mut st, &spec, Seat::P1, CardDefId(2));
    move_def_deck_to_hand(&mut st, &spec, Seat::P1, CardDefId(4));
    run_main_program(&mut st, &spec);
    selection_step(&mut st, &spec, Action::ChooseCardDef {def_id: CardDefId(4)});
    let tail = st.piles[deck_pile(Seat::P1)].tail;
    assert_eq!(spec.def_id_of(CardId(tail)), CardDefId(4));
    for seat in [Seat::P0, Seat::P1] {
        assert_ne!(st.cards[tail as usize].reveal_mask & reveal_bit_for(seat), 0);
        assert_opp_noninterference(&st, &spec, seat);
    }
}

#[test]
fn m7b_public_damage_scales_and_conditions() {
    let actor = Seat::P0;
    for (scale, expected) in [
        (DamageScale::HostEnergyOfElement(Some(Element::Fire)), 10),
        (DamageScale::HostEnergyOfElement(Some(Element::Water)), 0),
        (DamageScale::OppActiveDamageCounters, 40),
        (DamageScale::BoardDamageCounters(RelSeat::Actor, BoardFilter::BenchOnly), 30),
        (DamageScale::HandSize(RelSeat::Opponent), 20),
    ] {
        let spec = expansion_spec(vec![Instr::DealScaledDamage { base: 0, per_unit: 10, scale, ignore_defender_effects: false }]);
        let mut st = ready_main_state(&spec, 2);
        let slot = move_def_deck_to_bench(&mut st, &spec, actor, CardDefId(1));
        st.board[slot].damage = 30;
        st.board[9].damage = 40;
        attach_from_deck(&mut st, &spec, actor, 2, 0);
        for id in [1, 2] {
            move_def_deck_to_hand(&mut st, &spec, Seat::P1, CardDefId(id));
        }
        for (condition, expected) in [
            (Condition::OwnActiveMatches(BoardFilter::Basic), true),
            (Condition::AllOwnBoardMatch(BoardFilter::Basic), true),
            (Condition::AllOwnBoardMatch(BoardFilter::RuleBox), false),
            (Condition::HostDamageCountersAtLeast(1), false),
            (Condition::FirstTurnOnly, true),
        ] { assert_eq!(st.eval_condition(&spec, actor, Some(0), 0, condition), expected); }
        assert!(!st.eval_condition(&spec, actor.opponent(), None, 0, Condition::FirstTurnOnly));
        assert_opp_noninterference(&st, &spec, actor);
        run_main_program(&mut st, &spec);
        assert_eq!(st.board[9].damage, 40 + expected);
        st.verify_invariants().unwrap();
    }
}

#[test]
fn m7b_active_trait_requires_a_functioning_ability() {
    let mut spec = expansion_spec(vec![Instr::Halt]);
    let actor = Seat::P0;
    let mut state = ready_main_state(&spec, 3);
    let condition = Condition::OwnActiveHasAbilityWithTrait(1 << 27);
    assert!(!state.eval_condition(&spec, actor, Some(0), 0, condition));
    spec.card_defs[0].ability = Some(AbilityDef::new(SimpleEffect::Draw { count: 1 }));
    assert!(state.eval_condition(&spec, actor, Some(0), 0, condition));
    assert!(!state.eval_condition(&spec, actor, Some(0), 0, Condition::OwnActiveHasAbilityWithTrait(1)));
    spec.card_defs[1].passive = PassiveEffect::LockAbilitiesWhileActive {
        filter: BoardFilter::Basic, opp_active_only: true,
    };
    let bench = move_def_deck_to_bench(&mut state, &spec, actor.opponent(), CardDefId(1));
    state.switch_in_play(&spec, actor.opponent(), bench);
    assert!(!state.eval_condition(&spec, actor, Some(0), 0, condition));
    assert_opp_noninterference(&state, &spec, actor);
    state.verify_invariants().unwrap();
}

#[test]
fn m7b_first_supporter_and_repeatable_or_named_ability() {
    let actor = Seat::P0;
    let mut spec = expansion_spec(vec![Instr::Halt]);
    spec.format.allow_turn1_supporter = false;
    spec.card_defs[3].trainer_kind = Some(TrainerKind::Supporter);
    spec.card_defs[3].trainer_program = Some(ProgramId(0));
    spec.programs[0].preconditions.push(Condition::HandSizeExactExcludingSelf(0));
    let mut st = ready_main_state(&spec, 1);
    move_def_deck_to_hand(&mut st, &spec, actor, CardDefId(3));
    let play = Action::PlayTrainer { def_id: CardDefId(3) };
    assert!(!st.legal_actions(&spec).as_slice().contains(&play));
    spec.card_defs[3].allow_turn_one_first_supporter = true;
    st.apply_action(&spec, play).unwrap();
    assert_ne!(st.header.flags[0] & crate::state::SEAT_FLAG_SUPPORTER_PLAYED, 0);
    let ability = Action::UseAbility { slot: 0 };
    let mut ab = AbilityDef::new(SimpleEffect::Draw {count: 1});
    ab.unlimited_per_turn = true;
    spec.card_defs[0].ability = Some(ab);
    for _ in 0..2 { st.apply_action(&spec, ability).unwrap(); }
    assert_eq!(st.board[0].ability_used_mask, 0);
    ab.unlimited_per_turn = false;
    ab.named_group_bit = Some(31);
    spec.card_defs[0].ability = Some(ab);
    st.apply_action(&spec, ability).unwrap();
    assert_eq!(st.ability_group_used(actor), 1 << 31);
    assert!(!st.legal_actions(&spec).as_slice().contains(&ability));
    assert_opp_noninterference(&st, &spec, actor);
    st.verify_invariants().unwrap();
}

#[test]
fn m7b_switch_trigger_consumed_only_on_acceptance_follows_copy() {
    let mut spec = expansion_spec(vec![Instr::Draw { seat: RelSeat::Actor, count: 1 }]);
    spec.card_defs[1].trigger = Some(TriggerDef {
        kind: TriggerKind::OnMoveBenchToActive, optional: true, named_group_bit: None, program: ProgramId(0)
    });
    let mut st = ready_main_state(&spec, 3);
    let seat = Seat::P0;
    let slot = move_def_deck_to_bench(&mut st, &spec, seat, CardDefId(1));
    for decision in [0, 1] {
        st.switch_in_play(&spec, seat, slot);
        st.finish_vm_or_triggers(&spec, VmContext::Main);
        assert_eq!(st.header.prompt_kind, PromptKind::VmConfirmTrigger as u8);
        assert_opp_noninterference(&st, &spec, seat.opponent());
        st.apply_action(&spec, Action::ChooseCount {count: decision}).unwrap();
        st.switch_in_play(&spec, seat, slot);
    }
    st.switch_in_play(&spec, seat, slot);
    st.finish_vm_or_triggers(&spec, VmContext::Main);
    assert_eq!(st.phase(), Phase::Main);
    assert_eq!(st.piles[hand_pile(seat)].len, 1);
    st.verify_invariants().unwrap();
}

#[test]
fn m7b_previous_turn_ko_traits_and_attack_cause() {
    for from_damage in [false, true] {
        let spec = expansion_spec(vec![]);
        let mut st = ready_main_state(&spec, 3);
        move_def_deck_to_bench(&mut st, &spec, Seat::P1, CardDefId(1));
        if from_damage {
            st.deal_attack_damage(&spec, Seat::P0, 9, 200, false);
        } else {
            st.add_slot_damage(&spec, 9, 200);
        }
        st.resolve_knockouts(&spec, KoWindow::Main, ResumeTag::AfterMainPromote);
        st.apply_action(&spec, Action::ChooseSlot {slot: 10}).unwrap();
        st.apply_action(&spec, Action::EndTurn).unwrap();
        let condition = |state: &MatchState, cond| state.eval_condition(&spec, Seat::P1, None, 0, cond);
        assert!(condition(&st, Condition::OppKoLastTurnWithTrait(1 << 27)));
        assert!(!condition(&st, Condition::OppKoLastTurnWithTrait(1 << 3)));
        assert_eq!(condition(&st, Condition::OppAttackDamageKoLastTurn), from_damage);
        assert_eq!(condition(&st, Condition::OppAttackDamageKoLastTurnWithTrait(1 << 27)), from_damage);
        st.apply_action(&spec, Action::EndTurn).unwrap();
        assert!(!condition(&st, Condition::OppKoLastTurnWithTrait(u32::MAX)));
        st.verify_invariants().unwrap();
        assert_opp_noninterference(&st, &spec, Seat::P1);
    }
}

#[test]
fn m7b_simultaneous_knockouts_keep_traits_paired_with_their_cause() {
    let mut spec = expansion_spec(vec![]);
    spec.card_defs[1].trait_mask = 1 << 12;
    let mut state = ready_main_state(&spec, 3);
    let target = move_def_deck_to_bench(&mut state, &spec, Seat::P1, CardDefId(1));
    state.deal_attack_damage(&spec, Seat::P0, target, 180, false);
    state.add_slot_damage(&spec, 9, 200);
    state.resolve_knockouts(&spec, KoWindow::Attack, ResumeTag::AfterMainPromote);
    let history = state.settled_main_history();
    assert_eq!(history.ko_traits[1], (1 << 27) | (1 << 12));
    assert_eq!(history.ko_attack_traits[1], 1 << 12);
    assert!(history.ko_by_attack[1]);
    state.verify_invariants().unwrap();
    for viewer in [Seat::P0, Seat::P1] {
        assert_opp_noninterference(&state, &spec, viewer);
    }
}

#[test]
fn m7b_replace_prizes_shuffle_only_prizes_then_end_turn() {
    let spec = expansion_spec(vec![Instr::ReplacePrizesFromDeck, Instr::EndTurnAfterEffect]);
    let seat = Seat::P0;
    let mut st = ready_main_state(&spec, 3);
    let prizes = st.piles[prize_pile(seat)].len;
    let deck = st.piles[deck_pile(seat)].len;
    let first = st.piles[deck_pile(seat)].head;
    run_main_program(&mut st, &spec);
    assert_eq!(st.phase(), Phase::AwaitChance);
    assert_opp_noninterference(&st, &spec, seat.opponent());
    st.apply_chance(&spec, 0).unwrap();
    assert_eq!(st.piles[prize_pile(seat)].head, first);
    assert_eq!(st.piles[prize_pile(seat)].len, prizes);
    assert_eq!(st.piles[deck_pile(seat)].len, deck);
    assert_eq!(st.active_seat(), seat.opponent());
    st.verify_invariants().unwrap();
    for viewer in [seat, seat.opponent()] { assert_opp_noninterference(&st, &spec, viewer); }
}

#[test]
fn m7b_copy_opposing_trait_attack_and_heal_excluding_source_copy() {
    let mut spec = expansion_spec(vec![Instr::CopyOppActiveAttackIfTera]);
    let mut st = ready_main_state(&spec, 3);
    run_main_program(&mut st, &spec);
    assert_eq!(st.board[9].damage, 0);
    spec.card_defs[0].is_tera = true;
    spec.card_defs[0].attacks[0].as_mut().unwrap().base_damage = 70;
    run_main_program(&mut st, &spec);
    assert_eq!(st.board[9].damage, 70);
    let mut spec = expansion_spec(vec![Instr::HealActivePerDiscardedCopy { base: 30, per_copy: 30 }]);
    spec.card_defs[5].species_id = spec.card_defs[3].species_id;
    spec.card_defs[3].trainer_kind = Some(TrainerKind::Item);
    spec.card_defs[3].trainer_program = Some(ProgramId(0));
    let mut st = ready_main_state(&spec, 3);
    move_def_deck_to_hand(&mut st, &spec, Seat::P0, CardDefId(3));
    move_def_deck_to_discard(&mut st, &spec, Seat::P0, CardDefId(5));
    st.board[0].damage = 90;
    st.apply_action(&spec, Action::PlayTrainer {def_id: CardDefId(3)}).unwrap();
    assert_eq!(st.board[0].damage, 30);
    st.verify_invariants().unwrap();
    assert_opp_noninterference(&st, &spec, Seat::P1);
}

#[test]
fn compound_filters_and_disjunctive_legality() {
    let mut spec = expansion_spec(vec![]);
    let seat = Seat::P0;
    let slot = active_slot(seat);
    let mut st = ready_main_state(&spec, 3);
    spec.card_defs[0].has_rule_box = true;
    spec.card_defs[1].is_tera = true;
    let bench = move_def_deck_to_bench(&mut st, &spec, seat, CardDefId(1));
    for (filter, yes, no) in [
        (CardFilter::BasicEnergyOfElement(Element::Fire), 2, 4),
        (
            CardFilter::BasicCreatureOrBasicEnergyOfElement(Element::Fire),
            0,
            1,
        ),
        (CardFilter::RuleBoxCreature, 0, 1),
        (CardFilter::Tool, 5, 3),
        (CardFilter::Stadium, 3, 5),
        (CardFilter::HasTrait(1 << 27), 0, 1),
        (CardFilter::SameSpeciesAsSource, 0, 1),
    ] {
        assert!(spec.card_defs[yes].matches_filter_from(filter, Some(11)));
        assert!(!spec.card_defs[no].matches_filter_from(filter, Some(11)));
        let (tag, data) = crate::engine::encode_filter(filter);
        assert_eq!(crate::engine::decode_filter(tag, data), filter);
    }
    assert!(
        spec.card_defs[2].matches_filter(CardFilter::BasicCreatureOrBasicEnergyOfElement(
            Element::Fire
        ))
    );
    for (filter, yes, no) in [
        (BoardFilter::RuleBox, slot, bench),
        (BoardFilter::HasSpecies(12), bench, slot),
        (BoardFilter::HasTrait(1 << 27), slot, bench),
        (BoardFilter::Tera, bench, slot),
        (BoardFilter::BenchAndNonRuleBox, bench, slot),
        (BoardFilter::BenchOfElement(Element::Water), bench, slot),
    ] {
        assert!(st.slot_matches_board_filter(&spec, yes, filter));
        assert!(!st.slot_matches_board_filter(&spec, no, filter));
    }
    spec.programs[0].any_preconditions =
        vec![Condition::HostHasSpecialCondition, Condition::StadiumInPlay];
    assert!(!st.eval_program_preconditions(&spec, seat, Some(slot), None, ProgramId(0)));
    st.board[slot].special_conditions = COND_POISONED;
    assert!(st.eval_program_preconditions(&spec, seat, Some(slot), None, ProgramId(0)));
    spec.programs[0]
        .preconditions
        .push(Condition::BoardCountAtLeast {
            seat: RelSeat::Actor,
            filter: BoardFilter::RuleBox,
            min: 2,
        });
    assert!(!st.eval_program_preconditions(&spec, seat, Some(slot), None, ProgramId(0)));
    assert!(st.eval_condition(&spec, seat, Some(slot), 2, Condition::LastCountAtLeast(2)));
    assert!(st.eval_condition(&spec, seat, None, 0, Condition::OppActiveHasRuleBox));
    let stadium = take_from_deck(&mut st, &spec, seat, 3);
    st.play_stadium(&spec, seat, stadium);
    assert!(st.eval_condition(&spec, seat, None, 0, Condition::StadiumInPlay));
}

#[test]
fn counted_flips_resume_draw_heal_and_damage() {
    let spec = expansion_spec(vec![
        Instr::FlipCoinsUntilTails,
        Instr::DrawPerLastCount { per_card: 2 },
        Instr::HealActivePerLastCount { per_card: 10 },
        Instr::DealScaledDamage {
            base: 5,
            per_unit: 15,
            scale: DamageScale::LastCount,
            ignore_defender_effects: false,
        },
    ]);
    for heads in 0..=3 {
        let mut st = ready_main_state(&spec, 3);
        st.board[0].damage = 60;
        run_main_program(&mut st, &spec);
        for _ in 0..heads {
            st.apply_chance(&spec, 1).unwrap();
        }
        let mut copy = st.snapshot();
        st.apply_chance(&spec, 0).unwrap();
        copy.apply_chance(&spec, 0).unwrap();
        assert_eq!(
            st.canonical_hash(&spec, true),
            copy.canonical_hash(&spec, true)
        );
        assert_eq!(st.piles[hand_pile(Seat::P0)].len, 2 * heads);
        assert_eq!(st.board[0].damage, 60 - 10 * u16::from(heads));
        assert_eq!(
            st.board[active_slot(Seat::P1)].damage,
            5 + 15 * u16::from(heads)
        );
    }
}

#[test]
fn mode_destinations_top_deck_privacy_and_rest_disposition() {
    for dest in [
        TopDeckRest::Bottom,
        TopDeckRest::Discard,
        TopDeckRest::ShuffleIntoDeck,
    ] {
        let spec = expansion_spec(vec![
            Instr::ChooseMode {
                count: 2,
                jump_targets: [1, 3, 0],
                mode_conds: [None; 3],
            },
            Instr::SelfKoHost,
            Instr::Halt,
            Instr::TopDeckPick {
                look: 3,
                min: 1,
                max: 2,
                filter: CardFilter::Any,
                rest_dest: dest,
                reveal_public: false,
                dest: PickDest::ActorHand,
            },
        ]);
        let actor = Seat::P0;
        let mut st = ready_main_state(&spec, 3);
        run_main_program(&mut st, &spec);
        assert_eq!(st.legal_actions(&spec).len(), 2);
        st.apply_action(&spec, Action::ChooseCount { count: 1 })
            .unwrap();
        let opponent = actor.opponent();
        let copy = st.clone_with_permuted_hidden(&spec, opponent, 90);
        assert_eq!(
            st.player_view(&spec, opponent),
            copy.player_view(&spec, opponent)
        );
        assert!(!st.legal_actions(&spec).contains(&Action::Done));
        st.apply_action(
            &spec,
            Action::ChooseCardDef {
                def_id: CardDefId(2),
            },
        )
        .unwrap();
        st.apply_action(&spec, Action::Done).unwrap();
        if dest == TopDeckRest::ShuffleIntoDeck {
            st.apply_chance(&spec, 0).unwrap();
        }
        assert_eq!(st.piles[hand_pile(actor)].len, 1);
        assert_eq!(
            st.piles[discard_pile(actor)].len,
            if dest == TopDeckRest::Discard { 2 } else { 0 }
        );
        assert_eq!(st.piles[reveal_pile(actor)].len, 0);
        if dest == TopDeckRest::Bottom {
            let tail = CardId(st.piles[deck_pile(actor)].tail);
            assert_eq!(spec.def_id_of(tail), CardDefId(2));
            assert_eq!(st.cards[tail.0 as usize].reveal_mask, reveal_bit_for(actor));
        }
        st.verify_invariants().unwrap();
    }
}

#[test]
fn multi_attach_then_move_energy_chooses_source_card_and_recipient() {
    let spec = expansion_spec(vec![
        Instr::PickFromZone {
            zone_owner: RelSeat::Actor,
            src: PickZone::Deck,
            filter: CardFilter::BasicEnergyOfElement(Element::Fire),
            min: 2,
            max: 2,
            distinct_elements: false,
            dest: PickDest::AttachToChosenActorSlots,
            reveal_public: true,
        },
        Instr::MoveAttachedEnergy { basic_only: true },
        Instr::MoveOppActiveEnergyToBench,
    ]);
    let own = Seat::P0;
    let opp = Seat::P1;
    let mut st = ready_main_state(&spec, 3);
    let a = move_def_deck_to_bench(&mut st, &spec, own, CardDefId(1));
    let b = move_def_deck_to_bench(&mut st, &spec, opp, CardDefId(1));
    let energy = take_from_deck(&mut st, &spec, opp, 4);
    st.attach_card_to_slot(active_slot(opp), energy, Zone::AttachedEnergy);
    run_main_program(&mut st, &spec);
    for slot in [a, active_slot(own)] {
        st.apply_action(
            &spec,
            Action::ChooseCardDef {
                def_id: CardDefId(2),
            },
        )
        .unwrap();
        st.apply_action(&spec, Action::ChooseSlot { slot: slot as u8 })
            .unwrap();
    }
    st.apply_action(&spec, Action::ChooseSlot { slot: 0 })
        .unwrap();
    st.apply_action(
        &spec,
        Action::ChooseCardDef {
            def_id: CardDefId(2),
        },
    )
    .unwrap();
    st.apply_action(&spec, Action::ChooseSlot { slot: a as u8 })
        .unwrap();
    st.apply_action(
        &spec,
        Action::ChooseCardDef {
            def_id: CardDefId(4),
        },
    )
    .unwrap();
    st.apply_action(&spec, Action::ChooseSlot { slot: b as u8 })
        .unwrap();
    assert_eq!(st.attachments(a).count(), 2);
    assert_eq!(st.attachments(b).collect::<Vec<_>>(), vec![energy]);
    assert_eq!(st.attachments(0).count(), 0);
    st.verify_invariants().unwrap();
}

#[test]
fn stadium_activation_preconditions_reset_and_self_ko_prizes() {
    let mut spec = expansion_spec(vec![Instr::SelfKoHost]);
    let actor = Seat::P0;
    let mut st = ready_main_state(&spec, 3);
    let card = take_from_deck(&mut st, &spec, actor, 3);
    let mut ability = AbilityDef {
        is_self_ko: false,
        named_group_bit: None,
        unlimited_per_turn: false,
        requires_opp_ko_last_turn: false,
        effect: SimpleEffect::Draw { count: 1 },
        program: None,
    };
    spec.card_defs[3].stadium_ability = Some(ability);
    st.play_stadium(&spec, actor, card);
    let use_stadium = Action::USE_STADIUM_ABILITY;
    st.apply_action(&spec, use_stadium).unwrap();
    assert!(!st.legal_actions(&spec).contains(&use_stadium));
    st.apply_action(&spec, Action::EndTurn).unwrap();
    assert!(st.legal_actions(&spec).contains(&use_stadium));
    st.apply_action(&spec, Action::EndTurn).unwrap();
    assert!(st.legal_actions(&spec).contains(&use_stadium));
    ability.is_self_ko = true;
    ability.program = Some(ProgramId(0));
    spec.card_defs[0].ability = Some(ability);
    spec.card_defs[0].prize_value = 3;
    move_def_deck_to_bench(&mut st, &spec, actor, CardDefId(1));
    spec.card_defs[1].passive = PassiveEffect::LockSelfKoAbilities;
    let use_host = Action::UseAbility { slot: 0 };
    assert!(!st.legal_actions(&spec).contains(&use_host));
    spec.card_defs[1].passive = PassiveEffect::None;
    spec.card_defs[3].passive = PassiveEffect::LockAbilitiesByFilter {
        filter: BoardFilter::HasSpecies(11),
    };
    assert!(!st.legal_actions(&spec).contains(&use_host));
    st.discard_stadium(&spec);
    st.apply_action(&spec, use_host).unwrap();
    assert_eq!(st.piles[prize_pile(Seat::P1)].len, 0);
    assert_eq!(st.outcome(), Some(MatchOutcome::Winner(Seat::P1)));
    st.verify_invariants().unwrap();
}

#[test]
fn wildcard_units_pay_one_requirement_each_and_retreat_by_units() {
    use crate::spec::EnergyProvision;
    let mut spec = expansion_spec(vec![]);
    let seat = Seat::P0;
    let mut st = ready_main_state(&spec, 3);
    let energy = take_from_deck(&mut st, &spec, seat, 4);
    st.attach_card_to_slot(0, energy, Zone::AttachedEnergy);
    let bench = move_def_deck_to_bench(&mut st, &spec, seat, CardDefId(1));
    let attack = Action::Attack { attack_idx: 0 };
    let retreat = Action::Retreat {
        bench_slot: bench as u8,
    };
    spec.card_defs[0].attacks[0].as_mut().unwrap().cost =
        EnergyCost::dual(Element::Fire, 1, Element::Water, 1, 0);
    spec.card_defs[0].retreat_cost = 2;
    for (provision, stage, legal) in [
        (EnergyProvision::AnyElement(1), Stage::Basic, false),
        (EnergyProvision::AnyElement(2), Stage::Basic, true),
        (EnergyProvision::Stage2AnyDual, Stage::Basic, false),
        (EnergyProvision::Stage2AnyDual, Stage::Stage2, true),
    ] {
        spec.card_defs[4].energy_provision = provision;
        spec.card_defs[0].stage = Some(stage);
        assert_eq!(st.legal_actions(&spec).contains(&attack), legal);
        assert_eq!(st.legal_actions(&spec).contains(&retreat), legal);
        assert_eq!(
            st.eval_condition(
                &spec,
                seat,
                Some(0),
                0,
                Condition::HostHasEnergy(Element::Water)
            ),
            legal || provision == EnergyProvision::AnyElement(1)
        );
    }
    st.apply_action(&spec, retreat).unwrap();
    assert_eq!(st.piles[discard_pile(seat)].len, 1);
    st.verify_invariants().unwrap();
}

#[test]
fn shield_and_boost_damage_order_and_energy_reaction() {
    let mut spec = expansion_spec(vec![
        Instr::AddTurnDamageBoost {
            attacker_filter: BoardFilter::Basic,
            defender_filter: BoardFilter::HasElement(Element::Water),
            amount: 15,
        },
        Instr::DealScaledDamage {
            base: 10,
            per_unit: 5,
            scale: DamageScale::BoardCount(RelSeat::Actor, BoardFilter::Any),
            ignore_defender_effects: false,
        },
        Instr::DealScaledDamage {
            base: 10,
            per_unit: 5,
            scale: DamageScale::ZoneCount(
                RelSeat::Actor,
                PickZone::Discard,
                CardFilter::BasicEnergy,
            ),
            ignore_defender_effects: true,
        },
    ]);
    let a = Seat::P0;
    let b = Seat::P1;
    let mut st = ready_main_state(&spec, 3);
    let bench = move_def_deck_to_bench(&mut st, &spec, b, CardDefId(1));
    st.swap_active_with_bench(b, bench);
    let target = active_slot(b);
    let energy = take_from_deck(&mut st, &spec, b, 4);
    st.attach_card_to_slot(target, energy, Zone::AttachedEnergy);
    let tool = take_from_deck(&mut st, &spec, a, 5);
    st.attach_card_to_slot(0, tool, Zone::AttachedTool);
    move_def_deck_to_discard(&mut st, &spec, a, CardDefId(2));
    spec.card_defs[0].has_rule_box = true;
    spec.card_defs[0].passive = PassiveEffect::WeaknessOverrideTo {
        target_element: Element::Water,
        new_weakness: Element::Fire,
    };
    spec.card_defs[1].passive = PassiveEffect::PreventDamageFromOppRuleBox;
    spec.card_defs[5].passive = PassiveEffect::ActiveDamageBoostWhileCondition {
        cond: Condition::HostHasSpecialCondition,
        amount: 10,
    };
    st.board[0].special_conditions = COND_POISONED;
    spec.programs.push(CompiledProgram::from_instrs(
        vec![],
        vec![
            Instr::PlaceCountersOnSeatActive {
                seat: RelSeat::Opponent,
                counters: 2,
            },
            Instr::Halt,
        ],
    ));
    spec.card_defs[4].trigger = Some(TriggerDef {
        kind: TriggerKind::OnActiveDamagedByOppAttack,
        optional: false,
        named_group_bit: None,
        program: ProgramId(1),
    });
    run_main_program(&mut st, &spec);
    assert_eq!(st.board[target].damage, 80);
    assert_eq!(st.board[0].damage, 20);
    spec.card_defs[1].passive = PassiveEffect::PreventDamageFromOppWithAbility;
    st.apply_active_attack_damage(&spec, a, 10);
    assert_eq!(st.board[target].damage, 80);
    spec.card_defs[0].passive = PassiveEffect::None;
    st.apply_active_attack_damage(&spec, a, 10);
    assert_eq!(st.board[target].damage, 115);
    st.verify_invariants().unwrap();
}

#[test]
fn attached_hp_retreat_and_stadium_condition_continuous_effects() {
    let mut spec = expansion_spec(vec![]);
    let seat = Seat::P0;
    let mut st = ready_main_state(&spec, 3);
    let tool = take_from_deck(&mut st, &spec, seat, 5);
    let energy = take_from_deck(&mut st, &spec, seat, 4);
    let stadium = take_from_deck(&mut st, &spec, seat, 3);
    spec.card_defs[5].passive = PassiveEffect::MaxHpBonus { amount: 80 };
    spec.card_defs[4].passive = PassiveEffect::MaxHpBonusIfElement {
        element: Element::Fire,
        amount: 20,
    };
    st.attach_card_to_slot(0, tool, Zone::AttachedTool);
    st.attach_card_to_slot(0, energy, Zone::AttachedEnergy);
    assert_eq!(st.effective_hp(&spec, 0), 300);
    spec.card_defs[3].passive = PassiveEffect::DisableAllToolsStadium;
    st.play_stadium(&spec, seat, stadium);
    assert_eq!(st.effective_hp(&spec, 0), 220);
    spec.card_defs[0].stage = Some(Stage::Stage2);
    spec.card_defs[3].passive = PassiveEffect::Stage2HpModifierStadium { delta: -30 };
    assert_eq!(st.effective_hp(&spec, 0), 270);
    spec.card_defs[3].passive = PassiveEffect::ZeroRetreatForBoardFilter {
        filter: BoardFilter::Stage2,
        both_players: true,
    };
    assert_eq!(st.effective_retreat_cost(&spec, 0), 0);
    assert_eq!(st.effective_retreat_cost(&spec, active_slot(Seat::P1)), 0);
    spec.card_defs[3].passive = PassiveEffect::ZeroRetreatForBoardFilter {
        filter: BoardFilter::Stage2,
        both_players: false,
    };
    assert_eq!(st.effective_retreat_cost(&spec, active_slot(Seat::P1)), 1);
    st.discard_stadium(&spec);
    let cid = st.pop_pile_front(discard_pile(seat)).unwrap();
    st.push_pile_back(hand_pile(seat), cid, Zone::Hand, reveal_bit_for(seat));
    spec.card_defs[3].passive = PassiveEffect::ClearAndPreventConditionsWithEnergyStadium;
    st.board[0].special_conditions = COND_CONFUSED;
    st.apply_action(
        &spec,
        Action::PlayTrainer {
            def_id: CardDefId(3),
        },
    )
    .unwrap();
    assert_eq!(st.board[0].special_conditions, 0);
    st.apply_special_condition(&spec, 0, COND_POISONED);
    st.apply_special_condition(&spec, active_slot(Seat::P1), COND_POISONED);
    assert_eq!(st.board[0].special_conditions, 0);
    assert_eq!(
        st.board[active_slot(Seat::P1)].special_conditions,
        COND_POISONED
    );
}

#[test]
fn expanded_bench_contracts_by_owner_choice_and_preserves_attachments() {
    let mut spec = expansion_spec(vec![Instr::DiscardStadium]);
    spec.format.bench_limit = 1;
    spec.card_defs[0].is_tera = true;
    spec.card_defs[3].passive = PassiveEffect::ExpandedBenchIfTeraInPlay { limit: 8 };
    let seat = Seat::P0;
    let mut st = ready_main_state(&spec, 3);
    let other = seat.opponent();
    let card = take_from_deck(&mut st, &spec, other, 3);
    st.play_stadium(&spec, other, card);
    st.advance(&spec);
    assert_eq!(st.header.bench_limit, [8, 8]);
    let first = move_def_deck_to_bench(&mut st, &spec, seat, CardDefId(1));
    let second = move_def_deck_to_bench(&mut st, &spec, seat, CardDefId(1));
    let rival_bench = move_def_deck_to_bench(&mut st, &spec, other, CardDefId(1));
    move_def_deck_to_bench(&mut st, &spec, other, CardDefId(1));
    let energy = take_from_deck(&mut st, &spec, seat, 4);
    st.attach_card_to_slot(second, energy, Zone::AttachedEnergy);
    run_main_program(&mut st, &spec);
    st.advance(&spec);
    assert_eq!(st.header.prompt_kind, PromptKind::DiscardExcessBench as u8);
    assert_eq!(st.chooser(), other);
    st.apply_action(
        &spec,
        Action::ChooseSlot {
            slot: rival_bench as u8,
        },
    )
    .unwrap();
    assert_eq!(st.chooser(), seat);
    st.apply_action(&spec, Action::ChooseSlot { slot: first as u8 })
        .unwrap();
    assert_eq!(st.header.bench_limit, [1, 1]);
    assert_eq!(st.attachments(first).next(), Some(energy));
    assert_eq!(st.piles[discard_pile(seat)].len, 1);
    st.verify_invariants().unwrap();
}

#[test]
fn same_turn_evolution_then_devolution_preserves_damage_and_energy() {
    let mut spec = expansion_spec(vec![Instr::DevolveOwnSlot {
        element: Some(Element::Fire),
    }]);
    let actor = Seat::P0;
    spec.card_defs[3].passive = PassiveEffect::AllowSameTurnEvolution {
        element: Element::Fire,
    };
    let mut st = ready_main_state(&spec, 3);
    let stadium = take_from_deck(&mut st, &spec, actor, 3);
    st.play_stadium(&spec, actor, stadium);
    move_def_deck_to_hand(&mut st, &spec, actor, CardDefId(6));
    st.board[0].turn_entered = 3;
    let energy = take_from_deck(&mut st, &spec, actor, 4);
    st.attach_card_to_slot(0, energy, Zone::AttachedEnergy);
    st.board[0].damage = 30;
    let evolve = Action::Evolve {
        def_id: CardDefId(6),
        slot: 0,
    };
    spec.card_defs[6].element = Element::Water;
    assert!(!st.legal_actions(&spec).contains(&evolve));
    spec.card_defs[6].element = Element::Fire;
    st.apply_action(&spec, evolve).unwrap();
    run_main_program(&mut st, &spec);
    st.apply_action(&spec, Action::ChooseSlot { slot: 0 })
        .unwrap();
    assert_eq!(spec.def_id_of(CardId(st.board[0].root_card)), CardDefId(0));
    assert_eq!(st.board[0].damage, 30);
    assert_eq!(st.attachments(0).next(), Some(energy));
    assert_eq!(
        st.debug_pile_card_defs(&spec, hand_pile(actor)),
        vec![CardDefId(6)]
    );
    st.verify_invariants().unwrap();
}

#[test]
fn attack_damage_knockout_consumes_prize_reduction_once() {
    let mut spec = expansion_spec(vec![]);
    spec.card_defs[1].prize_value = 2;
    spec.card_defs[4].passive = PassiveEffect::ReducePrizeTakenByOneOncePerGame;
    let actor = Seat::P0;
    let opp = Seat::P1;
    let mut st = ready_main_state(&spec, 3);
    let benched = move_def_deck_to_bench(&mut st, &spec, opp, CardDefId(1));
    st.swap_active_with_bench(opp, benched);
    let energy = take_from_deck(&mut st, &spec, opp, 4);
    st.attach_card_to_slot(active_slot(opp), energy, Zone::AttachedEnergy);
    let mut no_damage = st.snapshot();
    no_damage.board[active_slot(opp)].damage = 180;
    no_damage.resolve_knockouts(&spec, KoWindow::Main, ResumeTag::AfterMainPromote);
    assert_eq!(no_damage.piles[prize_pile(actor)].len, 0);
    let mut spent = st.snapshot();
    spent.header.flags[opp as usize] |= crate::state::PRIZE_REDUCTION_USED;
    spent.apply_active_attack_damage(&spec, actor, 200);
    spent.resolve_knockouts(&spec, KoWindow::Attack, ResumeTag::AfterAttack);
    assert_eq!(spent.piles[prize_pile(actor)].len, 0);
    st.apply_active_attack_damage(&spec, actor, 200);
    st.resolve_knockouts(&spec, KoWindow::Attack, ResumeTag::AfterAttack);
    assert_eq!(st.piles[prize_pile(actor)].len, 1);
    assert_ne!(
        st.header.flags[opp as usize] & crate::state::PRIZE_REDUCTION_USED,
        0
    );
}

#[test]
fn locks_follow_the_host_and_gate_the_specific_attack_or_retreat() {
    let actor = Seat::P0;
    let opp = actor.opponent();
    for kind in [
        HostLockKind::CantAttack,
        HostLockKind::CantUseAttackSlot,
        HostLockKind::CantRetreatOppActive,
        HostLockKind::PreventDamageAndEffects,
    ] {
        let mut spec = expansion_spec(vec![Instr::ApplyHostLock {
            kind,
            turns_ahead: 3,
        }]);
        let mut st = ready_main_state(&spec, 3);
        spec.card_defs[0].attacks[1] = spec.card_defs[0].attacks[0];
        spec.card_defs[0].attacks[1].as_mut().unwrap().program = Some(ProgramId(0));
        spec.card_defs[0].retreat_cost = 0;
        let bench = move_def_deck_to_bench(&mut st, &spec, opp, CardDefId(1));
        st.apply_action(&spec, Action::Attack { attack_idx: 1 })
            .unwrap();
        assert_eq!(st.active_seat(), opp);
        if kind == HostLockKind::PreventDamageAndEffects {
            assert!(st.attack_effect_shield(&spec, 0));
            st.apply_active_attack_damage(&spec, opp, 20);
            assert_eq!(st.board[0].damage, 0);
        }
        if kind == HostLockKind::CantRetreatOppActive {
            assert!(!st.legal_actions(&spec).contains(&Action::Retreat {
                bench_slot: bench as u8
            }));
            st.swap_active_with_bench(opp, bench);
            assert!(!st.has_lasting_effect(
                EffectKind::CantRetreat,
                opp,
                st.board[active_slot(opp)].incarnation
            ));
        }
        st.apply_action(&spec, Action::EndTurn).unwrap();
        assert_eq!(
            st.legal_actions(&spec)
                .contains(&Action::Attack { attack_idx: 1 }),
            !matches!(
                kind,
                HostLockKind::CantAttack | HostLockKind::CantUseAttackSlot
            )
        );
        assert_eq!(
            st.legal_actions(&spec)
                .contains(&Action::Attack { attack_idx: 0 }),
            kind != HostLockKind::CantAttack
        );
        st.apply_action(&spec, Action::EndTurn).unwrap();
        assert_eq!(st.header.effect_len, 0);
    }
}

#[test]
fn attack_counter_shields_do_not_block_damage_or_friendly_effects() {
    let actor = Seat::P0;
    let opp = actor.opponent();
    let mut spec = expansion_spec(vec![
        Instr::PlaceCountersOnChosenOppSlot { counters: 4 },
        Instr::PlaceCountersOnSeatActive {
            seat: RelSeat::Opponent,
            counters: 2,
        },
        Instr::DealActiveDamage { base: 10 },
    ]);
    spec.card_defs[0].attacks[0].as_mut().unwrap().program = Some(ProgramId(0));
    spec.card_defs[4].passive = PassiveEffect::PreventOppAttackEffects;
    spec.card_defs[3].passive = PassiveEffect::PreventBenchCountersStadium;
    let mut st = ready_main_state(&spec, 3);
    let bench = move_def_deck_to_bench(&mut st, &spec, opp, CardDefId(1));
    let energy = take_from_deck(&mut st, &spec, opp, 4);
    st.attach_card_to_slot(active_slot(opp), energy, Zone::AttachedEnergy);
    let stadium = take_from_deck(&mut st, &spec, actor, 3);
    st.play_stadium(&spec, actor, stadium);
    st.apply_action(&spec, Action::Attack { attack_idx: 0 })
        .unwrap();
    st.apply_action(&spec, Action::ChooseSlot { slot: bench as u8 })
        .unwrap();
    assert_eq!(st.board[bench].damage, 0);
    assert_eq!(st.board[active_slot(opp)].damage, 10);
    st.discard_stadium(&spec);
    run_main_program(&mut st, &spec);
    st.apply_action(&spec, Action::ChooseSlot { slot: bench as u8 })
        .unwrap();
    assert_eq!(st.board[bench].damage, 40);
    assert_eq!(st.board[active_slot(opp)].damage, 40);
}

#[test]
fn counter_movement_blocked_from_either_side() {
    let mut spec = expansion_spec(vec![Instr::MoveDamageCounters { max_counters: 3 }]);
    spec.card_defs[1].passive = PassiveEffect::BlockDamageCounterMovement;
    for seat in [Seat::P0, Seat::P1] {
        let mut st = ready_main_state(&spec, 3);
        let _ = move_def_deck_to_bench(&mut st, &spec, seat, CardDefId(1));
        st.board[0].damage = 30;
        run_main_program(&mut st, &spec);
        assert_eq!(st.phase(), Phase::Main);
        assert_eq!(st.board[0].damage, 30);
        assert_eq!(st.board[active_slot(Seat::P1)].damage, 0);
    }
}

#[test]
fn filtered_attachment_offers_only_matching_slots_and_keeps_held_energy_private() {
    let spec = expansion_spec(vec![Instr::PickFromZone {
        zone_owner: RelSeat::Actor,
        src: PickZone::Deck,
        filter: CardFilter::BasicEnergy,
        min: 1,
        max: 1,
        distinct_elements: false,
        dest: PickDest::AttachToMatchingActorSlots(BoardFilter::BenchOfElement(Element::Water)),
        reveal_public: false,
    }]);
    let seat = Seat::P0;
    let mut st = ready_main_state(&spec, 3);
    let bench = move_def_deck_to_bench(&mut st, &spec, seat, CardDefId(1));
    run_main_program(&mut st, &spec);
    st.apply_action(
        &spec,
        Action::ChooseCardDef {
            def_id: CardDefId(2),
        },
    )
    .unwrap();
    assert_eq!(
        st.legal_actions(&spec).as_slice(),
        &[Action::ChooseSlot { slot: bench as u8 }]
    );
    let view = st.player_view(&spec, Seat::P1);
    for seed in 0..20 {
        let mut copy = st.clone_with_permuted_hidden(&spec, Seat::P1, seed);
        assert_eq!(view, copy.player_view(&spec, Seat::P1));
        copy.apply_action(&spec, Action::ChooseSlot { slot: bench as u8 })
            .unwrap();
        copy.verify_invariants().unwrap();
    }
}

#[test]
fn raw_program_admission_validates_mode_paths_and_private_reads() {
    let baseline = expansion_spec(vec![]);
    let deck = [CardDefId(0); 14];
    let admit = |p| {
        MatchSpec::with_programs(
            baseline.format,
            baseline.card_defs.clone(),
            vec![p],
            &deck,
            &deck,
        )
    };
    for target in [0, 7] {
        assert!(
            admit(CompiledProgram::from_instrs(
                vec![],
                vec![
                    Instr::ChooseMode {
                        count: 3,
                        jump_targets: [1, 1, target],
                        mode_conds: [None; 3],
                    },
                    Instr::Halt
                ]
            ))
            .is_err()
        );
    }
    assert!(
        admit(CompiledProgram::from_instrs(
            vec![],
            vec![
                Instr::ChooseMode {
                    count: 2,
                    jump_targets: [1, 3, 0],
                    mode_conds: [None; 3],
                },
                Instr::RevealOppHand { active: true },
                Instr::Jump { target_pc: 4 },
                Instr::Noop,
                Instr::Halt,
            ]
        ))
        .is_err()
    );
    let mut p = CompiledProgram::from_instrs(vec![], vec![Instr::Halt]);
    p.any_preconditions = vec![Condition::HasZoneMatching {
        seat: RelSeat::Opponent,
        zone: PickZone::Hand,
        filter: CardFilter::AnyEnergy,
        min: 1,
    }];
    assert!(admit(p).is_err());
    assert!(
        admit(CompiledProgram::from_instrs(
            vec![],
            vec![
                Instr::DealScaledDamage {
                    base: 0,
                    per_unit: 1,
                    scale: DamageScale::ZoneCount(
                        RelSeat::Opponent,
                        PickZone::Deck,
                        CardFilter::AnyEnergy
                    ),
                    ignore_defender_effects: false
                },
                Instr::Halt
            ]
        ))
        .is_err()
    );
    assert!(
        admit(CompiledProgram::from_instrs(
            vec![],
            vec![
                Instr::TopDeckPick {
                    look: 2,
                    min: 2,
                    max: 1,
                    filter: CardFilter::Any,
                    rest_dest: TopDeckRest::Bottom,
                    reveal_public: false,
                    dest: PickDest::ActorHand,
                },
                Instr::Halt
            ]
        ))
        .is_err()
    );
}

#[test]
fn same_species_predicate_uses_the_program_source() {
    let cond = Condition::HasZoneMatching {
        seat: RelSeat::Actor,
        zone: PickZone::Deck,
        filter: CardFilter::SameSpeciesAsSource,
        min: 1,
    };
    let mut spec = expansion_spec(vec![
        Instr::JumpIf { cond, target_pc: 2 },
        Instr::Halt,
        Instr::Draw {
            seat: RelSeat::Actor,
            count: 1,
        },
    ]);
    let actor = Seat::P0;
    let mut st = ready_main_state(&spec, 3);
    spec.programs[0].any_preconditions = vec![cond];
    spec.card_defs[3].stadium_ability = Some(AbilityDef {
        program: Some(ProgramId(0)),
        ..AbilityDef::new(SimpleEffect::Draw { count: 1 })
    });
    let stadium = take_from_deck(&mut st, &spec, actor, 3);
    st.play_stadium(&spec, actor, stadium);
    assert!(
        !st.legal_actions(&spec)
            .contains(&Action::USE_STADIUM_ABILITY)
    );
    spec.card_defs[5].species_id = spec.card_defs[3].species_id;
    assert!(
        st.legal_actions(&spec)
            .contains(&Action::USE_STADIUM_ABILITY)
    );
    st.apply_action(&spec, Action::USE_STADIUM_ABILITY).unwrap();
    assert_eq!(st.piles[hand_pile(actor)].len, 1);
}

#[test]
fn match_state_layout_preserved_with_vm() {
    assert_eq!(size_of::<Header64>(), 64);
    assert_eq!(size_of::<Pile4>(), 4);
    assert_eq!(size_of::<InPlay16>(), 16);
    assert_eq!(size_of::<Frame32>(), 32);
    assert_eq!(align_of::<MatchState>(), 64);
    assert_eq!(size_of::<MatchState>(), 2_816);
}

#[test]
fn pick_from_zone_distinct_elements_split_hand_and_attach_plus_resume_parity() {
    // Program 0: Pick up to 2 Basic Energy of distinct elements from Deck -> SplitHandAndAttach, ShuffleDeck.
    let prog0 = CompiledProgram::from_instrs(
        vec![Condition::DeckNonEmpty(RelSeat::Actor)],
        vec![
            Instr::PickFromZone {
                zone_owner: RelSeat::Actor,
                src: PickZone::Deck,
                filter: CardFilter::BasicEnergy,
                min: 0,
                max: 2,
                distinct_elements: true,
                dest: PickDest::SplitHandAndAttach,
                reveal_public: true,
            },
            Instr::ShuffleDeck {
                seat: RelSeat::Actor,
            },
            Instr::Halt,
        ],
    );

    let basic = base_creature(0, 1, Stage::Basic, Element::Fire, 70);
    let e_fire = CardDef::basic_energy(CardDefId(1), 10, Element::Fire);
    let e_water = CardDef::basic_energy(CardDefId(2), 11, Element::Water);
    let split_supp = trainer_card(3, 20, TrainerKind::Supporter, Some(ProgramId(0)));

    let defs = vec![basic, e_fire, e_water, split_supp];
    let deck = [
        CardDefId(0), // active
        CardDefId(0), // prize
        CardDefId(0), // prize
        CardDefId(3), // supporter
        CardDefId(1), // fire energy
        CardDefId(1), // duplicate fire energy
        CardDefId(2), // water energy
        CardDefId(0),
        CardDefId(0),
        CardDefId(0),
        CardDefId(0),
        CardDefId(0),
        CardDefId(0),
        CardDefId(0),
    ];
    let spec = MatchSpec::with_programs(test_format(), defs, vec![prog0], &deck, &deck)
        .expect("valid spec");
    let mut st = ready_main_state(&spec, 3);
    move_def_deck_to_hand(&mut st, &spec, Seat::P0, CardDefId(3));
    let bench_s = move_def_deck_to_bench(&mut st, &spec, Seat::P0, CardDefId(0));

    // Play supporter -> suspends at VmChooseCardDef with own deck revealed to P0!
    let step = st
        .apply_action(&spec, Action::PlayTrainer { def_id: CardDefId(3) })
        .expect("play supporter");
    assert_eq!(step, StepOutcome::Decision { chooser: Seat::P0 });
    st.verify_invariants().unwrap();

    let p0_view = st.player_view(&spec, Seat::P0);
    assert!(!p0_view.own_revealed.is_empty());
    assert!(p0_view.legal_actions.contains(&Action::ChooseCardDef { def_id: CardDefId(1) }));
    assert!(p0_view.legal_actions.contains(&Action::ChooseCardDef { def_id: CardDefId(2) }));
    assert!(p0_view.legal_actions.contains(&Action::Done));

    // Clone/resume parity at mid-program suspension point!
    let mut cloned = st.snapshot();

    // Pick #1: Fire energy -> goes to Hand.
    for s in [&mut st, &mut cloned] {
        let out = s
            .apply_action(&spec, Action::ChooseCardDef { def_id: CardDefId(1) })
            .expect("pick fire");
        assert_eq!(out, StepOutcome::Decision { chooser: Seat::P0 });
        for seed in 0..16 {
            let world = s.clone_with_permuted_hidden(&spec, Seat::P1, seed);
            assert_eq!(
                world.player_view(&spec, Seat::P1).opp_revealed_hand,
                [CardDefId(1)]
            );
        }
        // Distinct elements: Fire is now excluded even though another Fire copy is in deck!
        let legal = s.legal_actions(&spec);
        assert!(!legal.contains(&Action::ChooseCardDef { def_id: CardDefId(1) }));
        assert!(legal.contains(&Action::ChooseCardDef { def_id: CardDefId(2) }));
        assert!(legal.contains(&Action::Done));
        // Pick #2: Water energy -> prompts for board slot to attach to!
        let out2 = s
            .apply_action(&spec, Action::ChooseCardDef { def_id: CardDefId(2) })
            .expect("pick water");
        assert_eq!(out2, StepOutcome::Decision { chooser: Seat::P0 });
        s.verify_invariants().unwrap();
        let slot_legal = s.legal_actions(&spec);
        assert!(slot_legal.contains(&Action::ChooseSlot {
            slot: active_slot(Seat::P0) as u8
        }));
        assert!(slot_legal.contains(&Action::ChooseSlot {
            slot: bench_s as u8
        }));
        // Attach to bench slot -> suspends at ShuffleDeck chance node!
        let out3 = s
            .apply_action(
                &spec,
                Action::ChooseSlot {
                    slot: bench_s as u8,
                },
            )
            .expect("attach to bench");
        assert!(matches!(
            out3,
            StepOutcome::Chance {
                spec: ChanceSpec::MacroShuffle { seat: Seat::P0, .. },
                outcomes: 1
            }
        ));
        let (_, out4) = s.sample_chance(&spec).expect("shuffle");
        assert_eq!(out4, StepOutcome::Decision { chooser: Seat::P0 });
        assert_eq!(s.phase(), Phase::Main);
        s.verify_invariants().unwrap();
    }

    // Exact clone/resume parity!
    assert_eq!(st, cloned);
    assert_eq!(st.canonical_hash(&spec, true), cloned.canonical_hash(&spec, true));
    // Fire in hand, Water attached to bench_s, 2 SearchReveal public events!
    let v = st.player_view(&spec, Seat::P0);
    assert!(v.own_hand.contains(&CardDefId(1)));
    assert_eq!(
        v.board[bench_s].as_ref().unwrap().attached_energy,
        vec![CardDefId(2)]
    );
    assert_eq!(v.public_events.len(), 2);
}

#[test]
fn pick_from_zone_discard_exact_min_clamping_and_attach_to_selected_slot() {
    // Program 0: Recover exact 5 creatures from Discard into Deck (clamped to available 3!), then ShuffleDeck.
    let prog_recover = CompiledProgram::from_instrs(
        vec![Condition::HasZoneMatching {
            seat: RelSeat::Actor,
            zone: PickZone::Discard,
            filter: CardFilter::AnyCreature,
            min: 1,
        }],
        vec![
            Instr::PickFromZone {
                zone_owner: RelSeat::Actor,
                src: PickZone::Discard,
                filter: CardFilter::AnyCreature,
                min: 5,
                max: 5,
                distinct_elements: false,
                dest: PickDest::ActorDeck,
                reveal_public: false,
            },
            Instr::ShuffleDeck {
                seat: RelSeat::Actor,
            },
            Instr::Halt,
        ],
    );
    // Program 1: Choose own board slot -> attach 1 BasicEnergy from Discard to selected_slot.
    let prog_attach = CompiledProgram::from_instrs(
        vec![Condition::HasZoneMatching {
            seat: RelSeat::Actor,
            zone: PickZone::Discard,
            filter: CardFilter::BasicEnergy,
            min: 1,
        }],
        vec![
            Instr::ChooseBoardSlot {
                seat: RelSeat::Actor,
                filter: BoardFilter::Any,
            },
            Instr::PickFromZone {
                zone_owner: RelSeat::Actor,
                src: PickZone::Discard,
                filter: CardFilter::BasicEnergy,
                min: 1,
                max: 1,
                distinct_elements: false,
                dest: PickDest::AttachToSelectedSlot,
                reveal_public: false,
            },
            Instr::Halt,
        ],
    );

    let c_a = base_creature(0, 1, Stage::Basic, Element::Grass, 60);
    let c_b = base_creature(1, 2, Stage::Basic, Element::Fire, 60);
    let e_fire = CardDef::basic_energy(CardDefId(2), 10, Element::Fire);
    let item_rec = trainer_card(3, 20, TrainerKind::Item, Some(ProgramId(0)));
    let item_att = trainer_card(4, 21, TrainerKind::Item, Some(ProgramId(1)));

    let defs = vec![c_a, c_b, e_fire, item_rec, item_att];
    let deck = [
        CardDefId(0),
        CardDefId(0),
        CardDefId(0),
        CardDefId(3),
        CardDefId(4),
        CardDefId(0),
        CardDefId(1),
        CardDefId(1),
        CardDefId(2),
        CardDefId(2),
        CardDefId(0),
        CardDefId(0),
        CardDefId(0),
        CardDefId(0),
    ];
    let spec = MatchSpec::with_programs(
        test_format(),
        defs,
        vec![prog_recover, prog_attach],
        &deck,
        &deck,
    )
    .unwrap();
    let mut st = ready_main_state(&spec, 3);
    move_def_deck_to_hand(&mut st, &spec, Seat::P0, CardDefId(3));
    move_def_deck_to_hand(&mut st, &spec, Seat::P0, CardDefId(4));
    // Put exactly 3 creatures + 1 fire energy into P0 discard.
    move_def_deck_to_discard(&mut st, &spec, Seat::P0, CardDefId(0));
    move_def_deck_to_discard(&mut st, &spec, Seat::P0, CardDefId(1));
    move_def_deck_to_discard(&mut st, &spec, Seat::P0, CardDefId(1));
    move_def_deck_to_discard(&mut st, &spec, Seat::P0, CardDefId(2));

    let deck_before = st.piles[deck_pile(Seat::P0)].len;
    // Play recovery item: min=5 clamped to 3 available -> Done NOT allowed until all 3 picked!
    st.apply_action(&spec, Action::PlayTrainer { def_id: CardDefId(3) })
        .unwrap();
    for pick_def in [CardDefId(0), CardDefId(1), CardDefId(1)] {
        let legal = st.legal_actions(&spec);
        assert!(!legal.contains(&Action::Done));
        st.apply_action(&spec, Action::ChooseCardDef { def_id: pick_def })
            .unwrap();
    }
    // Automatically transitions to ShuffleDeck after the 3rd pick!
    assert_eq!(st.phase(), Phase::AwaitChance);
    st.sample_chance(&spec).unwrap();
    assert_eq!(st.phase(), Phase::Main);
    assert_eq!(st.piles[deck_pile(Seat::P0)].len, deck_before + 3);
    st.verify_invariants().unwrap();

    // Play attach-from-discard item: choose active slot -> pick fire energy -> attached!
    st.apply_action(&spec, Action::PlayTrainer { def_id: CardDefId(4) })
        .unwrap();
    st.apply_action(
        &spec,
        Action::ChooseSlot {
            slot: active_slot(Seat::P0) as u8,
        },
    )
    .unwrap();
    st.apply_action(&spec, Action::ChooseCardDef { def_id: CardDefId(2) })
        .unwrap();
    assert_eq!(st.phase(), Phase::Main);
    assert_eq!(
        st.attached_energy_pool(&spec, active_slot(Seat::P0))[Element::Fire as usize],
        1
    );
    st.verify_invariants().unwrap();
}

#[test]
fn shuffle_hand_to_bottom_deck_preserves_top_and_sets_last_count() {
    // Program 0: ShuffleHandToBottomDeck(Actor); if LastCountPositive -> Draw(Actor, 2), else Halt.
    let prog = CompiledProgram::from_instrs(
        vec![],
        vec![
            Instr::ShuffleHandToBottomDeck {
                seat: RelSeat::Actor,
            },
            Instr::JumpIf {
                cond: Condition::LastCountPositive,
                target_pc: 3,
            },
            Instr::Halt,
            Instr::Draw {
                seat: RelSeat::Actor,
                count: 2,
            },
            Instr::Halt,
        ],
    );

    let basic = base_creature(0, 1, Stage::Basic, Element::Water, 70);
    let e_water = CardDef::basic_energy(CardDefId(1), 10, Element::Water);
    let e_fire = CardDef::basic_energy(CardDefId(2), 11, Element::Fire);
    let item = trainer_card(3, 20, TrainerKind::Item, Some(ProgramId(0)));
    let defs = vec![basic, e_water, e_fire, item];
    let deck = [
        CardDefId(0),
        CardDefId(0),
        CardDefId(0),
        CardDefId(3),
        CardDefId(1),
        CardDefId(1),
        CardDefId(2),
        CardDefId(2),
        CardDefId(0),
        CardDefId(0),
        CardDefId(0),
        CardDefId(0),
        CardDefId(0),
        CardDefId(0),
    ];
    let spec = MatchSpec::with_programs(test_format(), defs, vec![prog], &deck, &deck).unwrap();
    let mut st = ready_main_state(&spec, 3);
    move_def_deck_to_hand(&mut st, &spec, Seat::P0, CardDefId(3));
    move_def_deck_to_hand(&mut st, &spec, Seat::P0, CardDefId(2));
    move_def_deck_to_hand(&mut st, &spec, Seat::P0, CardDefId(2));

    // Record top 2 cards currently on top of P0's deck (should be CardDefId(1), CardDefId(1)).
    let top2_before: Vec<CardDefId> = st
        .debug_pile_card_defs(&spec, deck_pile(Seat::P0))
        .into_iter()
        .take(2)
        .collect();
    assert_eq!(top2_before, vec![CardDefId(1), CardDefId(1)]);

    let out = st
        .apply_action(
            &spec,
            Action::PlayTrainer {
                def_id: CardDefId(3),
            },
        )
        .unwrap();
    assert_eq!(
        out,
        StepOutcome::Chance {
            spec: ChanceSpec::MacroShuffle {
                seat: Seat::P0,
                pile_len: 2,
            },
            outcomes: 1,
        }
    );
    st.verify_invariants().unwrap();
    let buffer = shuffle_buf_pile(Seat::P0);
    let original = [st.piles[buffer].head, st.piles[buffer].tail];
    let mut varied = false;
    for seed in 0..16 {
        let mut sample = st.clone_with_permuted_hidden(&spec, Seat::P1, seed);
        varied |= !original.contains(&sample.piles[buffer].head);
        assert_eq!(
            sample.player_view(&spec, Seat::P1),
            st.player_view(&spec, Seat::P1)
        );
        sample.sample_chance(&spec).unwrap();
        sample.verify_invariants().unwrap();
    }
    assert!(varied);
    st.sample_chance(&spec).unwrap();
    assert_eq!(st.phase(), Phase::Main);
    st.verify_invariants().unwrap();

    // Top 2 cards were drawn untouched, and the 2 Fire energies moved to the BOTTOM of deck!
    let hand_defs = st.player_view(&spec, Seat::P0).own_hand;
    assert_eq!(hand_defs, vec![CardDefId(1), CardDefId(1)]);
    let deck_after = st.debug_pile_card_defs(&spec, deck_pile(Seat::P0));
    assert_eq!(
        &deck_after[deck_after.len() - 2..],
        &[CardDefId(2), CardDefId(2)]
    );
}

#[test]
fn reveal_opp_hand_cleanup_and_noninterference() {
    // Program 0: RevealOppHand(true) -> PickFromZone(Opp, Hand, Item, 1..=1, ZoneOwnerDiscard) -> RevealOppHand(false) -> Halt.
    let prog = CompiledProgram::from_instrs(
        vec![],
        vec![
            Instr::RevealOppHand { active: true },
            Instr::PickFromZone {
                zone_owner: RelSeat::Opponent,
                src: PickZone::Hand,
                filter: CardFilter::Item,
                min: 1,
                max: 1,
                distinct_elements: false,
                dest: PickDest::ZoneOwnerDiscard,
                reveal_public: false,
            },
            Instr::RevealOppHand { active: false },
            Instr::Halt,
        ],
    );

    let basic = base_creature(0, 1, Stage::Basic, Element::Psychic, 70);
    let peek_item = trainer_card(1, 20, TrainerKind::Item, Some(ProgramId(0)));
    let target_item = trainer_card(2, 21, TrainerKind::Item, None);
    let energy = CardDef::basic_energy(CardDefId(3), 10, Element::Psychic);
    let defs = vec![basic, peek_item, target_item, energy];
    let deck = [
        CardDefId(0),
        CardDefId(0),
        CardDefId(0),
        CardDefId(1),
        CardDefId(2),
        CardDefId(3),
        CardDefId(3),
        CardDefId(0),
        CardDefId(0),
        CardDefId(0),
        CardDefId(0),
        CardDefId(0),
        CardDefId(0),
        CardDefId(0),
    ];
    let spec = MatchSpec::with_programs(test_format(), defs, vec![prog], &deck, &deck).unwrap();
    let mut st = ready_main_state(&spec, 3);
    move_def_deck_to_hand(&mut st, &spec, Seat::P0, CardDefId(1));
    move_def_deck_to_hand(&mut st, &spec, Seat::P1, CardDefId(3));

    let mut miss = st.snapshot();
    miss.apply_action(
        &spec,
        Action::PlayTrainer {
            def_id: CardDefId(1),
        },
    )
    .unwrap();
    let view = miss.player_view(&spec, Seat::P0);
    assert_eq!(view.prompt_kind, PromptKind::VmChooseCardDef);
    assert_eq!(view.opp_revealed_hand, vec![CardDefId(3)]);
    assert_eq!(view.legal_actions, vec![Action::Done]);
    miss.apply_action(&spec, Action::Done).unwrap();
    assert!(
        miss.player_view(&spec, Seat::P0)
            .opp_revealed_hand
            .is_empty()
    );

    move_def_deck_to_hand(&mut st, &spec, Seat::P1, CardDefId(2));
    // Before playing: P0 cannot see P1's hand.
    assert!(st.player_view(&spec, Seat::P0).opp_revealed_hand.is_empty());

    st.apply_action(
        &spec,
        Action::PlayTrainer {
            def_id: CardDefId(1),
        },
    )
    .unwrap();
    assert_eq!(st.phase(), Phase::AwaitPrompt);

    // During prompt: P1's hand is publicly revealed to P0!
    let v_mid = st.player_view(&spec, Seat::P0);
    assert_eq!(v_mid.opp_revealed_hand, vec![CardDefId(2), CardDefId(3)]);
    assert!(!v_mid.legal_actions.contains(&Action::Done));
    // Noninterference holds even while opponent hand is revealed: permuting hidden zones keeps P0's view identical!
    let perm_mid = st.clone_with_permuted_hidden(&spec, Seat::P0, 99);
    assert_eq!(perm_mid.player_view(&spec, Seat::P0), v_mid);

    // Discard P1's target_item -> RevealOppHand(false) runs!
    st.apply_action(
        &spec,
        Action::ChooseCardDef {
            def_id: CardDefId(2),
        },
    )
    .unwrap();
    assert_eq!(st.phase(), Phase::Main);
    st.verify_invariants().unwrap();

    // After program finishes: P1's remaining hand is hidden again, P1 keeps own reveal bit, target_item in P1 discard!
    let v_after_p0 = st.player_view(&spec, Seat::P0);
    assert!(v_after_p0.opp_revealed_hand.is_empty());
    assert_eq!(v_after_p0.opp_discard, vec![CardDefId(2)]);
    assert_eq!(st.player_view(&spec, Seat::P1).own_hand, vec![CardDefId(3)]);
    // Noninterference after cleanup: permuting hidden zones preserves P0's view!
    let perm_after = st.clone_with_permuted_hidden(&spec, Seat::P0, 123);
    assert_eq!(perm_after.player_view(&spec, Seat::P0), v_after_p0);
}

#[test]
fn move_damage_counters_respects_prevent_bench_counters_stadium() {
    let prog_move = CompiledProgram::from_instrs(
        vec![
            Condition::HostHasEnergy(Element::Darkness),
            Condition::HasBoardMatching {
                seat: RelSeat::Actor,
                filter: BoardFilter::Damaged,
            },
        ],
        vec![Instr::MoveDamageCounters { max_counters: 3 }, Instr::Halt],
    );

    let mut mover = base_creature(0, 1, Stage::Basic, Element::Psychic, 110);
    mover.ability = Some(AbilityDef {
        is_self_ko: false,
        named_group_bit: None,
        unlimited_per_turn: false,
        requires_opp_ko_last_turn: false,
        effect: SimpleEffect::Draw { count: 1 },
        program: Some(ProgramId(0)),
    });
    let e_dark = CardDef::basic_energy(CardDefId(1), 10, Element::Darkness);
    let mut shield_stad = trainer_card(2, 20, TrainerKind::Stadium, None);
    shield_stad.passive = PassiveEffect::PreventBenchCountersStadium;
    let defs = vec![mover, e_dark, shield_stad];
    let deck = [
        CardDefId(0),
        CardDefId(0),
        CardDefId(0),
        CardDefId(1),
        CardDefId(2),
        CardDefId(0),
        CardDefId(0),
        CardDefId(0),
        CardDefId(0),
        CardDefId(0),
        CardDefId(0),
        CardDefId(0),
        CardDefId(0),
        CardDefId(0),
    ];
    let spec =
        MatchSpec::with_programs(test_format(), defs, vec![prog_move], &deck, &deck).unwrap();
    let mut st = ready_main_state(&spec, 3);
    let p0_act = active_slot(Seat::P0);
    let p1_act = active_slot(Seat::P1);
    let p1_bench = move_def_deck_to_bench(&mut st, &spec, Seat::P1, CardDefId(0));

    // Without Darkness energy, UseAbility is NOT legal.
    st.board[p0_act].damage = 40;
    assert!(
        !st.legal_actions(&spec)
            .contains(&Action::UseAbility { slot: p0_act as u8 })
    );

    // Attach Darkness energy + put PreventBenchCountersStadium in play!
    move_def_deck_to_hand(&mut st, &spec, Seat::P0, CardDefId(1));
    move_def_deck_to_hand(&mut st, &spec, Seat::P0, CardDefId(2));
    st.apply_action(
        &spec,
        Action::AttachEnergy {
            def_id: CardDefId(1),
            slot: p0_act as u8,
        },
    )
    .unwrap();
    st.apply_action(
        &spec,
        Action::PlayTrainer {
            def_id: CardDefId(2),
        },
    )
    .unwrap();

    // Now UseAbility IS legal!
    st.apply_action(&spec, Action::UseAbility { slot: p0_act as u8 })
        .unwrap();
    // Stage 1: pick own damaged slot.
    st.apply_action(&spec, Action::ChooseSlot { slot: p0_act as u8 })
        .unwrap();
    // Protection applies when counters are placed, after the destination is chosen.
    let dst_legal = st.legal_actions(&spec);
    assert!(dst_legal.contains(&Action::ChooseSlot { slot: p1_act as u8 }));
    assert!(dst_legal.contains(&Action::ChooseSlot {
        slot: p1_bench as u8
    }));
    let mut protected = st.snapshot();
    protected
        .apply_action(
            &spec,
            Action::ChooseSlot {
                slot: p1_bench as u8,
            },
        )
        .unwrap();
    for viewer in [Seat::P0, Seat::P1] {
        assert_eq!(
            st.player_view(&spec, viewer).prompt_context,
            Some([2, p0_act as u8, NONE_U8])
        );
        let view = protected.player_view(&spec, viewer);
        assert_eq!(view.prompt_context, Some([3, p0_act as u8, p1_bench as u8]));
        let mut other = view.clone();
        other.prompt_context = Some([3, p0_act as u8, p1_act as u8]);
        assert_ne!(view.infoset_hash(), other.infoset_hash());
    }
    protected
        .apply_action(&spec, Action::ChooseCount { count: 3 })
        .unwrap();
    assert_eq!(protected.board[p0_act].damage, 10);
    assert_eq!(protected.board[p1_bench].damage, 0);
    assert_eq!(protected.player_view(&spec, Seat::P0).prompt_context, None);
    st.apply_action(&spec, Action::ChooseSlot { slot: p1_act as u8 })
        .unwrap();
    // Stage 3: choose count 1..=3 (min(max=3, src_counters=4)).
    let cnt_legal = st.legal_actions(&spec);
    assert_eq!(
        cnt_legal.as_slice(),
        &[
            Action::ChooseCount { count: 1 },
            Action::ChooseCount { count: 2 },
            Action::ChooseCount { count: 3 },
        ]
    );
    st.apply_action(&spec, Action::ChooseCount { count: 3 })
        .unwrap();
    assert_eq!(st.phase(), Phase::Main);
    assert_eq!(st.board[p0_act].damage, 10);
    assert_eq!(st.board[p1_act].damage, 30);
    st.verify_invariants().unwrap();
}

#[test]
fn evolution_skip_fires_optional_on_evolve_trigger_with_named_group_limit() {
    // Program 0: EvolutionSkipBasicToStage2
    let prog_skip = CompiledProgram::from_instrs(
        vec![Condition::CanEvolutionSkip],
        vec![Instr::EvolutionSkipBasicToStage2, Instr::Halt],
    );
    // Program 1: OnEvolveFromHand trigger draws 2 cards
    let prog_trig = CompiledProgram::from_instrs(
        vec![Condition::DeckNonEmpty(RelSeat::Actor)],
        vec![
            Instr::Draw {
                seat: RelSeat::Actor,
                count: 2,
            },
            Instr::Halt,
        ],
    );

    let basic = base_creature(0, 100, Stage::Basic, Element::Dragon, 70);
    let mut s1 = base_creature(1, 101, Stage::Stage1, Element::Dragon, 100);
    s1.evolves_from_species = Some(100);
    let mut s2 = base_creature(2, 102, Stage::Stage2, Element::Dragon, 320);
    s2.evolves_from_species = Some(101);
    s2.trigger = Some(TriggerDef {
        kind: TriggerKind::OnEvolveFromHand,
        optional: true,
        named_group_bit: Some(2),
        program: ProgramId(1),
    });
    let skip_item = trainer_card(3, 200, TrainerKind::Item, Some(ProgramId(0)));

    let defs = vec![basic, s1, s2, skip_item];
    let deck = [
        CardDefId(0),
        CardDefId(0),
        CardDefId(0),
        CardDefId(0),
        CardDefId(2),
        CardDefId(2),
        CardDefId(3),
        CardDefId(3),
        CardDefId(0),
        CardDefId(0),
        CardDefId(0),
        CardDefId(0),
        CardDefId(0),
        CardDefId(0),
    ];
    let spec = MatchSpec::with_programs(
        test_format(),
        defs,
        vec![prog_skip, prog_trig],
        &deck,
        &deck,
    )
    .unwrap();
    let mut st = ready_main_state(&spec, 3);
    let b_slot = move_def_deck_to_bench(&mut st, &spec, Seat::P0, CardDefId(0));
    // Set turn_entered to 1 so both active and bench are eligible to evolve on turn 3.
    st.board[active_slot(Seat::P0)].turn_entered = 1;
    st.board[b_slot].turn_entered = 1;

    move_def_deck_to_hand(&mut st, &spec, Seat::P0, CardDefId(2));
    move_def_deck_to_hand(&mut st, &spec, Seat::P0, CardDefId(2));
    move_def_deck_to_hand(&mut st, &spec, Seat::P0, CardDefId(3));
    move_def_deck_to_hand(&mut st, &spec, Seat::P0, CardDefId(3));

    let hand_before = st.piles[hand_pile(Seat::P0)].len;
    // Play skip item #1 -> choose Active -> choose Stage 2 -> prompts optional OnEvolveFromHand!
    st.apply_action(&spec, Action::PlayTrainer { def_id: CardDefId(3) })
        .unwrap();
    st.apply_action(
        &spec,
        Action::ChooseSlot {
            slot: active_slot(Seat::P0) as u8,
        },
    )
    .unwrap();
    st.apply_action(&spec, Action::ChooseCardDef { def_id: CardDefId(2) })
        .unwrap();
    assert_eq!(PromptKind::from_u8(st.header.prompt_kind), PromptKind::VmConfirmTrigger);
    assert_eq!(
        st.legal_actions(&spec).as_slice(),
        &[
            Action::ChooseCount { count: 0 },
            Action::ChooseCount { count: 1 }
        ]
    );
    // Accept trigger -> draws 2 cards!
    st.apply_action(&spec, Action::ChooseCount { count: 1 })
        .unwrap();
    assert_eq!(st.phase(), Phase::Main);
    assert_eq!(
        spec.def_id_of(CardId(st.board[active_slot(Seat::P0)].root_card)),
        CardDefId(2)
    );
    // Played 1 skip item (-1), evolved 1 Stage 2 (-1), drew 2 (+2) => net 0!
    assert_eq!(st.piles[hand_pile(Seat::P0)].len, hand_before);

    // Play skip item #2 on bench -> named_group_bit 2 already used this turn -> NO trigger prompt!
    st.apply_action(&spec, Action::PlayTrainer { def_id: CardDefId(3) })
        .unwrap();
    st.apply_action(&spec, Action::ChooseSlot { slot: b_slot as u8 })
        .unwrap();
    st.apply_action(&spec, Action::ChooseCardDef { def_id: CardDefId(2) })
        .unwrap();
    assert_eq!(st.phase(), Phase::Main);
    assert_eq!(
        spec.def_id_of(CardId(st.board[b_slot].root_card)),
        CardDefId(2)
    );
    st.verify_invariants().unwrap();
}

#[test]
fn bounce_or_shuffle_host_resets_incarnation_and_promotes_if_active() {
    let prog_bounce = CompiledProgram::from_instrs(
        vec![],
        vec![Instr::BounceOrShuffleHost { to_deck: false }, Instr::Halt],
    );

    let mut bouncer = base_creature(0, 1, Stage::Basic, Element::Colorless, 70);
    bouncer.ability = Some(AbilityDef {
        is_self_ko: false,
        named_group_bit: None,
        unlimited_per_turn: false,
        requires_opp_ko_last_turn: false,
        effect: SimpleEffect::Draw { count: 1 },
        program: Some(ProgramId(0)),
    });
    let e_c = CardDef::basic_energy(CardDefId(1), 10, Element::Colorless);
    let defs = vec![bouncer, e_c];
    let deck = [
        CardDefId(0),
        CardDefId(0),
        CardDefId(0),
        CardDefId(0),
        CardDefId(1),
        CardDefId(0),
        CardDefId(0),
        CardDefId(0),
        CardDefId(0),
        CardDefId(0),
        CardDefId(0),
        CardDefId(0),
        CardDefId(0),
        CardDefId(0),
    ];
    let spec =
        MatchSpec::with_programs(test_format(), defs, vec![prog_bounce], &deck, &deck).unwrap();
    let mut st = ready_main_state(&spec, 3);
    let p0_act = active_slot(Seat::P0);
    let b_slot = move_def_deck_to_bench(&mut st, &spec, Seat::P0, CardDefId(0));
    move_def_deck_to_hand(&mut st, &spec, Seat::P0, CardDefId(1));
    st.apply_action(
        &spec,
        Action::AttachEnergy {
            def_id: CardDefId(1),
            slot: p0_act as u8,
        },
    )
    .unwrap();

    let old_inc = st.board[p0_act].incarnation;
    // Bounce Active to Hand -> prompts PromoteBenched for bench creature!
    st.apply_action(&spec, Action::UseAbility { slot: p0_act as u8 })
        .unwrap();
    assert_eq!(PromptKind::from_u8(st.header.prompt_kind), PromptKind::PromoteBenched);
    st.apply_action(&spec, Action::ChooseSlot { slot: b_slot as u8 })
        .unwrap();
    assert_eq!(st.phase(), Phase::Main);
    // Both bounced creature + its attached energy are now in P0's hand!
    let hand = st.player_view(&spec, Seat::P0).own_hand;
    assert!(hand.contains(&CardDefId(0)));
    assert!(hand.contains(&CardDefId(1)));
    // Re-playing bounced creature onto Bench allocates a strictly newer incarnation!
    st.apply_action(&spec, Action::PlayBasicToBench { def_id: CardDefId(0) })
        .unwrap();
    assert!(st.board[b_slot].incarnation > old_inc);
    assert_eq!(st.board[b_slot].ability_used_mask, 0);
    st.verify_invariants().unwrap();
}

#[test]
fn continuous_ace_spec_lock_while_tool_attached() {
    let mut locker = base_creature(0, 1, Stage::Basic, Element::Metal, 100);
    locker.passive = PassiveEffect::LockOpponentAceSpecWhileToolAttached;
    let tool = trainer_card(1, 20, TrainerKind::Tool, None);
    let mut ace_item = trainer_card(2, 21, TrainerKind::Item, None);
    ace_item.is_ace_spec = true;
    let mut ace_energy = special_energy(3, 22, Element::Colorless);
    ace_energy.is_ace_spec = true;

    let defs = vec![locker, tool, ace_item, ace_energy];
    let deck = [
        CardDefId(0),
        CardDefId(0),
        CardDefId(0),
        CardDefId(1),
        CardDefId(2),
        CardDefId(3),
        CardDefId(0),
        CardDefId(0),
        CardDefId(0),
        CardDefId(0),
        CardDefId(0),
        CardDefId(0),
        CardDefId(0),
        CardDefId(0),
    ];
    let spec = MatchSpec::new(test_format(), defs, &deck, &deck).unwrap();
    let mut st = ready_main_state(&spec, 3);
    move_def_deck_to_hand(&mut st, &spec, Seat::P0, CardDefId(2));
    move_def_deck_to_hand(&mut st, &spec, Seat::P0, CardDefId(3));

    // P1 has locker Active WITHOUT Tool -> P0 is NOT ACE SPEC locked!
    assert!(!st.is_ace_spec_locked(&spec, Seat::P0));
    let legal_unlocked = st.legal_actions(&spec);
    assert!(legal_unlocked.contains(&Action::PlayTrainer { def_id: CardDefId(2) }));
    assert!(legal_unlocked.contains(&Action::AttachEnergy {
        def_id: CardDefId(3),
        slot: active_slot(Seat::P0) as u8,
    }));

    // Attach Tool to P1's locker -> P0 IS ACE SPEC locked (both Item AND Energy blocked)!
    let tool_cid = st
        .find_first_in_pile_by_def(&spec, deck_pile(Seat::P1), CardDefId(1))
        .unwrap();
    st.remove_from_pile(deck_pile(Seat::P1), tool_cid);
    st.attach_card_to_slot(active_slot(Seat::P1), tool_cid, Zone::AttachedTool);
    assert!(st.is_ace_spec_locked(&spec, Seat::P0));
    let legal_locked = st.legal_actions(&spec);
    assert!(!legal_locked.contains(&Action::PlayTrainer { def_id: CardDefId(2) }));
    assert!(!legal_locked.contains(&Action::AttachEnergy {
        def_id: CardDefId(3),
        slot: active_slot(Seat::P0) as u8,
    }));
    st.verify_invariants().unwrap();
}

#[test]
fn stadium_non_darkness_bench_trigger_deferred_during_multi_bench_search() {
    // Program 0: Stadium trigger places 2 damage counters on newly benched non-Darkness Basic.
    let prog_stad = CompiledProgram::from_instrs(
        vec![],
        vec![
            Instr::PlaceCountersOnSelectedSlot { counters: 2 },
            Instr::Halt,
        ],
    );
    // Program 1: Search Deck for up to 2 Basics onto Bench, then ShuffleDeck.
    let prog_bench_search = CompiledProgram::from_instrs(
        vec![
            Condition::DeckNonEmpty(RelSeat::Actor),
            Condition::HasBenchSpace(RelSeat::Actor),
        ],
        vec![
            Instr::PickFromZone {
                zone_owner: RelSeat::Actor,
                src: PickZone::Deck,
                filter: CardFilter::BasicCreature { max_hp: Some(70) },
                min: 0,
                max: 2,
                distinct_elements: false,
                dest: PickDest::ActorBench,
                reveal_public: false,
            },
            Instr::ShuffleDeck {
                seat: RelSeat::Actor,
            },
            Instr::Halt,
        ],
    );

    let fire_basic = base_creature(0, 1, Stage::Basic, Element::Fire, 70);
    let dark_basic = base_creature(1, 2, Stage::Basic, Element::Darkness, 70);
    let fragile_water = base_creature(2, 3, Stage::Basic, Element::Water, 20);
    let mut stad = trainer_card(3, 20, TrainerKind::Stadium, None);
    stad.trigger = Some(TriggerDef {
        kind: TriggerKind::OnBasicNonDarknessBenchedDuringTurn,
        optional: false,
        named_group_bit: None,
        program: ProgramId(0),
    });
    let search_item = trainer_card(4, 21, TrainerKind::Item, Some(ProgramId(1)));

    let defs = vec![fire_basic, dark_basic, fragile_water, stad, search_item];
    let deck = [
        CardDefId(0),
        CardDefId(0),
        CardDefId(0),
        CardDefId(3),
        CardDefId(4),
        CardDefId(0),
        CardDefId(2),
        CardDefId(1),
        CardDefId(0),
        CardDefId(0),
        CardDefId(0),
        CardDefId(0),
        CardDefId(0),
        CardDefId(0),
    ];
    let spec = MatchSpec::with_programs(
        test_format(),
        defs,
        vec![prog_stad, prog_bench_search],
        &deck,
        &deck,
    )
    .unwrap();
    let mut st = ready_main_state(&spec, 3);
    move_def_deck_to_hand(&mut st, &spec, Seat::P0, CardDefId(3));
    move_def_deck_to_hand(&mut st, &spec, Seat::P0, CardDefId(4));
    move_def_deck_to_hand(&mut st, &spec, Seat::P0, CardDefId(1));

    // Play Stadium first.
    st.apply_action(&spec, Action::PlayTrainer { def_id: CardDefId(3) })
        .unwrap();

    // Benching Darkness Basic from hand MUST NOT trigger Stadium!
    st.apply_action(&spec, Action::PlayBasicToBench { def_id: CardDefId(1) })
        .unwrap();
    let dark_slot = bench_slot(Seat::P0, 0);
    assert_eq!(st.board[dark_slot].damage, 0);

    // Play multi-bench search Item: pick Fire (70 HP) + fragile Water (20 HP)!
    st.apply_action(&spec, Action::PlayTrainer { def_id: CardDefId(4) })
        .unwrap();
    st.apply_action(&spec, Action::ChooseCardDef { def_id: CardDefId(0) })
        .unwrap();
    st.apply_action(&spec, Action::ChooseCardDef { def_id: CardDefId(2) })
        .unwrap();

    // While suspended at ShuffleDeck, Stadium triggers are DEFERRED (both newly benched slots still have 0 damage)!
    let fire_slot = bench_slot(Seat::P0, 1);
    let water_slot = bench_slot(Seat::P0, 2);
    assert_eq!(st.phase(), Phase::AwaitChance);
    assert_eq!(st.board[fire_slot].damage, 0);
    assert_eq!(st.board[water_slot].damage, 0);
    assert_eq!(st.deferred_trigger_len(), 2);

    // Resolve ShuffleDeck -> Item finishes -> BOTH Stadium triggers fire -> fragile Water (20 HP) is KO'd by KO checkpoint!
    let p1_prizes_before = st.piles[prize_pile(Seat::P1)].len;
    st.sample_chance(&spec).unwrap();
    assert_eq!(st.phase(), Phase::Main);
    assert_eq!(st.board[fire_slot].damage, 20);
    assert!(!st.board[water_slot].is_occupied());
    assert_eq!(st.piles[prize_pile(Seat::P1)].len, p1_prizes_before - 1);
    st.verify_invariants().unwrap();
}

#[test]
fn on_active_damaged_by_opp_attack_fires_even_on_ko() {
    // Program 0: Tool trigger draws 2 cards for defending player.
    let prog_tool = CompiledProgram::from_instrs(
        vec![],
        vec![
            Instr::Draw {
                seat: RelSeat::Actor,
                count: 2,
            },
            Instr::Halt,
        ],
    );
    // Program 1: VM attack dealing 60 active damage (lethal to 50 HP defender!).
    let prog_atk =
        CompiledProgram::from_instrs(vec![], vec![Instr::DealActiveDamage { base: 60 }, Instr::Halt]);

    let mut fighter = base_creature(0, 1, Stage::Basic, Element::Fighting, 50);
    fighter.attacks[0] = Some(AttackDef {
        usable_turn_one_going_first: false,
        cost: EnergyCost::FREE,
        base_damage: 60,
        effect: AttackEffect::None,
        program: Some(ProgramId(1)),
    });
    let mut draw_tool = trainer_card(1, 20, TrainerKind::Tool, None);
    draw_tool.trigger = Some(TriggerDef {
        kind: TriggerKind::OnActiveDamagedByOppAttack,
        optional: false,
        named_group_bit: None,
        program: ProgramId(0),
    });

    let defs = vec![fighter, draw_tool];
    let deck = [
        CardDefId(0),
        CardDefId(0),
        CardDefId(0),
        CardDefId(1),
        CardDefId(0),
        CardDefId(0),
        CardDefId(0),
        CardDefId(0),
        CardDefId(0),
        CardDefId(0),
        CardDefId(0),
        CardDefId(0),
        CardDefId(0),
        CardDefId(0),
    ];
    let spec = MatchSpec::with_programs(
        test_format(),
        defs,
        vec![prog_tool, prog_atk],
        &deck,
        &deck,
    )
    .unwrap();
    let mut st = ready_main_state(&spec, 3);
    let p1_bench = move_def_deck_to_bench(&mut st, &spec, Seat::P1, CardDefId(0));
    let tool_cid = st
        .find_first_in_pile_by_def(&spec, deck_pile(Seat::P1), CardDefId(1))
        .unwrap();
    st.remove_from_pile(deck_pile(Seat::P1), tool_cid);
    st.attach_card_to_slot(active_slot(Seat::P1), tool_cid, Zone::AttachedTool);

    let p1_hand_before = st.piles[hand_pile(Seat::P1)].len;
    let p0_prizes_before = st.piles[prize_pile(Seat::P0)].len;

    // P0 attacks for 60 -> KO's P1's 50 HP Active -> Tool MUST draw 2 for P1 BEFORE/AROUND KO!
    let out = st
        .apply_action(&spec, Action::Attack { attack_idx: 0 })
        .unwrap();
    assert_eq!(out, StepOutcome::Decision { chooser: Seat::P1 });
    assert_eq!(PromptKind::from_u8(st.header.prompt_kind), PromptKind::PromoteBenched);
    assert_eq!(st.piles[hand_pile(Seat::P1)].len, p1_hand_before + 2);
    assert_eq!(st.piles[prize_pile(Seat::P0)].len, p0_prizes_before - 1);

    // P1 promotes bench -> Checkup -> P1's turn!
    st.apply_action(&spec, Action::ChooseSlot { slot: p1_bench as u8 })
        .unwrap();
    assert_eq!(st.active_seat(), Seat::P1);
    assert_eq!(st.phase(), Phase::Main);
    st.verify_invariants().unwrap();
}

#[test]
fn on_attach_from_hand_and_on_bench_from_hand_and_misc_opcodes() {
    // Program 0: OnAttachFromHand -> if HostHasElement(Fire), place 2 counters on selected_slot!
    let prog_attach_trig = CompiledProgram::from_instrs(
        vec![Condition::HostHasElement(Element::Fire)],
        vec![
            Instr::PlaceCountersOnSelectedSlot { counters: 2 },
            Instr::Halt,
        ],
    );
    // Program 1: OnBenchFromHand optional -> FlipCoinJump -> heads: HealActive(10), tails: ApplyCondition(Opp, Poisoned) + AddSeatLock(ItemLock, 2)
    let prog_bench_trig = CompiledProgram::from_instrs(
        vec![],
        vec![
            Instr::FlipCoinJump { on_tails_pc: 3 },
            Instr::HealActive { amount: 10 },
            Instr::Jump { target_pc: 5 },
            Instr::ApplyCondition {
                seat: RelSeat::Opponent,
                cond: COND_POISONED,
            },
            Instr::AddSeatLock {
                kind: EffectKind::ItemLock,
                turns_ahead: 2,
            },
            Instr::Halt,
        ],
    );
    // Program 2: DiscardOppEnergy(special_only: true) + PlaceActiveCountersPerHand(1) + TopDeckSplit(2)
    let prog_combo = CompiledProgram::from_instrs(
        vec![],
        vec![
            Instr::DiscardOppEnergy { special_only: true },
            Instr::PlaceActiveCountersPerHand {
                counters_per_card: 1,
            },
            Instr::TopDeckSplit { look: 2 },
            Instr::ApplyCondition {
                seat: RelSeat::Opponent,
                cond: COND_CONFUSED,
            },
            Instr::Halt,
        ],
    );

    let fire_basic = base_creature(0, 1, Stage::Basic, Element::Fire, 90);
    let mut bench_trig_basic = base_creature(1, 2, Stage::Basic, Element::Water, 70);
    bench_trig_basic.trigger = Some(TriggerDef {
        kind: TriggerKind::OnBenchFromHand,
        optional: true,
        named_group_bit: None,
        program: ProgramId(1),
    });
    let mut sp_e1 = special_energy(2, 10, Element::Fire);
    sp_e1.trigger = Some(TriggerDef {
        kind: TriggerKind::OnAttachFromHand,
        optional: false,
        named_group_bit: None,
        program: ProgramId(0),
    });
    let sp_e2 = special_energy(3, 11, Element::Psychic);
    let combo_item = trainer_card(4, 20, TrainerKind::Item, Some(ProgramId(2)));

    let defs = vec![fire_basic, bench_trig_basic, sp_e1, sp_e2, combo_item];
    let deck = [
        CardDefId(0),
        CardDefId(0),
        CardDefId(0),
        CardDefId(1),
        CardDefId(2),
        CardDefId(3),
        CardDefId(4),
        CardDefId(0),
        CardDefId(0),
        CardDefId(0),
        CardDefId(0),
        CardDefId(0),
        CardDefId(0),
        CardDefId(0),
    ];
    let spec = MatchSpec::with_programs(
        test_format(),
        defs,
        vec![prog_attach_trig, prog_bench_trig, prog_combo],
        &deck,
        &deck,
    )
    .unwrap();
    let mut st = ready_main_state(&spec, 3);

    // 1. Attach special energy to Fire Active -> OnAttachFromHand places 20 damage!
    move_def_deck_to_hand(&mut st, &spec, Seat::P0, CardDefId(2));
    st.apply_action(
        &spec,
        Action::AttachEnergy {
            def_id: CardDefId(2),
            slot: active_slot(Seat::P0) as u8,
        },
    )
    .unwrap();
    assert_eq!(st.board[active_slot(Seat::P0)].damage, 20);

    // 2. Play Basic with optional OnBenchFromHand -> accept -> FlipCoinJump!
    move_def_deck_to_hand(&mut st, &spec, Seat::P0, CardDefId(1));
    st.apply_action(&spec, Action::PlayBasicToBench { def_id: CardDefId(1) })
        .unwrap();
    assert_eq!(PromptKind::from_u8(st.header.prompt_kind), PromptKind::VmConfirmTrigger);
    let out = st
        .apply_action(&spec, Action::ChooseCount { count: 1 })
        .unwrap();
    assert_eq!(
        out,
        StepOutcome::Chance {
            spec: ChanceSpec::FairCoin,
            outcomes: 2
        }
    );
    // Verify apply_chance(0) (tails) vs sample_chance RNG parity!
    let mut tails_branch = st.snapshot();
    let rng_before = tails_branch.header.rng_counter;
    tails_branch.apply_chance(&spec, 0).unwrap();
    assert_eq!(tails_branch.header.rng_counter, rng_before + 1);
    assert_ne!(
        tails_branch.board[active_slot(Seat::P1)].special_conditions & COND_POISONED,
        0
    );
    assert!(tails_branch.has_lasting_effect(EffectKind::ItemLock, Seat::P1, 0));

    // Heads branch (1) heals Active by 10!
    st.apply_chance(&spec, 1).unwrap();
    assert_eq!(st.board[active_slot(Seat::P0)].damage, 10);

    // 3. Attach 2 distinct Special Energies to P1 Active -> combo item prompts for slot AND distinct energy def!
    for def_id in [CardDefId(2), CardDefId(3)] {
        let cid = st
            .find_first_in_pile_by_def(&spec, deck_pile(Seat::P1), def_id)
            .unwrap();
        st.remove_from_pile(deck_pile(Seat::P1), cid);
        st.attach_card_to_slot(active_slot(Seat::P1), cid, Zone::AttachedEnergy);
    }
    move_def_deck_to_hand(&mut st, &spec, Seat::P0, CardDefId(4));
    move_def_deck_to_hand(&mut st, &spec, Seat::P0, CardDefId(0));
    // Hand now has 2 cards -> after playing combo_item, hand has 1 card -> PlaceActiveCountersPerHand(1) places 10!
    st.apply_action(&spec, Action::PlayTrainer { def_id: CardDefId(4) })
        .unwrap();
    st.apply_action(
        &spec,
        Action::ChooseSlot {
            slot: active_slot(Seat::P1) as u8,
        },
    )
    .unwrap();
    // >1 distinct Special Energy attached -> prompts VmChooseCardDef!
    let e_legal = st.legal_actions(&spec);
    assert_eq!(
        e_legal.as_slice(),
        &[
            Action::ChooseCardDef { def_id: CardDefId(2) },
            Action::ChooseCardDef { def_id: CardDefId(3) },
        ]
    );
    st.apply_action(&spec, Action::ChooseCardDef { def_id: CardDefId(3) })
        .unwrap();
    // Now at TopDeckSplit(2)!
    assert_eq!(st.phase(), Phase::AwaitPrompt);
    let peek_action = st.legal_actions(&spec).as_slice()[0];
    st.apply_action(&spec, peek_action).unwrap();
    assert_eq!(st.phase(), Phase::Main);
    assert_eq!(st.board[active_slot(Seat::P1)].damage, 10);
    assert_ne!(
        st.board[active_slot(Seat::P1)].special_conditions & COND_CONFUSED,
        0
    );
    // Bottomed card from TopDeckSplit retains P0's reveal bit!
    let bottom_id = st.piles[deck_pile(Seat::P0)].tail;
    assert_eq!(
        st.cards[bottom_id as usize].reveal_mask,
        reveal_bit_for(Seat::P0)
    );
    st.verify_invariants().unwrap();
}

#[test]
fn attack_snipe_distribute_switch_hand_discard_and_conditions() {
    // Program 0: Discard 2 from hand (precondition HasHandDiscardable(2)), ChooseBoardSlot(Opp, Stage2 -> 0 matches -> NONE_U8), PlaceCountersOnSelectedSlot(1 -> noop), SwitchActive(Opp), ShuffleHandIntoDeck(Actor), Halt.
    let prog_trainer = CompiledProgram::from_instrs(
        vec![
            Condition::HasHandDiscardable(2),
            Condition::HasBenchCreature(RelSeat::Opponent),
            Condition::OwnPrizesEqual(2),
            Condition::OppPrizesAtMost(2),
        ],
        vec![
            Instr::PickFromZone {
                zone_owner: RelSeat::Actor,
                src: PickZone::Hand,
                filter: CardFilter::Any,
                min: 2,
                max: 2,
                distinct_elements: false,
                dest: PickDest::ActorDiscard,
                reveal_public: false,
            },
            Instr::ChooseBoardSlot {
                seat: RelSeat::Opponent,
                filter: BoardFilter::Stage2,
            },
            Instr::PlaceCountersOnSelectedSlot { counters: 1 },
            Instr::SwitchActive {
                seat: RelSeat::Opponent,
            },
            Instr::ShuffleHandIntoDeck {
                seat: RelSeat::Actor,
            },
            Instr::Halt,
        ],
    );
    // Program 1: Attack with BenchSnipeDamage(30) + DistributeBenchCounters(2) + SwitchActive(Actor).
    let prog_atk = CompiledProgram::from_instrs(
        vec![],
        vec![
            Instr::BenchSnipeDamage { damage: 30 },
            Instr::DistributeBenchCounters { counters: 2 },
            Instr::SwitchActive {
                seat: RelSeat::Actor,
            },
            Instr::Halt,
        ],
    );

    let mut attacker = base_creature(0, 1, Stage::Basic, Element::Lightning, 90);
    attacker.attacks[0] = Some(AttackDef {
        usable_turn_one_going_first: false,
        cost: EnergyCost::FREE,
        base_damage: 0,
        effect: AttackEffect::None,
        program: Some(ProgramId(1)),
    });
    let mut tera_basic = base_creature(1, 2, Stage::Basic, Element::Dragon, 120);
    tera_basic.is_tera = true;
    let item = trainer_card(2, 20, TrainerKind::Item, Some(ProgramId(0)));

    let defs = vec![attacker, tera_basic, item];
    let deck = [
        CardDefId(0),
        CardDefId(0),
        CardDefId(0),
        CardDefId(1),
        CardDefId(2),
        CardDefId(0),
        CardDefId(0),
        CardDefId(0),
        CardDefId(0),
        CardDefId(0),
        CardDefId(0),
        CardDefId(0),
        CardDefId(0),
        CardDefId(0),
    ];
    let spec = MatchSpec::with_programs(
        test_format(),
        defs,
        vec![prog_trainer, prog_atk],
        &deck,
        &deck,
    )
    .unwrap();
    let mut st = ready_main_state(&spec, 3);
    let p0_bench = move_def_deck_to_bench(&mut st, &spec, Seat::P0, CardDefId(0));
    let p1_tera_bench = move_def_deck_to_bench(&mut st, &spec, Seat::P1, CardDefId(1));

    // Only 1 other card in hand -> HasHandDiscardable(2) is FALSE!
    move_def_deck_to_hand(&mut st, &spec, Seat::P0, CardDefId(2));
    move_def_deck_to_hand(&mut st, &spec, Seat::P0, CardDefId(0));
    assert!(!st.legal_actions(&spec).contains(&Action::PlayTrainer { def_id: CardDefId(2) }));

    // Add 2nd other card -> HasHandDiscardable(2) is TRUE!
    move_def_deck_to_hand(&mut st, &spec, Seat::P0, CardDefId(0));
    assert!(st.legal_actions(&spec).contains(&Action::PlayTrainer { def_id: CardDefId(2) }));

    // Play item -> discard 2 -> ChooseBoardSlot(Stage2) cleanly skips (0 matches) -> SwitchActive(Opp) -> ShuffleHandIntoDeck!
    st.apply_action(&spec, Action::PlayTrainer { def_id: CardDefId(2) })
        .unwrap();
    st.apply_action(&spec, Action::ChooseCardDef { def_id: CardDefId(0) })
        .unwrap();
    st.apply_action(&spec, Action::ChooseCardDef { def_id: CardDefId(0) })
        .unwrap();
    // Now at SwitchActive(Opp): switch P1's Tera bench into Active!
    st.apply_action(
        &spec,
        Action::ChooseSlot {
            slot: p1_tera_bench as u8,
        },
    )
    .unwrap();
    // Now at ShuffleHandIntoDeck chance node!
    assert_eq!(st.phase(), Phase::AwaitChance);
    st.sample_chance(&spec).unwrap();
    assert_eq!(st.phase(), Phase::Main);
    assert_eq!(
        spec.def_id_of(CardId(st.board[active_slot(Seat::P1)].root_card)),
        CardDefId(1)
    );

    // Now attack with VM attack: BenchSnipeDamage(30) on P1 bench (now non-tera!) -> DistributeBenchCounters(2) -> SwitchActive(Actor)!
    st.apply_action(&spec, Action::Attack { attack_idx: 0 })
        .unwrap();
    st.apply_action(
        &spec,
        Action::ChooseSlot {
            slot: p1_tera_bench as u8,
        },
    )
    .unwrap();
    // Distribute 2 counters on P1 bench.
    st.apply_action(
        &spec,
        Action::ChooseSlot {
            slot: p1_tera_bench as u8,
        },
    )
    .unwrap();
    st.apply_action(
        &spec,
        Action::ChooseSlot {
            slot: p1_tera_bench as u8,
        },
    )
    .unwrap();
    // Switch own Active with own Bench.
    st.apply_action(&spec, Action::ChooseSlot { slot: p0_bench as u8 })
        .unwrap();
    // Attack completes -> Checkup -> P1 turn!
    assert_eq!(st.active_seat(), Seat::P1);
    assert_eq!(st.board[p1_tera_bench].damage, 50); // 30 snipe + 20 counters
    st.verify_invariants().unwrap();
}

#[test]
fn top_deck_split_preserves_hidden_positions_across_resampling() {
    let basic = base_creature(0, 1, Stage::Basic, Element::Fire, 70);
    let energy = CardDef::basic_energy(CardDefId(1), 10, Element::Fire);
    let mut deck = [CardDefId(0); 14];
    deck[4] = CardDefId(1);
    let split = CompiledProgram::from_instrs(
        vec![],
        vec![Instr::TopDeckSplit { look: 2 }, Instr::Halt],
    );
    let spec = MatchSpec::with_programs(
        test_format(),
        vec![basic, energy],
        vec![split],
        &deck,
        &deck,
    )
    .unwrap();
    let mut state = ready_main_state(&spec, 3);
    state.start_vm_program(
        &spec,
        ProgramId(0),
        Seat::P0,
        NONE_U8,
        NONE_U8,
        0,
        NONE_U8,
        VmContext::Main,
    );
    let peek = reveal_pile(Seat::P0);
    let bottom = state.piles[peek].tail;
    let mut varied = false;
    for seed in 0..32 {
        let sample = state.clone_with_permuted_hidden(&spec, Seat::P1, seed);
        varied |= ![state.piles[peek].head, bottom].contains(&sample.piles[peek].head);
        assert_eq!(
            sample.player_view(&spec, Seat::P1),
            state.player_view(&spec, Seat::P1)
        );
        sample.verify_invariants().unwrap();
    }
    assert!(varied);
    state
        .apply_action(
            &spec,
            Action::ChooseCardDef {
                def_id: CardDefId(0),
            },
        )
        .unwrap();
    let pile = deck_pile(Seat::P0);
    assert_eq!(state.piles[pile].tail, bottom);
    for seed in 0..32 {
        let mut sample = state.clone_with_permuted_hidden(&spec, Seat::P0, seed);
        assert_eq!(sample.piles[pile].tail, bottom);
        assert_eq!(sample.draw_cards(Seat::P0, 1), 1);
        assert_ne!(sample.piles[hand_pile(Seat::P0)].tail, bottom);
        assert_eq!(sample.piles[pile].tail, bottom);
        sample.verify_invariants().unwrap();
    }
}

#[test]
fn attacking_host_vacancy_precedes_knockouts_and_combines_win_conditions() {
    for to_deck in [true, false] {
        let basic = base_creature(0, 1, Stage::Basic, Element::Fire, 70);
        let deck = [CardDefId(0); 14];
        let attack = CompiledProgram::from_instrs(
            vec![],
            vec![
                Instr::DealActiveDamage { base: 70 },
                Instr::BounceOrShuffleHost { to_deck },
                Instr::Halt,
            ],
        );
        let spec =
            MatchSpec::with_programs(test_format(), vec![basic], vec![attack], &deck, &deck)
                .unwrap();
        for (own_bench, opp_bench, expect) in [
            (false, false, Some(MatchOutcome::SuddenDeathTiebreak)),
            (false, true, Some(MatchOutcome::Winner(Seat::P1))),
            (true, true, None),
        ] {
            let mut state = ready_main_state(&spec, 3);
            for (seat, bench) in [(Seat::P0, own_bench), (Seat::P1, opp_bench)] {
                if bench {
                    move_def_deck_to_bench(&mut state, &spec, seat, CardDefId(0));
                }
            }
            state.start_vm_program(
                &spec,
                ProgramId(0),
                Seat::P0,
                0,
                0,
                1,
                0,
                VmContext::Attack,
            );
            if own_bench {
                let defender = active_slot(Seat::P1);
                assert_eq!(state.chooser(), Seat::P0);
                assert_eq!(state.board[defender].damage, 70);
                assert!(state.board[defender].is_occupied());
                assert_eq!(state.piles[prize_pile(Seat::P0)].len, 2);
                state
                    .apply_action(
                        &spec,
                        Action::ChooseSlot {
                            slot: bench_slot(Seat::P0, 0) as u8,
                        },
                    )
                    .unwrap();
                assert!(!state.board[defender].is_occupied());
                assert_eq!(state.piles[prize_pile(Seat::P0)].len, 1);
                assert_eq!(state.chooser(), Seat::P1);
                assert_eq!(state.header.prompt_kind, PromptKind::PromoteBenched as u8);
            }
            assert_eq!(state.outcome(), expect);
            state.verify_invariants().unwrap();
        }
    }
}

#[test]
fn hand_picks_fire_placement_triggers_at_completion() {
    let marker = CompiledProgram::from_instrs(
        vec![],
        vec![
            Instr::PlaceCountersOnSelectedSlot { counters: 1 },
            Instr::Halt,
        ],
    );
    let trigger = |kind| {
        Some(TriggerDef {
            kind,
            optional: false,
            named_group_bit: None,
            program: ProgramId(0),
        })
    };
    let mut basic = base_creature(0, 1, Stage::Basic, Element::Fire, 70);
    basic.trigger = trigger(TriggerKind::OnBenchFromHand);
    let mut energy = special_energy(1, 10, Element::Fire);
    energy.trigger = trigger(TriggerKind::OnAttachFromHand);
    let mut deck = [CardDefId(0); 14];
    deck[4..7].fill(CardDefId(1));
    for (dest, choose_slot) in [
        (PickDest::AttachToSelectedSlot, false),
        (PickDest::SplitHandAndAttach, true),
        (PickDest::SplitHandAndAttach, false),
    ] {
        let pick = |dest, filter, count| Instr::PickFromZone {
            zone_owner: RelSeat::Actor,
            src: PickZone::Hand,
            filter,
            min: count,
            max: count,
            distinct_elements: false,
            dest,
            reveal_public: false,
        };
        let split = dest == PickDest::SplitHandAndAttach;
        let mut instrs = vec![pick(
            PickDest::ActorBench,
            CardFilter::BasicCreature { max_hp: None },
            1,
        )];
        if !choose_slot {
            instrs.push(Instr::ChooseBoardSlot {
                seat: RelSeat::Actor,
                filter: BoardFilter::BenchOnly,
            });
        }
        instrs.extend([
            pick(dest, CardFilter::AnyEnergy, if split { 2 } else { 1 }),
            Instr::Halt,
        ]);
        let prog = CompiledProgram::from_instrs(vec![], instrs);
        let spec = MatchSpec::with_programs(
            test_format(),
            vec![basic, energy],
            vec![marker.clone(), prog],
            &deck,
            &deck,
        )
        .unwrap();
        let mut st = ready_main_state(&spec, 3);
        for def in [0, 1, 1] {
            move_def_deck_to_hand(&mut st, &spec, Seat::P0, CardDefId(def));
        }
        st.start_vm_program(
            &spec,
            ProgramId(1),
            Seat::P0,
            NONE_U8,
            NONE_U8,
            0,
            NONE_U8,
            VmContext::Main,
        );
        st.apply_action(
            &spec,
            Action::ChooseCardDef {
                def_id: CardDefId(0),
            },
        )
        .unwrap();
        let slot = bench_slot(Seat::P0, 0);
        assert_eq!(st.board[slot].damage, 0);
        let target = Action::ChooseSlot { slot: slot as u8 };
        if !choose_slot {
            st.apply_action(&spec, target).unwrap();
        }
        let select_energy = Action::ChooseCardDef {
            def_id: CardDefId(1),
        };
        st.apply_action(&spec, select_energy).unwrap();
        if split {
            st.apply_action(&spec, select_energy).unwrap();
        }
        if choose_slot {
            for seed in 0..8 {
                let mut sample = st.clone_with_permuted_hidden(&spec, Seat::P1, seed);
                sample.apply_action(&spec, target).unwrap();
                sample.verify_invariants().unwrap();
                assert_eq!(sample.board[slot].damage, 20);
            }
            st.apply_action(&spec, target).unwrap();
        }
        assert_eq!(st.phase(), Phase::Main);
        assert_eq!(st.board[slot].damage, 20);
        assert_eq!(
            st.attached_energy_pool(&spec, slot)[Element::Fire as usize],
            1
        );
        st.verify_invariants().unwrap();
        let attached = st.board[slot].attach_head;
        st.cards[attached as usize].zone = Zone::AttachedTool as u8;
        assert!(st.verify_invariants().is_err());
    }
}

#[test]
fn cyclic_mandatory_triggers_exhaust_one_budget_and_roll_back() {
    let basic = base_creature(0, 1, Stage::Basic, Element::Fire, 70);
    let mut tool = trainer_card(1, 20, TrainerKind::Tool, None);
    tool.trigger = Some(TriggerDef {
        kind: TriggerKind::OnActiveDamagedByOppAttack,
        optional: false,
        named_group_bit: None,
        program: ProgramId(0),
    });
    let item = trainer_card(2, 21, TrainerKind::Item, Some(ProgramId(0)));
    let damage = CompiledProgram::from_instrs(
        vec![],
        vec![Instr::DealActiveDamage { base: 10 }, Instr::Halt],
    );
    let mut deck = [CardDefId(0); 14];
    deck[4] = CardDefId(1);
    deck[5] = CardDefId(2);
    let spec = MatchSpec::with_programs(
        test_format(),
        vec![basic, tool, item],
        vec![damage],
        &deck,
        &deck,
    )
    .unwrap();
    let mut st = ready_main_state(&spec, 3);
    for seat in [Seat::P0, Seat::P1] {
        let pile = deck_pile(seat);
        let id = st
            .find_first_in_pile_by_def(&spec, pile, CardDefId(1))
            .unwrap();
        st.remove_from_pile(pile, id);
        st.attach_card_to_slot(active_slot(seat), id, Zone::AttachedTool);
    }
    move_def_deck_to_hand(&mut st, &spec, Seat::P0, CardDefId(2));
    let before = st.snapshot();
    assert_eq!(
        st.apply_action(
            &spec,
            Action::PlayTrainer {
                def_id: CardDefId(2)
            }
        ),
        Err(crate::StepError::ResolutionLimit("total VM steps"))
    );
    assert_eq!(st, before);
    st.verify_invariants().unwrap();
}

#[test]
fn admission_checks_hidden_reads_reveal_paths_destinations_and_metadata() {
    let basic = base_creature(0, 1, Stage::Basic, Element::Fire, 70);
    let deck = [CardDefId(0); 14];
    let admits =
        |p| MatchSpec::with_programs(test_format(), vec![basic], vec![p], &deck, &deck).is_ok();
    let pick = |zone_owner, src, dest, min, max| Instr::PickFromZone {
        zone_owner,
        src,
        dest,
        filter: CardFilter::Any,
        min,
        max,
        distinct_elements: false,
        reveal_public: false,
    };
    let hand = pick(
        RelSeat::Opponent,
        PickZone::Hand,
        PickDest::ZoneOwnerDiscard,
        1,
        1,
    );
    let open = Instr::RevealOppHand { active: true };
    let close = Instr::RevealOppHand { active: false };
    let hidden = Condition::HasZoneMatching {
        seat: RelSeat::Opponent,
        zone: PickZone::Deck,
        filter: CardFilter::Any,
        min: 1,
    };
    let prog = |instructions| CompiledProgram::from_instrs(vec![], instructions);
    for invalid in [
        vec![],
        vec![Instr::Noop],
        vec![open, Instr::Halt],
        vec![open, open, close, Instr::Halt],
        vec![close, Instr::Halt],
        vec![
            Instr::FlipCoinJump { on_tails_pc: 2 },
            open,
            hand,
            close,
            Instr::Halt,
        ],
        vec![
            open,
            Instr::FlipCoinJump { on_tails_pc: 3 },
            close,
            Instr::Halt,
        ],
        vec![Instr::Jump { target_pc: 3 }, Instr::Halt],
        vec![
            Instr::JumpIf {
                cond: hidden,
                target_pc: 1,
            },
            Instr::Halt,
        ],
        vec![
            pick(RelSeat::Opponent, PickZone::Deck, PickDest::ActorHand, 0, 1),
            Instr::Halt,
        ],
        vec![
            pick(RelSeat::Actor, PickZone::Deck, PickDest::ActorHand, 2, 1),
            Instr::Halt,
        ],
        vec![
            pick(RelSeat::Actor, PickZone::Hand, PickDest::ActorBench, 1, 1),
            Instr::Halt,
        ],
        vec![
            pick(
                RelSeat::Actor,
                PickZone::Hand,
                PickDest::AttachToSelectedSlot,
                1,
                1,
            ),
            Instr::Halt,
        ],
        vec![
            Instr::Draw {
                seat: RelSeat::Actor,
                count: 0,
            },
            Instr::Halt,
        ],
    ] {
        assert!(!admits(prog(invalid)));
    }
    assert!(!admits(CompiledProgram::from_instrs(
        vec![hidden],
        vec![Instr::Halt]
    )));
    assert!(admits(prog(vec![open, hand, close, Instr::Halt])));
    let mut short = prog(vec![Instr::Halt]);
    short.max_fuel = 0;
    assert!(!admits(short));
    let mut wrong_mask = prog(vec![Instr::Halt]);
    wrong_mask.op_mask |= 1;
    assert!(!admits(wrong_mask));
}

#[test]
fn admission_rejects_backward_jumps() {
    let bad_prog = CompiledProgram::from_instrs(
        vec![],
        vec![Instr::Noop, Instr::Jump { target_pc: 0 }, Instr::Halt],
    );
    let basic = base_creature(0, 1, Stage::Basic, Element::Colorless, 70);
    let loop_item = trainer_card(1, 20, TrainerKind::Item, Some(ProgramId(0)));
    let defs = vec![basic, loop_item];
    let deck = [
        CardDefId(0),
        CardDefId(0),
        CardDefId(0),
        CardDefId(1),
        CardDefId(0),
        CardDefId(0),
        CardDefId(0),
        CardDefId(0),
        CardDefId(0),
        CardDefId(0),
        CardDefId(0),
        CardDefId(0),
        CardDefId(0),
        CardDefId(0),
    ];
    assert_eq!(
        MatchSpec::with_programs(test_format(), defs, vec![bad_prog], &deck, &deck)
            .unwrap_err(),
        "jump must be strictly forward and in bounds"
    );
}

// --- Helpers shared by the sectioned suites below ---

fn attach_from_deck(st: &mut MatchState, spec: &MatchSpec, seat: Seat, id: u16, slot: usize) {
    let card = take_from_deck(st, spec, seat, id);
    let zone = if spec.def_of(card).supertype == Supertype::Energy {
        Zone::AttachedEnergy
    } else {
        Zone::AttachedTool
    };
    st.attach_card_to_slot(slot, card, zone);
}

fn assert_opp_noninterference(st: &MatchState, spec: &MatchSpec, viewer: Seat) {
    for seed in [3, 41, 977] {
        let copy = st.clone_with_permuted_hidden(spec, viewer, seed);
        copy.verify_invariants().unwrap();
        assert_eq!(st.player_view(spec, viewer), copy.player_view(spec, viewer));
    }
}

fn selection_step(state: &mut MatchState, spec: &MatchSpec, action: Action) {
    assert_opp_noninterference(state, spec, Seat::P0);
    assert_opp_noninterference(state, spec, Seat::P1);
    state.apply_action(spec, action).unwrap();
    state.verify_invariants().unwrap();
}

fn pile_defs(st: &MatchState, spec: &MatchSpec, pile: usize) -> Vec<CardDefId> {
    let mut out = Vec::new();
    let mut cur = st.piles[pile].head;
    while cur != NONE_U8 {
        out.push(spec.def_id_of(CardId(cur)));
        cur = st.cards[cur as usize].next;
    }
    out
}

mod m6a_primitives;
mod audit_regressions;
mod m6c_primitives;
mod audit11;
