//! Synthetic timing witnesses for Advanced Manual B-01 and B-03, steps 2–4.

use super::*;
use crate::bytecode::TriggerKind;
use crate::PlayerView;
use crate::replay::{DualReplayLog, ReplayError};

const P0: Seat = Seat::P0;
const ITEM: CardDefId = CardDefId(3);
const SUPPORTER: CardDefId = CardDefId(5);
const TRIGGER_BODY: CardDefId = CardDefId(1);

/// Item 3 runs `item`; Supporter 5 runs `supporter` natively; Basic 1 carries a
/// non-optional move-to-Active trigger that picks an Item from its owner's discard.
fn timing_spec(item: Option<Vec<Instr>>, supporter: Option<SimpleEffect>, deferred: bool) -> MatchSpec {
    let proto = expansion_spec(vec![]);
    let mut defs = proto.card_defs.clone();
    let mut programs = vec![CompiledProgram::from_instrs(
        vec![],
        vec![discard_item_pick(), Instr::Halt],
    )];
    defs[TRIGGER_BODY.0 as usize].trigger = Some(TriggerDef {
        kind: TriggerKind::OnMoveBenchToActive,
        optional: false,
        named_group_bit: None,
        program: ProgramId(0),
    });
    defs[ITEM.0 as usize] = trainer_card(3, 14, TrainerKind::Item, None);
    if let Some(instrs) = item {
        programs.push(CompiledProgram::from_instrs(vec![], instrs));
        defs[ITEM.0 as usize].trainer_program = Some(ProgramId(1));
    }
    defs[SUPPORTER.0 as usize] = CardDef {
        trainer_effect: supporter,
        ..trainer_card(5, 16, TrainerKind::Supporter, None)
    };
    let deck = &proto.card_to_def[..usize::from(proto.format.deck_size_per_seat)];
    let spec = mirrored_spec(proto.format, defs, programs, deck).unwrap();
    if deferred { spec.with_deferred_trainer_discard() } else { spec }
}

fn discard_item_pick() -> Instr {
    pick_from_zone(PickZone::Discard, CardFilter::Item, 0..=1, PickDest::ActorHand, RevealPick::Public)
}

fn deck_pick() -> Instr {
    pick_from_zone(PickZone::Deck, CardFilter::Any, 1..=1, PickDest::ActorHand, RevealPick::Private)
}

/// Main-phase state with `def` in P0's hand; returns that physical card.
fn hold(spec: &MatchSpec, def: CardDefId) -> (MatchState, CardId) {
    let mut st = ready_main_state(spec, 3);
    move_def_deck_to_hand(&mut st, spec, P0, def);
    let card = st.find_first_in_pile_by_def(spec, hand_pile(P0), def).unwrap();
    st.verify_invariants().unwrap();
    (st, card)
}

fn discard_count(st: &MatchState, card: CardId) -> usize {
    [Seat::P0, Seat::P1]
        .into_iter()
        .map(|s| st.pile_cards(discard_pile(s)).filter(|&c| c == card).count())
        .sum()
}

#[track_caller]
fn assert_resolving(st: &MatchState, spec: &MatchSpec, card: CardId) {
    st.verify_invariants().unwrap();
    assert_eq!(discard_count(st, card), 0, "source already in discard mid-effect");
    assert_ne!(st.cards[card.0 as usize].zone, Zone::Discard as u8);
    let def = spec.def_id_of(card);
    for viewer in [Seat::P0, Seat::P1] {
        assert_eq!(st.resolving_trainer(spec), Some((def, P0)));
        let mut view = st.player_view(spec, viewer);
        assert_eq!(view.resolving_trainer, Some((def, P0)));
        let key = st.infoset_hash(spec, viewer);
        assert_eq!(key, view.infoset_hash());
        view.resolving_trainer = Some((if def == ITEM { SUPPORTER } else { ITEM }, P0));
        assert_ne!(key, view.infoset_hash(), "nested prompts must retain the public source");
        let mut ids = [0; crate::MAX_CARDS];
        ids[card.0 as usize] = 712;
        let refs = st.visible_card_refs(spec, viewer, &ids);
        let (source, owner) = refs.resolving_trainer.unwrap();
        assert_eq!((source.def_id, source.ext_id, owner), (def, 712, P0));
        assert!(!view.own_discard.contains(&def) && !view.opp_discard.contains(&def));
        assert_opp_noninterference(st, spec, viewer);
    }
    assert!(!st.legal_actions(spec).contains(&choose_def(def.0)), "own source offered mid-effect");
}

#[track_caller]
fn assert_committed(st: &MatchState, spec: &MatchSpec, card: CardId) {
    st.verify_invariants().unwrap();
    assert_eq!(discard_count(st, card), 1);
    assert_eq!(st.pile_cards(discard_pile(P0)).last(), Some(card));
    assert_eq!(st.cards[card.0 as usize].zone, Zone::Discard as u8);
    assert_eq!(st.resolving_trainer(spec), None);
}

/// Answer every boundary with `coin` / the first legal action until `Main`, checking
/// the source stays resolving at each one. Returns the boundaries visited.
fn drive_to_main(st: &mut MatchState, spec: &MatchSpec, card: CardId, coin: u16) -> usize {
    let mut seen = 0;
    while st.phase() != Phase::Main {
        assert_resolving(st, spec, card);
        seen += 1;
        if st.phase() == Phase::AwaitChance {
            let outcome = coin.min(st.header.chance_outcomes - 1);
            resolve_chance(st, spec, outcome);
        } else {
            let action = st.legal_actions(spec).as_slice()[0];
            act(st, spec, action);
        }
    }
    seen
}

#[test]
fn deferred_vm_item_stays_out_of_discard_across_prompts_and_chance() {
    let item = vec![
        deck_pick(),
        Instr::FlipCoinJump { on_tails_pc: 2 },
        discard_item_pick(),
        Instr::Halt,
    ];
    for coin in [0, 1] {
        let spec = timing_spec(Some(item.clone()), None, true);
        assert!(spec.defers_trainer_discard());
        let (mut st, card) = hold(&spec, ITEM);
        act(&mut st, &spec, Action::PlayTrainer { def_id: ITEM });
        assert_eq!(st.prompt_kind(), PromptKind::VmChooseCardDef);
        assert!(drive_to_main(&mut st, &spec, card, coin) >= 2);
        assert_committed(&st, &spec, card);
        assert!(!pile_defs(&st, &spec, hand_pile(P0)).contains(&ITEM), "item picked itself back");
    }
}

#[test]
fn legacy_vm_item_keeps_historical_discard_timing() {
    let item = vec![deck_pick(), discard_item_pick(), Instr::Halt];
    let spec = timing_spec(Some(item), None, false);
    assert!(!spec.defers_trainer_discard());
    let (mut st, card) = hold(&spec, ITEM);
    act(&mut st, &spec, Action::PlayTrainer { def_id: ITEM });
    assert_eq!(discard_count(&st, card), 1);
    assert_eq!(st.resolving_trainer(&spec), None);
    let first = st.legal_actions(&spec).as_slice()[0];
    act(&mut st, &spec, first);
    while st.phase() == Phase::AwaitChance {
        resolve_chance(&mut st, &spec, 0);
    }
    assert!(st.legal_actions(&spec).contains(&choose_def(ITEM.0)));
}

#[test]
fn deferred_native_supporter_search_holds_source_through_shuffle() {
    let search = SimpleEffect::SearchDeckToHand {
        filter: CardFilter::Any,
        min_count: 0,
        max_count: 1,
        reveal_public: false,
    };
    for pick in [false, true] {
        let spec = timing_spec(None, Some(search), true);
        let (mut st, card) = hold(&spec, SUPPORTER);
        act(&mut st, &spec, Action::PlayTrainer { def_id: SUPPORTER });
        assert_eq!(st.prompt_kind(), PromptKind::ChooseDeckSearchCard);
        assert_ne!(st.seat_flags(P0) & crate::state::SEAT_FLAG_SUPPORTER_PLAYED, 0);
        assert_resolving(&st, &spec, card);
        let answer = if pick {
            *st.legal_actions(&spec).as_slice().iter().find(|a| **a != Action::Done).unwrap()
        } else {
            Action::Done
        };
        act(&mut st, &spec, answer);
        assert_eq!(st.phase(), Phase::AwaitChance);
        assert_eq!(drive_to_main(&mut st, &spec, card, 0), 1);
        assert_committed(&st, &spec, card);
    }
}

#[test]
fn deferred_zero_and_automatic_effects_commit_before_main() {
    for item in [None, Some(vec![Instr::Draw { seat: RelSeat::Actor, count: 1 }, Instr::Halt])] {
        let spec = timing_spec(item, None, true);
        let (mut st, card) = hold(&spec, ITEM);
        act(&mut st, &spec, Action::PlayTrainer { def_id: ITEM });
        assert_eq!(st.phase(), Phase::Main);
        assert_committed(&st, &spec, card);
    }
}

#[test]
fn deferred_item_commits_before_its_deferred_trigger() {
    let spec = timing_spec(Some(vec![Instr::SwitchActive { seat: RelSeat::Actor }, Instr::Halt]), None, true);
    let (mut st, card) = hold(&spec, ITEM);
    move_def_deck_to_bench(&mut st, &spec, P0, TRIGGER_BODY);
    act(&mut st, &spec, Action::PlayTrainer { def_id: ITEM });
    if st.prompt_kind() == PromptKind::VmChooseSlot {
        assert_resolving(&st, &spec, card);
        let slot = st.legal_actions(&spec).as_slice()[0];
        act(&mut st, &spec, slot);
    }
    // The trigger's discard pick runs after the Item resolved, so it sees the Item.
    assert_eq!(st.prompt_kind(), PromptKind::VmChooseCardDef);
    assert_committed(&st, &spec, card);
    assert!(st.legal_actions(&spec).contains(&choose_def(ITEM.0)));
}

#[test]
fn deferred_item_commits_before_knockout_handling() {
    let ko = Instr::PlaceCountersOnSeatActive { seat: RelSeat::Opponent, counters: 30 };
    let spec = timing_spec(Some(vec![ko, Instr::Halt]), None, true);
    let (mut st, card) = hold(&spec, ITEM);
    act(&mut st, &spec, Action::PlayTrainer { def_id: ITEM });
    assert!(st.board[active_slot(Seat::P1)].incarnation == 0 || st.phase() == Phase::Terminal);
    assert_committed(&st, &spec, card);
}

#[test]
fn deferred_rejected_action_mid_effect_leaves_state_untouched() {
    let spec = timing_spec(Some(vec![deck_pick(), Instr::Halt]), None, true);
    let (mut st, card) = hold(&spec, ITEM);
    act(&mut st, &spec, Action::PlayTrainer { def_id: ITEM });
    let before = st.clone();
    assert!(st.apply_action(&spec, Action::EndTurn).is_err());
    assert_eq!(st, before);
    assert_resolving(&st, &spec, card);
}

#[test]
fn deferred_and_legacy_diverge_only_while_resolving() {
    let item = Some(vec![deck_pick(), Instr::Halt]);
    let legacy = timing_spec(item.clone(), None, false);
    let fixed = timing_spec(item, None, true);
    assert_ne!(legacy, fixed);
    let (mut a, _) = hold(&legacy, ITEM);
    let (mut b, _) = hold(&fixed, ITEM);
    assert_eq!(a.canonical_hash(&legacy, true), b.canonical_hash(&fixed, true));
    act(&mut a, &legacy, Action::PlayTrainer { def_id: ITEM });
    act(&mut b, &fixed, Action::PlayTrainer { def_id: ITEM });
    assert_ne!(a.canonical_hash(&legacy, true), b.canonical_hash(&fixed, true));
    assert_ne!(a.player_view(&legacy, P0), b.player_view(&fixed, P0));
}

#[test]
fn deferred_replay_fingerprint_is_distinct_from_legacy() {
    let item = Some(vec![deck_pick(), Instr::FlipCoinJump { on_tails_pc: 2 }, Instr::Halt]);
    let legacy = timing_spec(item.clone(), None, false);
    let fixed = timing_spec(item, None, true);
    let first = |_: &PlayerView, legal: &[Action]| legal[0];
    let (log, end) = DualReplayLog::record(&fixed, 5, 9, Seat::P0, 400, first).unwrap();
    assert_eq!(log.replay_by_outcomes(&fixed).unwrap(), end);
    assert_eq!(log.replay_by_seed(&fixed).unwrap(), end);
    assert!(matches!(log.replay_by_outcomes(&legacy), Err(ReplayError::SpecMismatch)));
    let (legacy_log, _) = DualReplayLog::record(&legacy, 5, 9, Seat::P0, 400, first).unwrap();
    assert_ne!(legacy_log.header.spec_fingerprint, log.header.spec_fingerprint);
    assert!(matches!(legacy_log.replay_by_outcomes(&fixed), Err(ReplayError::SpecMismatch)));
}

/// Every native Supporter effect, driven in lockstep under legacy and deferred specs:
/// deferred holds the source at every intermediate boundary, then both settle to the
/// same position (none of these effects discards from its player's side).
#[test]
fn deferred_native_effects_match_legacy_after_resolution() {
    let any = CardFilter::Any;
    let basic = CardFilter::BasicCreature { max_hp: None };
    let effects = [
        SimpleEffect::Draw { count: 2 },
        SimpleEffect::ShuffleHandAndDraw { count: 3 },
        SimpleEffect::SearchDeckToHand { filter: any, min_count: 1, max_count: 2, reveal_public: true },
        SimpleEffect::SearchDeckToBench { filter: basic, min_count: 0, max_count: 2 },
        SimpleEffect::TopDeckSplit { look: 3 },
        SimpleEffect::SwitchOpponentActive,
        SimpleEffect::CoinFlipDiscardOppEnergy,
        SimpleEffect::HealActive { amount: 30 },
    ];
    let mut boundaries = 0;
    for effect in effects {
        for coin in [0, 1] {
            let specs = [false, true].map(|d| timing_spec(None, Some(effect), d));
            let [mut legacy, mut fixed] = specs.each_ref().map(|spec| {
                let (mut st, _) = hold(spec, SUPPORTER);
                let bench = move_def_deck_to_bench(&mut st, spec, Seat::P1, CardDefId(1));
                attach_from_deck(&mut st, spec, Seat::P1, 2, bench);
                attach_from_deck(&mut st, spec, Seat::P1, 4, bench);
                st.board[active_slot(P0)].damage = 40;
                st.verify_invariants().unwrap();
                st
            });
            let card = fixed.find_first_in_pile_by_def(&specs[1], hand_pile(P0), SUPPORTER).unwrap();
            act(&mut legacy, &specs[0], Action::PlayTrainer { def_id: SUPPORTER });
            act(&mut fixed, &specs[1], Action::PlayTrainer { def_id: SUPPORTER });
            while fixed.phase() != Phase::Main {
                boundaries += 1;
                assert_resolving(&fixed, &specs[1], card);
                assert_eq!(legacy.phase(), fixed.phase(), "{effect:?}");
                assert_eq!(legacy.legal_actions(&specs[0]), fixed.legal_actions(&specs[1]));
                if fixed.phase() == Phase::AwaitChance {
                    let outcome = coin.min(fixed.header.chance_outcomes - 1);
                    resolve_chance(&mut legacy, &specs[0], outcome);
                    resolve_chance(&mut fixed, &specs[1], outcome);
                } else {
                    let action = fixed.legal_actions(&specs[1]).as_slice()[0];
                    act(&mut legacy, &specs[0], action);
                    act(&mut fixed, &specs[1], action);
                }
            }
            assert_committed(&fixed, &specs[1], card);
            assert_eq!(legacy, fixed, "{effect:?} coin={coin}");
        }
    }
    // Prompts or chance nodes from all six multi-step effects, under both coin outcomes.
    assert!(boundaries >= 20, "sweep reached only {boundaries} boundaries");
}
