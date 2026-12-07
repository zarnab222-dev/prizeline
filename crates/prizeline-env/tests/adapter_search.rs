//! `DittoCompat` virtual retreat, `SearchPool` CRN stepping with honest
//! resampling, multi-step rollouts, and `from_settled_main_snapshot` round trips.

mod common;

use common::{BIG_CAPS, buffers, card, make_pool, mix};
use prizeline_core::{
    Action, CardDefId, EffectKind, MAX_BOARD_SLOTS, MatchSpec, MatchState, Phase, Seat,
    SettledBoardSlot, SettledEffect, SettledMainSnapshot, StepOutcome, VisibleCardRef,
};
use prizeline_env::fixtures::{
    FX_BASIC_DRAWER, FX_BASIC_FIRE, FX_BASIC_WATER, FX_FIRE_ENERGY, FX_ITEM_DRAW,
    FX_SUPPORTER_REFRESH, FX_WATER_ENERGY, deck_fire, deck_water, match_decks,
    synthetic_card_pool, synthetic_vocab,
};
use prizeline_env::{
    ActionAdapter, AdapterChoice, EnvError, ObsMode, PoolConfig, SchemaDescriptor, SearchPool,
    LiveMaskConfig,
};

type Ref = (CardDefId, i32);

fn take(rest: &mut Vec<u16>, def: CardDefId) -> Ref {
    let i = rest.iter().position(|&d| d == def.0).expect("card available");
    rest.remove(i);
    card(def)
}

/// Settled main-phase world on turn 3 (P0 to act, P0 went first):
/// P0 active `FX_BASIC_FIRE` + 1 fire energy, bench `p0_bench`; P1 active
/// `FX_BASIC_WATER`. `rot` rotates both hidden decks (a different hidden world
/// with the same public information).
fn with_world<R>(
    p0_bench: &[CardDefId],
    rot: usize,
    f: impl FnOnce(&[u16], &SettledMainSnapshot<'_>) -> R,
) -> R {
    let (d0, d1) = (deck_fire(), deck_water());
    let decks = match_decks(&d0, &d1);
    let (mut r0, mut r1) = (d0.clone(), d1.clone());
    let a0 = [take(&mut r0, FX_BASIC_FIRE)];
    let e0 = [take(&mut r0, FX_FIRE_ENERGY)];
    let bench0: Vec<Ref> = p0_bench.iter().map(|&d| take(&mut r0, d)).collect();
    let hand0 = vec![
        take(&mut r0, FX_FIRE_ENERGY),
        take(&mut r0, FX_ITEM_DRAW),
        take(&mut r0, FX_SUPPORTER_REFRESH),
    ];
    let disc0 = vec![take(&mut r0, FX_ITEM_DRAW)];
    let a1 = [take(&mut r1, FX_BASIC_WATER)];
    let e1 = [take(&mut r1, FX_WATER_ENERGY)];
    let bench1 = [take(&mut r1, FX_BASIC_FIRE)];
    let hand1: Vec<Ref> = (0..6).map(|_| card(CardDefId(r1.remove(0)))).collect();
    let to_refs = |v: &[u16]| v.iter().map(|&d| card(CardDefId(d))).collect::<Vec<Ref>>();
    let mut rest0 = to_refs(&r0);
    let mut rest1 = to_refs(&r1);
    let k0 = rot % rest0.len();
    let k1 = (rot * 7) % rest1.len();
    rest0.rotate_left(k0);
    rest1.rotate_left(k1);
    let (prize0, deck0) = rest0.split_at(6);
    let (prize1, deck1) = rest1.split_at(6);

    let mut slots = [SettledBoardSlot::default(); MAX_BOARD_SLOTS];
    slots[0] = SettledBoardSlot {
        root: Some(a0[0]),
        attached_energy: &e0,
        turn_entered: 1,
        ..SettledBoardSlot::default()
    };
    for (i, b) in bench0.iter().enumerate() {
        slots[1 + i] = SettledBoardSlot {
            root: Some(*b),
            turn_entered: 1,
            ..SettledBoardSlot::default()
        };
    }
    slots[9] = SettledBoardSlot {
        root: Some(a1[0]),
        attached_energy: &e1,
        damage: 10,
        turn_entered: 2,
        ..SettledBoardSlot::default()
    };
    slots[10] = SettledBoardSlot {
        root: Some(bench1[0]),
        turn_entered: 2,
        ..SettledBoardSlot::default()
    };
    let effects = [SettledEffect {
        kind: EffectKind::ItemLock,
        subject_seat: Seat::P1,
        subject_slot: None,
        expiry_turn: 5,
        expiry_phase: Phase::TurnStartDraw,
        param: 0,
        extra: 0,
        flags: 0,
        source_slot: Some(0),
    }];
    let snap = SettledMainSnapshot {
        run_seed: 0xD1CE,
        episode_id: 3,
        turn: 3,
        first_seat: Seat::P0,
        active_seat: Seat::P0,
        flags: [0, 0],
        bench_limit: [5, 5],
        ability_group_used: [0, 0],
        effects: &effects,
        stadium: None,
        stadium_partner: None,
        second_attack_only: false,
        board_slots: &slots,
        hand: [&hand0, &hand1],
        discard: [&disc0, &[]],
        lost: [&[], &[]],
        deck: [deck0, deck1],
        prizes: [prize0, prize1],
    };
    f(&decks, &snap)
}

fn spec_of(decks: &[u16]) -> MatchSpec {
    synthetic_card_pool().match_spec(decks).unwrap()
}

fn search(adapter: ActionAdapter, mode: ObsMode) -> SearchPool {
    SearchPool::new(
        synthetic_card_pool(),
        SchemaDescriptor::reference_v4(),
        synthetic_vocab(),
        adapter,
        mode,
    )
    .unwrap()
}

fn column(sp: &SearchPool, node: i64, want: AdapterChoice) -> i32 {
    let map = sp.get_legal_actions(node).unwrap();
    map.options
        .iter()
        .position(|&c| c == want)
        .unwrap_or_else(|| panic!("{want:?} not offered: {:?}", map.options)) as i32
}

fn active_def(st: &MatchState, spec: &MatchSpec, slot: usize) -> Option<CardDefId> {
    st.player_view(spec, Seat::P0).board[slot]
        .as_ref()
        .and_then(|b| b.root_def)
}

#[test]
fn ditto_compat_retreat_single_target_auto_applies() {
    with_world(&[FX_BASIC_DRAWER], 0, |decks, snap| {
        let spec = spec_of(decks);
        let mut sp = search(ActionAdapter::DittoCompat, ObsMode::NativePlayerView);
        let root = sp.begin_live_main(1, decks, snap).unwrap();
        let map = sp.get_legal_actions(root).unwrap();
        assert_eq!(
            map.options.iter().filter(|c| **c == AdapterChoice::VirtualRetreat).count(),
            1
        );
        assert!(!map
            .options
            .iter()
            .any(|c| matches!(c, AdapterChoice::Native(Action::Retreat { .. }))));
        let col = column(&sp, root, AdapterChoice::VirtualRetreat);
        let mut buf = buffers(1, BIG_CAPS, false);
        let recs = sp
            .step_many(&[root], &[col], &[false], &[1], Some(&mut buf.view()))
            .unwrap();
        let child = sp.node_state(recs[0].child_id).unwrap();
        assert_eq!(active_def(child, &spec, 0), Some(FX_BASIC_DRAWER));
        assert_eq!(active_def(child, &spec, 1), Some(FX_BASIC_FIRE));
        let cmap = sp.get_legal_actions(recs[0].child_id).unwrap();
        assert!(!cmap.retreat_sub_prompt);
        // Retreat is once per turn: no further retreat column.
        assert!(!cmap.options.contains(&AdapterChoice::VirtualRetreat));
        assert_eq!(recs[0].select_player, 0);
    });
}

#[test]
fn ditto_compat_retreat_two_targets_opens_sub_prompt() {
    with_world(&[FX_BASIC_DRAWER, FX_BASIC_WATER], 0, |decks, snap| {
        let spec = spec_of(decks);
        let schema = SchemaDescriptor::reference_v4();
        let mut sp = search(ActionAdapter::DittoCompat, ObsMode::NativePlayerView);
        let root = sp.begin_live_main(1, decks, snap).unwrap();
        let root_hash = sp.node_state(root).unwrap().canonical_hash(&spec, true);
        let col = column(&sp, root, AdapterChoice::VirtualRetreat);
        let mut buf = buffers(1, BIG_CAPS, false);
        let recs = sp
            .step_many(&[root], &[col], &[false], &[1], Some(&mut buf.view()))
            .unwrap();
        let sub = recs[0].child_id;
        // No engine transition yet.
        assert_eq!(sp.node_state(sub).unwrap().canonical_hash(&spec, true), root_hash);
        let map = sp.get_legal_actions(sub).unwrap();
        assert!(map.retreat_sub_prompt);
        assert_eq!(map.visible_count(), 2, "two bench targets, no submit");
        assert!(map
            .options
            .iter()
            .all(|c| matches!(c, AdapterChoice::Native(Action::Retreat { .. }))));
        assert_eq!(recs[0].context, schema.retreat_bench_prompt.context);
        assert_eq!((recs[0].option_count, recs[0].can_submit), (2, 0));
        assert_eq!(buf.family_count[4], 2, "F4 rows = bench targets");
        // Choose the second target.
        let AdapterChoice::Native(Action::Retreat { bench_slot }) = map.options[1] else {
            unreachable!()
        };
        let recs = sp.step_many(&[sub], &[1], &[false], &[2], None).unwrap();
        let st = sp.node_state(recs[0].child_id).unwrap();
        let promoted = [FX_BASIC_DRAWER, FX_BASIC_WATER][bench_slot as usize - 1];
        assert_eq!(active_def(st, &spec, 0), Some(promoted));
        assert!(!sp.get_legal_actions(recs[0].child_id).unwrap().retreat_sub_prompt);
        // Out-of-range sub-prompt column is rejected without creating nodes.
        let before = sp.node_count();
        assert_eq!(
            sp.step_many(&[sub], &[2], &[false], &[2], None),
            Err(EnvError::InvalidAction { slot: 0, action: 2 })
        );
        assert_eq!(sp.node_count(), before);
    });
}

#[test]
fn native_direct_exposes_each_retreat_target() {
    with_world(&[FX_BASIC_DRAWER, FX_BASIC_WATER], 0, |decks, snap| {
        let mut sp = search(ActionAdapter::NativeDirect, ObsMode::NativePlayerView);
        let root = sp.begin_live_main(1, decks, snap).unwrap();
        let map = sp.get_legal_actions(root).unwrap();
        let n = map
            .options
            .iter()
            .filter(|c| matches!(c, AdapterChoice::Native(Action::Retreat { .. })))
            .count();
        assert_eq!(n, 2);
        assert!(!map.options.contains(&AdapterChoice::VirtualRetreat));
    });
}

fn opp_damage(sp: &SearchPool, spec: &MatchSpec, id: i64) -> u16 {
    let st = sp.node_state(id).unwrap();
    st.player_view(spec, Seat::P0).board[9].as_ref().map_or(0, |b| b.damage)
}

#[test]
fn crn_nonces_control_chance_across_siblings_and_worlds() {
    let attack = AdapterChoice::Native(Action::Attack { attack_idx: 1 });
    let mut by_world = Vec::new();
    for rot in [0, 5, 11] {
        let damages = with_world(&[FX_BASIC_DRAWER], rot, |decks, snap| {
            let spec = spec_of(decks);
            let mut sp = search(ActionAdapter::DittoCompat, ObsMode::NativePlayerView);
            let start = sp.begin_live_main(7, decks, snap).unwrap();
            // Attack 1 needs a second energy: attach first (no chance involved).
            let attach = AdapterChoice::Native(Action::AttachEnergy {
                def_id: FX_FIRE_ENERGY,
                slot: 0,
            });
            let a = column(&sp, start, attach);
            let root = sp.step_many(&[start], &[a], &[false], &[0], None).unwrap()[0].child_id;
            let col = column(&sp, root, attack);
            let nonces: Vec<u64> = (0..16).flat_map(|k| [k, k]).collect();
            let n = nonces.len();
            let recs = sp
                .step_many(&vec![root; n], &vec![col; n], &vec![false; n], &nonces, None)
                .unwrap();
            for pair in recs.chunks(2) {
                let h = |r: &prizeline_env::SearchRecord| {
                    sp.node_state(r.child_id).unwrap().canonical_hash(&spec, true)
                };
                assert_eq!(h(&pair[0]), h(&pair[1]), "same nonce, different child");
                let same = prizeline_env::SearchRecord {
                    child_id: pair[0].child_id,
                    batch_row: pair[0].batch_row,
                    ..pair[1]
                };
                assert_eq!(pair[0], same);
            }
            recs.iter()
                .step_by(2)
                .map(|r| opp_damage(&sp, &spec, r.child_id))
                .collect::<Vec<u16>>()
        });
        // Base 40 + 20 on heads, plus the pre-existing 10.
        assert!(damages.iter().all(|&d| d == 50 || d == 70), "{damages:?}");
        assert!(damages.contains(&50) && damages.contains(&70), "{damages:?}");
        by_world.push(damages);
    }
    assert_eq!(by_world[0], by_world[1], "coin outcomes must not depend on the hidden world");
    assert_eq!(by_world[0], by_world[2]);
}

#[test]
fn honest_resampling_preserves_chooser_view_and_masked_encoding() {
    with_world(&[FX_BASIC_DRAWER], 0, |decks, snap| {
        let spec = spec_of(decks);
        let mode = ObsMode::ServedLiveMasked(LiveMaskConfig::default());
        let mut sp = search(ActionAdapter::DittoCompat, mode);
        let root = sp.begin_live_main(3, decks, snap).unwrap();
        let root_view = sp.node_state(root).unwrap().player_view(&spec, Seat::P0);
        // A deterministic P0 action that keeps P0 the chooser.
        let attach = AdapterChoice::Native(Action::AttachEnergy {
            def_id: FX_FIRE_ENERGY,
            slot: 1,
        });
        let col = column(&sp, root, attach);
        let n = 8;
        let nonces: Vec<u64> = (100..100 + n as u64).collect();
        let mut buf = buffers(n, BIG_CAPS, false);
        let recs = sp
            .step_many(&vec![root; n], &vec![col; n], &vec![true; n], &nonces, Some(&mut buf.view()))
            .unwrap();
        let hashes: Vec<u64> = recs
            .iter()
            .map(|r| sp.node_state(r.child_id).unwrap().canonical_hash(&spec, false))
            .collect();
        assert!(
            hashes.windows(2).any(|w| w[0] != w[1]),
            "honest=true must resample hidden worlds"
        );
        let digests: Vec<u64> = (0..n).map(|b| buf.row_digest(b)).collect();
        assert!(digests.windows(2).all(|w| w[0] == w[1]), "masked encoding leaked hidden world");
        for r in &recs {
            let v = sp.node_state(r.child_id).unwrap().player_view(&spec, Seat::P0);
            assert_eq!(v.own_hand.len() + 1, root_view.own_hand.len());
            assert_eq!(v.board[9], root_view.board[9]);
        }

        // honest=true EndTurn: P0's view of every resampled child is identical.
        let end = column(&sp, root, AdapterChoice::Native(Action::EndTurn));
        let recs = sp
            .step_many(&vec![root; n], &vec![end; n], &vec![true; n], &nonces, None)
            .unwrap();
        let views: Vec<_> = recs
            .iter()
            .map(|r| sp.node_state(r.child_id).unwrap().player_view(&spec, Seat::P0))
            .collect();
        assert!(views.windows(2).all(|w| w[0] == w[1]));
        assert_eq!(views[0].chooser, Seat::P1);
        // honest=false keeps the exact hidden world.
        let recs = sp
            .step_many(&[root, root], &[end, end], &[false, false], &[1, 2], None)
            .unwrap();
        let p1_hand = |id| sp.node_state(id).unwrap().player_view(&spec, Seat::P1).own_hand;
        let root_p1 = sp.node_state(root).unwrap().player_view(&spec, Seat::P1).own_hand;
        for r in &recs {
            let h = p1_hand(r.child_id);
            assert_eq!(h.len(), root_p1.len() + 1);
            assert!(root_p1.iter().all(|c| h.contains(c)));
        }
    });
}

#[test]
fn multi_step_rollouts_and_end_context() {
    with_world(&[FX_BASIC_DRAWER, FX_BASIC_WATER], 0, |decks, snap| {
        let spec = spec_of(decks);
        let mut sp = search(ActionAdapter::DittoCompat, ObsMode::NativePlayerView);
        let keep = sp.begin_live_main(1, decks, snap).unwrap();
        let mut finals = Vec::new();
        for rep in 0..2 {
            let mut node = sp.begin_live_main(2, decks, snap).unwrap();
            let mut steps = 0;
            for i in 0..60u64 {
                let map = sp.get_legal_actions(node).unwrap();
                if map.visible_count() == 0 {
                    break;
                }
                let col = (mix(0xAB, i) % map.visible_count() as u64) as i32;
                let mut buf = buffers(1, BIG_CAPS, false);
                let r = sp
                    .step_many(&[node], &[col], &[i % 3 == 0], &[i * 31 + 7], Some(&mut buf.view()))
                    .unwrap()[0];
                assert_eq!(r.batch_row, if r.terminal == 1 { -1 } else { 0 });
                node = r.child_id;
                steps += 1;
                if r.terminal == 1 {
                    break;
                }
            }
            assert!(steps >= 30, "rollout ended too early at {steps} (rep {rep})");
            finals.push(sp.node_state(node).unwrap().canonical_hash(&spec, true));
        }
        assert_eq!(finals[0], finals[1], "rollouts must be deterministic");
        let before = sp.node_count();
        let freed = sp.end_context(2);
        assert!(freed >= 60);
        assert_eq!(sp.node_count(), before - freed);
        assert_eq!(sp.node_count(), 1);
        assert!(sp.node_state(keep).is_ok());
        assert_eq!(sp.end_context(2), 0);
        assert!(matches!(sp.get_legal_actions(9_999_999), Err(EnvError::InvalidArg(_))));
        assert!(matches!(
            sp.step_many(&[keep], &[0, 1], &[false], &[0], None),
            Err(EnvError::InvalidArg(_))
        ));
    });
}

#[test]
fn fork_from_vec_env_slot_matches_snapshot() {
    let mut pool = make_pool(PoolConfig::new(4, 2));
    let mut b = buffers(4, BIG_CAPS, false);
    pool.encode_sync(-1, &mut b.view()).unwrap();
    let mut sp = search(ActionAdapter::DittoCompat, ObsMode::NativePlayerView);
    for slot in 0..4 {
        let snap = pool.snapshot_slot(slot).unwrap();
        let id = sp.fork_from_slot(&pool, slot, 9).unwrap();
        assert_eq!(
            sp.node_state(id).unwrap().canonical_hash(&snap.spec, true),
            snap.state.canonical_hash(&snap.spec, true)
        );
        assert_eq!(
            sp.get_legal_actions(id).unwrap().visible_count() as i32,
            b.record(slot)[prizeline_env::obs::rec::VISIBLE_COUNT]
        );
    }
    assert_eq!(sp.end_context(9), 4);
}

#[test]
fn from_settled_round_trip_accessors_and_playthrough() {
    with_world(&[FX_BASIC_DRAWER, FX_BASIC_WATER], 2, |decks, snap| {
        let spec = spec_of(decks);
        let (st, ext) = MatchState::from_settled_main_snapshot(&spec, snap).unwrap();
        let (st2, ext2) = MatchState::from_settled_main_snapshot(&spec, snap).unwrap();
        assert_eq!(st.canonical_hash(&spec, true), st2.canonical_hash(&spec, true));
        assert_eq!(ext, ext2);
        assert_eq!(st.phase(), Phase::Main);
        assert_eq!((st.turn(), st.chooser()), (3, Seat::P0));
        assert_eq!(st.seat_flags(Seat::P0), 0);
        assert_eq!(st.bench_limit(Seat::P1), 5);
        assert_eq!(st.ability_group_used(Seat::P0), 0);
        assert_eq!(st.stadium(&spec), None);
        assert_eq!(st.active_effects_view(), snap.effects.to_vec());
        assert_eq!(st.effective_retreat_cost(&spec, 0), 1);
        let pool = st.attached_energy_pool(&spec, 0);
        assert_eq!(pool.iter().map(|&x| u32::from(x)).sum::<u32>(), 1);

        // Visible refs reproduce the snapshot's public and own zones.
        let refs = st.visible_card_refs(&spec, Seat::P0, &ext);
        let mut want: Vec<VisibleCardRef> = snap.hand[0]
            .iter()
            .map(|&(d, e)| VisibleCardRef { def_id: d, ext_id: e })
            .collect();
        want.sort();
        assert_eq!(refs.own_hand, want);
        assert_eq!(refs.own_deck_len as usize, snap.deck[0].len());
        assert_eq!(refs.own_prizes_len, 6);
        assert_eq!(refs.opp_hand_len as usize, snap.hand[1].len());
        for (s, slot) in snap.board_slots.iter().enumerate() {
            let got = refs.board[s].as_ref().and_then(|b| b.root);
            let exp = slot.root.map(|(d, e)| VisibleCardRef { def_id: d, ext_id: e });
            assert_eq!(got, exp, "slot {s}");
            if let Some(b) = &refs.board[s] {
                assert_eq!(b.damage, slot.damage);
                assert_eq!(b.attached_energy.len(), slot.attached_energy.len());
            }
        }
        // P1 is item-locked: no item plays when it is P1's turn (checked by
        // playing on); the state must remain playable to a terminal outcome.
        let mut st = st;
        let mut ctr = 0u64;
        let mut out = StepOutcome::Decision {
            chooser: st.chooser(),
        };
        while ctr < 5_000 {
            match out {
                StepOutcome::Terminal { .. } => break,
                StepOutcome::Chance { .. } => {
                    out = st.sample_chance(&spec).unwrap().1;
                }
                _ => {
                    let legal = st.legal_actions(&spec);
                    ctr += 1;
                    let a = legal.as_slice()[(mix(9, ctr) % legal.len() as u64) as usize];
                    out = st.apply_action(&spec, a).unwrap();
                }
            }
            st.verify_invariants().unwrap();
        }
        assert!(st.outcome().is_some(), "settled world did not reach a terminal");

        // Malformed snapshots are rejected.
        let mut bad = *snap;
        bad.turn = 0;
        assert!(MatchState::from_settled_main_snapshot(&spec, &bad).is_err());
        let mut bad = *snap;
        bad.active_seat = Seat::P1; // wrong turn parity
        assert!(MatchState::from_settled_main_snapshot(&spec, &bad).is_err());
        let mut bad = *snap;
        bad.prizes = [&snap.prizes[0][1..], snap.prizes[1]]; // multiset short one card
        assert!(MatchState::from_settled_main_snapshot(&spec, &bad).is_err());
    });
}
