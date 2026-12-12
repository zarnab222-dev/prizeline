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

fn search_threads(mode: ObsMode, threads: usize) -> SearchPool {
    SearchPool::new_with_threads(
        synthetic_card_pool(),
        SchemaDescriptor::reference_v4(),
        synthetic_vocab(),
        ActionAdapter::DittoCompat,
        mode,
        threads,
    )
    .unwrap()
}

/// Three distinct hidden worlds as roots of `ctx`.
fn three_roots(sp: &mut SearchPool, ctx: u32) -> Vec<i64> {
    [(0usize, &[FX_BASIC_DRAWER][..]), (5, &[FX_BASIC_DRAWER, FX_BASIC_WATER]), (11, &[])]
        .into_iter()
        .map(|(rot, bench)| with_world(bench, rot, |decks, snap| sp.begin_live_main(ctx, decks, snap)).unwrap())
        .collect()
}

/// Everything one `step_many` call exposes: records, child states, and the
/// encoded batch (f32 cells compared by bit pattern).
type StepTrace = (Vec<prizeline_env::SearchRecord>, Vec<u64>, prizeline_env::OutBuffers, Vec<Vec<u32>>);

/// `lanes` rollouts (siblings sharing roots on step 0, `-1` no-ops, mixed
/// `honest`) stepped together for `steps` batched calls.
fn batched_rollouts(mode: ObsMode, threads: usize, lanes: usize, steps: u64) -> Vec<StepTrace> {
    let mut sp = search_threads(mode, threads);
    assert_eq!(sp.threads(), threads);
    let roots = three_roots(&mut sp, 4);
    let spec = with_world(&[], 0, |decks, _| spec_of(decks));
    let mut nodes: Vec<i64> = (0..lanes).map(|l| roots[l % roots.len()]).collect();
    let mut trace = Vec::new();
    for step in 0..steps {
        let mut actions = Vec::with_capacity(lanes);
        for (l, &id) in nodes.iter().enumerate() {
            let visible = sp.get_legal_actions(id).unwrap().visible_count() as u64;
            let r = mix(l as u64, step);
            actions.push(if visible == 0 || r.is_multiple_of(7) { -1 } else { (r % visible) as i32 });
        }
        let honest: Vec<bool> = (0..lanes).map(|l| (l as u64 + step).is_multiple_of(3)).collect();
        // Shared nonces between lane pairs exercise CRN sibling coupling.
        let nonces: Vec<u64> = (0..lanes).map(|l| mix(0xC0, step * 64 + (l / 2) as u64)).collect();
        let mut buf = buffers(lanes, BIG_CAPS, false);
        let recs = sp
            .step_many(&nodes, &actions, &honest, &nonces, Some(&mut buf.view()))
            .unwrap();
        let hashes = recs
            .iter()
            .map(|r| sp.node_state(r.child_id).unwrap().canonical_hash(&spec, true))
            .collect();
        let f32_bits = buf.f32s.iter().map(|a| a.iter().map(|x| x.to_bits()).collect()).collect();
        nodes = recs.iter().map(|r| r.child_id).collect();
        trace.push((recs, hashes, buf, f32_bits));
    }
    trace
}

#[test]
fn parallel_step_many_is_bit_exact_across_thread_counts() {
    let (lanes, steps) = (24, 240);
    for mode in [ObsMode::NativePlayerView, ObsMode::ServedLiveMasked(LiveMaskConfig::default())] {
        let base = batched_rollouts(mode, 1, lanes, steps);
        let (mut terminals, mut decisions, mut honest_decisions) = (0, 0, 0);
        for (step, (recs, ..)) in base.iter().enumerate() {
            terminals += recs.iter().filter(|r| r.terminal == 1).count();
            decisions += recs.iter().filter(|r| r.batch_row >= 0).count();
            honest_decisions += recs
                .iter()
                .enumerate()
                .filter(|(l, r)| r.batch_row >= 0 && (*l + step).is_multiple_of(3))
                .count();
        }
        assert!(terminals > 0 && decisions > 0 && honest_decisions > 0, "{terminals} {decisions}");
        for threads in [4, 8] {
            let got = batched_rollouts(mode, threads, lanes, steps);
            for (step, (a, b)) in base.iter().zip(&got).enumerate() {
                assert_eq!(a.0, b.0, "records diverge at step {step} ({threads} threads, {mode:?})");
                assert_eq!(a.1, b.1, "child states diverge at step {step} ({threads} threads)");
                assert_eq!(a.2, b.2, "encoded batch diverges at step {step} ({threads} threads)");
                assert_eq!(a.3, b.3, "f32 bits diverge at step {step} ({threads} threads)");
            }
        }
    }
}

#[test]
fn parallel_step_many_errors_leave_pool_untouched() {
    let mode = ObsMode::NativePlayerView;
    let mut sp = search_threads(mode, 4);
    let mut seq = search_threads(mode, 1);
    let roots = three_roots(&mut sp, 1);
    assert_eq!(three_roots(&mut seq, 1), roots);
    let spec = with_world(&[], 0, |decks, _| spec_of(decks));
    let n = 16;
    let ids: Vec<i64> = (0..n).map(|i| roots[i % 3]).collect();
    let cols: Vec<i32> = ids.iter().map(|&id| sp.get_legal_actions(id).unwrap().visible_count() as i32 - 1).collect();
    let honest = vec![true; n];
    let nonces: Vec<u64> = (0..n as u64).collect();
    let snapshot = |sp: &SearchPool| {
        (sp.node_count(), roots.iter().map(|&r| sp.node_state(r).unwrap().canonical_hash(&spec, true)).collect::<Vec<_>>())
    };
    let before = snapshot(&sp);

    let bad_col = |i: usize| {
        let mut c = cols.clone();
        c[i] = sp.get_legal_actions(ids[i]).unwrap().visible_count() as i32;
        c
    };
    let mut cases: Vec<(Vec<i64>, Vec<i32>, EnvError)> = Vec::new();
    cases.push((ids.clone(), bad_col(9), EnvError::InvalidAction { slot: 9, action: cols[9] + 1 }));
    let mut c = cols.clone();
    c[5] = -2;
    cases.push((ids.clone(), c, EnvError::InvalidAction { slot: 5, action: -2 }));
    // Earliest failing entry wins: invalid action at 9 precedes an unknown id at 12...
    let mut late_unknown = ids.clone();
    late_unknown[12] = 9_999_999;
    cases.push((late_unknown, bad_col(9), EnvError::InvalidAction { slot: 9, action: cols[9] + 1 }));
    // ...and an unknown id at 3 precedes an invalid action at 9.
    let mut early_unknown = ids.clone();
    early_unknown[3] = 9_999_999;
    cases.push((early_unknown, bad_col(9), EnvError::InvalidArg("unknown node id")));
    for (ids_case, cols_case, want) in &cases {
        for pool in [&mut sp, &mut seq] {
            let mut buf = buffers(n, BIG_CAPS, false);
            let got = pool.step_many(ids_case, cols_case, &honest, &nonces, Some(&mut buf.view()));
            assert_eq!(got.as_ref().err(), Some(want));
        }
        assert_eq!(snapshot(&sp), before);
    }

    // Undersized view: same error for any thread count, no node inserted.
    let tiny = [1u32; 6];
    let mut b1 = buffers(n, tiny, false);
    let mut b4 = buffers(n, tiny, false);
    let e1 = seq.step_many(&ids, &cols, &honest, &nonces, Some(&mut b1.view())).unwrap_err();
    let e4 = sp.step_many(&ids, &cols, &honest, &nonces, Some(&mut b4.view())).unwrap_err();
    assert!(matches!(e4, EnvError::BufferTooSmall { .. }), "{e4:?}");
    assert_eq!(e1, e4);
    assert_eq!(snapshot(&sp), before);

    // The pool is still fully usable and matches the sequential pool.
    let r4 = sp.step_many(&ids, &cols, &honest, &nonces, None).unwrap();
    let r1 = seq.step_many(&ids, &cols, &honest, &nonces, None).unwrap();
    assert_eq!(r4, r1);
    assert_eq!(sp.node_count(), before.0 + n);
}

#[test]
fn parallel_search_pool_drops_cleanly() {
    assert!(matches!(
        SearchPool::new_with_threads(
            synthetic_card_pool(),
            SchemaDescriptor::reference_v4(),
            synthetic_vocab(),
            ActionAdapter::DittoCompat,
            ObsMode::NativePlayerView,
            0,
        ),
        Err(EnvError::InvalidArg(_))
    ));
    for round in 0..8u64 {
        let mut sp = search_threads(ObsMode::NativePlayerView, 4);
        if round.is_multiple_of(2) {
            let roots = three_roots(&mut sp, 1);
            let ids: Vec<i64> = (0..12).map(|i| roots[i % 3]).collect();
            let recs = sp
                .step_many(&ids, &[-1; 12], &[true; 12], &[round; 12], None)
                .unwrap();
            assert_eq!(recs.len(), 12);
        }
        // Joins all workers; a leaked or blocked worker would hang here.
        drop(sp);
    }
}

#[test]
fn versioned_search_preserves_known_decision_indices_across_forks_and_noops() {
    use prizeline_env::{SimulationVersion as V, StepInputs, VecEnvPool, obs::rec};
    let schema = SchemaDescriptor::reference_v4();
    for version in [V::Legacy, V::V2] {
        let cfg = PoolConfig::new(1, 1);
        let mut pool = VecEnvPool::new_versioned(
            synthetic_card_pool(), schema.clone(), synthetic_vocab(), cfg, version,
        ).unwrap();
        let (defs, ext, seeds) = common::reset_inputs(1);
        pool.reset_all(&defs, &ext, &seeds).unwrap();
        assert_eq!(
            pool.snapshot_slot(0).unwrap().spec.defers_trainer_discard(),
            version == V::V2
        );
        let mut b = buffers(1, BIG_CAPS, false);
        for _ in 0..5 {
            pool.encode_sync(-1, &mut b.view()).unwrap();
            pool.step_sync(-1, &StepInputs::actions_only(&[0]), 1, &mut vec![]).unwrap();
        }
        pool.encode_sync(-1, &mut b.view()).unwrap();
        assert_eq!(b.record(0)[rec::DECISION_INDEX], 5);
        let create = |v| SearchPool::new_versioned(
            synthetic_card_pool(), schema.clone(), synthetic_vocab(), cfg.adapter, cfg.obs_mode, 2, v,
        ).unwrap();
        let other = if version == V::V2 { V::Legacy } else { V::V2 };
        assert!(create(other).fork_from_slot(&pool, 0, 0).is_err());
        let mut sp = create(version);
        let mut node = sp.fork_from_slot(&pool, 0, 0).unwrap();
        assert_eq!(sp.node_spec(node).unwrap().defers_trainer_discard(), version == V::V2);
        let mut child = buffers(1, BIG_CAPS, false);
        for (i, action) in [-1, -1, 0, -1].into_iter().enumerate() {
            let rows = sp.step_many(&[node], &[action], &[false], &[29], Some(&mut child.view())).unwrap();
            node = rows[0].child_id;
            let expected = if version == V::Legacy { i as i32 + 1 } else { 5 + i32::from(i >= 2) };
            assert_eq!(child.record(0)[rec::DECISION_INDEX], expected);
            if version == V::V2 && i < 2 {
                assert_eq!(child.row_digest(0), b.row_digest(0));
            }
        }
    }
}

#[test]
fn versioned_printed_ability_and_unobserved_live_clock() {
    use prizeline_env::{ArrayId, SemanticField as S, SimulationVersion as V, obs::rec};
    let schema = SchemaDescriptor::reference_v4();
    let field = |s| schema.field_slots.iter().find(|f| f.semantic_field == s).unwrap();
    let a = field(S::F2AbilityPresent);
    let d = field(S::ReadoutDecisionIndex);
    for v in [V::Legacy, V::V2] {
        let mut cards = synthetic_card_pool();
        cards.card_defs[FX_BASIC_FIRE.0 as usize].setup_place_active = true;
        let mut sp = SearchPool::new_versioned(
            cards, schema.clone(), synthetic_vocab(), ActionAdapter::DittoCompat,
            ObsMode::NativePlayerView, 1, v,
        ).unwrap();
        with_world(&[], 0, |defs, world| {
            let root = sp.begin_live_main(3, defs, world).unwrap();
            assert_eq!(sp.node_spec(root).unwrap().defers_trainer_discard(), v == V::V2);
            let mut b = buffers(1, BIG_CAPS, false);
            sp.step_many(&[root], &[-1], &[false], &[5], Some(&mut b.view())).unwrap();
            assert_eq!(b.cell(a.array_id, 0, 0, a.col_idx as usize) != 0.0, v == V::V2);
            assert_eq!(b.cell(ArrayId::F5NumValid, 0, 0, d.valid_col_idx as usize) != 0.0, v == V::Legacy);
            assert_eq!(b.record(0)[rec::DECISION_INDEX], if v == V::Legacy { 1 } else { -1 });
        });
    }
}

/// R3: every search registration binds to the pool's one prevalidated registry.
#[test]
fn search_registrations_share_one_registry() {
    let mut sp = search(ActionAdapter::DittoCompat, ObsMode::NativePlayerView);
    let roots: Vec<i64> = three_roots(&mut sp, 4);
    let hist = with_world(&[], 2, |decks, snap| {
        sp.begin_live_main_with_history(5, decks, snap, Default::default())
    })
    .unwrap();
    let first = std::sync::Arc::clone(sp.node_spec(roots[0]).unwrap());
    for &id in roots.iter().chain([&hist]) {
        let spec = sp.node_spec(id).unwrap();
        assert!(spec.same_registry(&first), "node {id}");
        assert_eq!(**spec, spec_of(&match_decks(&deck_fire(), &deck_water())));
    }
    let independent = spec_of(&match_decks(&deck_fire(), &deck_water()));
    assert!(!first.same_registry(&independent));
    let mut bad = match_decks(&deck_fire(), &deck_water());
    bad[0] = 999;
    let err = with_world(&[], 0, |_, snap| sp.begin_live_main(6, &bad, snap)).unwrap_err();
    assert_eq!(err, EnvError::UnsupportedCard { def_id: 999 });
}

/// An intervention on the actor clock must leave the legacy mask draw stream,
/// rules, sampled worlds and action columns alone.
#[test]
fn episode_clock_only_changes_the_legacy_search_readout() {
    use prizeline_env::{SearchVersion, SemanticField, StepInputs, VecEnvPool, obs::rec};

    let schema = SchemaDescriptor::reference_v4();
    let col = schema.field_slots.iter()
        .find(|s| s.semantic_field == SemanticField::ReadoutDecisionIndex).unwrap().col_idx as usize;
    let cfg = PoolConfig::new(1, 1);
    let mut actor = VecEnvPool::new(
        synthetic_card_pool(), schema.clone(), synthetic_vocab(), cfg,
    ).unwrap();
    let (defs, ext, seeds) = common::reset_inputs(1);
    actor.reset_all(&defs, &ext, &seeds).unwrap();
    let make = |version| SearchPool::new_versioned(
        synthetic_card_pool(), schema.clone(), synthetic_vocab(), cfg.adapter,
        ObsMode::ServedLiveMasked(LiveMaskConfig::default()), 1, version,
    ).unwrap();
    let mut old = make(SearchVersion::Legacy);
    let mut corrected = make(SearchVersion::LegacyEpisodeClock);
    let mut a = buffers(1, BIG_CAPS, false);
    let mut b = buffers(1, BIG_CAPS, false);
    for index in 0..20 {
        actor.encode_sync(-1, &mut a.view()).unwrap();
        let mut x = old.fork_from_slot(&actor, 0, 0).unwrap();
        let mut y = corrected.fork_from_slot(&actor, 0, 0).unwrap();
        assert!(!corrected.node_spec(y).unwrap().defers_trainer_discard());
        for (i, action) in [-1, -1, 0].into_iter().enumerate() {
            let left = old.step_many(&[x], &[action], &[true], &[71], Some(&mut a.view())).unwrap();
            let right = corrected.step_many(&[y], &[action], &[true], &[71], Some(&mut b.view())).unwrap();
            assert_eq!(left, right);
            x = left[0].child_id;
            y = right[0].child_id;
            assert_eq!(a.record(0)[rec::DECISION_INDEX], i as i32 + 1);
            assert_eq!(b.record(0)[rec::DECISION_INDEX], index + i32::from(action >= 0));
            // F5Num is the first f32 plane. Equalize just the intervened cell.
            b.f32s[0][col] = a.f32s[0][col];
            b.records[rec::DECISION_INDEX] = a.records[rec::DECISION_INDEX];
            assert_eq!(a.digest(), b.digest(), "index {index}, edge {i}");
        }
        let mut done = Vec::new();
        actor.step_sync(-1, &StepInputs::actions_only(&[0]), 1, &mut done).unwrap();
        if !done.is_empty() {
            assert!(index >= 4);
            break;
        }
    }
}
