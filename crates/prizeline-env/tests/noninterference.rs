//! Noninterference of `visible_card_refs`, `NativePlayerView`, and
//! `ServedLiveMasked` under `clone_with_permuted_hidden`, plus deliberate canary
//! leaks proving the harness detects hidden-information dependence.

mod common;

use common::{BIG_CAPS, Game, buffers, packer};
use prizeline_core::{CardDefId, Seat};
use prizeline_env::obs::f16_bits_to_f32;
use prizeline_env::{
    ActionAdapter, AdapterState, ArrayId, Cells, DType, EncodedObs, LiveMaskConfig, MaskKey, ObsMode,
    SemanticField, SlotRecord,
};

const GAMES: u64 = 12;
const MAX_STEPS: usize = 400;

fn modes() -> [ObsMode; 2] {
    [
        ObsMode::NativePlayerView,
        ObsMode::ServedLiveMasked(LiveMaskConfig {
            // Force the stochastic transforms to fire often.
            opp_discard_dropout: (1, 2),
            ..LiveMaskConfig::default()
        }),
    ]
}

fn f1a_card_ids(obs: &EncodedObs, col: usize, width: usize) -> Vec<i32> {
    match &obs.cells[ArrayId::F1aInt32 as usize] {
        Cells::Int(c) => c.chunks(width).map(|r| r[col]).collect(),
        Cells::Float(_) => unreachable!(),
    }
}

#[test]
fn visible_card_refs_and_both_obs_modes_are_noninterfering() {
    let packers = modes().map(|m| packer(m, ActionAdapter::DittoCompat));
    let (f1a_arr, f1a_col) = packers[0].field(SemanticField::F1aCardId).expect("mapped");
    let f1a_w = packers[0].widths()[f1a_arr as usize] as usize;
    let mut checks = 0usize;
    let mut f1b_rows_seen = 0u32;
    for g in 0..GAMES {
        let mut game = Game::new(0xA11CE + g);
        let mut step = 0usize;
        while game.running() && step < MAX_STEPS {
            step += 1;
            let chooser = game.st.chooser();
            for viewer in [Seat::P0, Seat::P1] {
                let perm = game
                    .st
                    .clone_with_permuted_hidden(&game.spec, viewer, g * 1_000 + step as u64);
                perm.verify_invariants().expect("permuted invariants");
                let a = game.st.visible_card_refs(&game.spec, viewer, &game.ext);
                let b = perm.visible_card_refs(&game.spec, viewer, &game.ext);
                assert_eq!(a, b, "visible_card_refs leak g{g} s{step} {viewer:?}");
                for zone in [&a.own_hand, &a.own_revealed, &a.opp_revealed_hand, &a.own_discard] {
                    assert!(zone.windows(2).all(|w| w[0] <= w[1]), "zone not sorted");
                }
                // Same zones as `PlayerView` (identity projection).
                let pv = game.st.player_view(&game.spec, viewer);
                let defs = |v: &[prizeline_core::VisibleCardRef]| {
                    v.iter().map(|r| r.def_id).collect::<Vec<CardDefId>>()
                };
                assert_eq!(defs(&a.own_hand), pv.own_hand);
                assert_eq!(defs(&a.opp_discard), pv.opp_discard);
                assert_eq!(defs(&a.opp_revealed_hand), pv.opp_revealed_hand);
                assert_eq!(a.opp_hand_len, pv.opp_hand_len);
            }
            let perm = game
                .st
                .clone_with_permuted_hidden(&game.spec, chooser, g * 7_919 + step as u64);
            for p in &packers {
                let key = MaskKey {
                    seed: game.seed,
                    seat: chooser as u32,
                    dec_idx: step as u64,
                };
                let (oa, ma) = p.encode_as(
                    &game.st,
                    &game.spec,
                    &game.ext,
                    chooser,
                    AdapterState::Idle,
                    key,
                    step as u32,
                );
                let (ob, mb) = p.encode_as(
                    &perm,
                    &game.spec,
                    &game.ext,
                    chooser,
                    AdapterState::Idle,
                    key,
                    step as u32,
                );
                assert_eq!(ma, mb, "option map leak g{g} s{step}");
                assert_eq!(oa, ob, "observation leak g{g} s{step}");
                assert!(
                    f1a_card_ids(&oa, f1a_col, f1a_w).iter().all(|&id| id == 0),
                    "F1a must carry anonymous rows only"
                );
                f1b_rows_seen += oa.counts[3];
                checks += 1;
            }
            game.random_step();
        }
    }
    assert!(checks > 2_000, "too few noninterference checks: {checks}");
    assert!(f1b_rows_seen > 10_000);
}

/// Canary 1: an observation that appends one privileged hidden card (the
/// opponent's lowest hand card) must be caught by the permutation harness.
#[test]
fn canary_privileged_card_leak_is_detected() {
    let p = packer(ObsMode::NativePlayerView, ActionAdapter::DittoCompat);
    let mut caught = 0usize;
    let mut checks = 0usize;
    for g in 0..6u64 {
        let mut game = Game::new(0xC0FFEE + g);
        let mut step = 0;
        while game.running() && step < 300 {
            step += 1;
            let chooser = game.st.chooser();
            let leaky = |st: &prizeline_core::MatchState| {
                let (obs, _) =
                    p.encode_as(st, &game.spec, &game.ext, chooser, AdapterState::Idle, MaskKey::default(), 0);
                let mut hand = [CardDefId(0); 60];
                let mut prizes = [CardDefId(0); 6];
                let (nh, _) =
                    st.ctde_privileged_bags_sorted(&game.spec, chooser, &mut hand, &mut prizes);
                (obs, (nh > 0).then(|| hand[0]))
            };
            let perm =
                game.st
                    .clone_with_permuted_hidden(&game.spec, chooser, 0xBAD + step as u64);
            let (oa, la) = leaky(&game.st);
            let (ob, lb) = leaky(&perm);
            assert_eq!(oa, ob, "honest part must stay noninterfering");
            checks += 1;
            if la != lb {
                caught += 1;
            }
            game.random_step();
        }
    }
    assert!(caught > checks / 10, "canary leak caught only {caught}/{checks}");
}

/// Canary 2: encoding for the wrong seat (not the chooser) depends on cards the
/// chooser cannot see, so the chooser-keyed permutation harness must flag it.
#[test]
fn canary_wrong_chooser_is_detected() {
    let p = packer(ObsMode::NativePlayerView, ActionAdapter::DittoCompat);
    let mut caught = 0usize;
    let mut checks = 0usize;
    for g in 0..6u64 {
        let mut game = Game::new(0xF00D + g);
        let mut step = 0;
        while game.running() && step < 200 {
            step += 1;
            let chooser = game.st.chooser();
            let wrong = chooser.opponent();
            let perm = game
                .st
                .clone_with_permuted_hidden(&game.spec, chooser, 0x5EED + step as u64);
            let enc = |st| {
                p.encode_as(st, &game.spec, &game.ext, wrong, AdapterState::Idle, MaskKey::default(), 0)
                    .0
            };
            checks += 1;
            if enc(&game.st) != enc(&perm) {
                caught += 1;
            }
            game.random_step();
        }
    }
    assert!(caught > checks / 2, "wrong-chooser canary caught only {caught}/{checks}");
}

/// Canary 3: stale buffer reuse. Pre-fill every output cell with garbage, then
/// assemble a smaller batch: every cell of the written rows must be rewritten
/// (padding zeroed), so no garbage survives inside `[0, B) x [0, row_cap)`.
#[test]
fn canary_stale_buffer_reuse_is_overwritten() {
    let p = packer(ObsMode::NativePlayerView, ActionAdapter::DittoCompat);
    let mut game = Game::new(77);
    for _ in 0..40 {
        game.random_step();
    }
    let chooser = game.st.chooser();
    let (obs, map) =
        p.encode_as(&game.st, &game.spec, &game.ext, chooser, AdapterState::Idle, MaskKey::default(), 3);
    let mut buf = buffers(4, BIG_CAPS, false);
    const G_I8: i8 = -77;
    const G_I16: i16 = -7_777;
    const G_I32: i32 = -77_777_777;
    const G_F16: u16 = 0xE0D1; // about -616.5
    const G_F32: f32 = -12_345.5;
    buf.i8s.iter_mut().flatten().for_each(|v| *v = G_I8);
    buf.i16s.iter_mut().flatten().for_each(|v| *v = G_I16);
    buf.i32s.iter_mut().flatten().for_each(|v| *v = G_I32);
    buf.f16s.iter_mut().flatten().for_each(|v| *v = G_F16);
    buf.f32s.iter_mut().flatten().for_each(|v| *v = G_F32);
    let mut records = vec![SlotRecord::default(); 4];
    records[2] = SlotRecord {
        live: 1,
        visible_count: map.visible_count() as i32,
        ..SlotRecord::default()
    };
    let meta = {
        let mut view = buf.view();
        p.assemble(&records, &[(2, chooser, &obs)], &mut view).expect("assemble")
    };
    assert_eq!(meta.active_count, 1);
    assert_eq!(buf.record(2)[7], 0, "batch row of slot 2");
    assert_eq!(buf.record(0)[7], -1);
    // Batch row 0: no garbage in written rows, exact zeros in padding rows.
    for a in ArrayId::ALL {
        let cap = BIG_CAPS[a.family() as usize] as usize;
        let count = obs.counts[a.family() as usize] as usize;
        let w = buf.widths[a as usize] as usize;
        let garbage = match a.dtype() {
            DType::I8 => f64::from(G_I8),
            DType::I16 => f64::from(G_I16),
            DType::I32 => f64::from(G_I32),
            DType::F16 => f64::from(f16_bits_to_f32(G_F16)),
            DType::F32 => f64::from(G_F32),
        };
        for row in 0..cap {
            for col in 0..w {
                let v = buf.cell(a, 0, row, col);
                if row < count {
                    assert_ne!(v, garbage, "stale garbage at {a:?} row {row} col {col}");
                } else {
                    assert_eq!(v, 0.0, "padding not zeroed at {a:?} row {row} col {col}");
                }
            }
        }
    }
    let rows_written = obs.counts[3] as usize;
    assert!(rows_written > 0);
}
