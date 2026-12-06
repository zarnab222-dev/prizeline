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
            unknown_opponent_rate: (1, 2),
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
                assert_eq!(defs(&a.own_deck_known_top), pv.own_deck_known_top);
                assert_eq!(defs(&a.opp_deck_known_top), pv.opp_deck_known_top);
                assert_eq!(defs(&a.own_pending_top), pv.own_pending_top);
                assert_eq!(defs(&a.own_deck_known_multiset), pv.own_deck_known_multiset);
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
                // F1a names only cards the chooser knows at the top of a deck, in order.
                let vis = game.st.visible_card_refs(&game.spec, chooser, &game.ext);
                let known: Vec<i32> = vis
                    .own_deck_known_top
                    .iter()
                    .chain(&vis.opp_deck_known_top)
                    .map(|r| r.ext_id)
                    .collect();
                let named: Vec<i32> =
                    f1a_card_ids(&oa, f1a_col, f1a_w).into_iter().filter(|&id| id != 0).collect();
                assert_eq!(named, known, "F1a carries anonymous rows plus known deck tops only");
                f1b_rows_seen += oa.counts[3];
                checks += 1;
            }
            game.random_step();
        }
    }
    assert!(checks > 2_000, "too few noninterference checks: {checks}");
    assert!(f1b_rows_seen > 10_000);
}

#[test]
fn shuffle_transitions_preserve_opponent_view_noninterference() {
    let mut shuffle_checks = 0usize;
    for g in 0..32u64 {
        let mut game = Game::new(0x540F_F1E0 + g);
        let mut step = 0usize;
        while game.running() && step < MAX_STEPS {
            step += 1;
            let legal = game.st.legal_actions(&game.spec);
            if legal.is_empty() {
                break;
            }
            let idx = ((g.wrapping_mul(31) ^ step as u64) as usize) % legal.len();
            let act = legal.as_slice()[idx];
            let mut out = game.st.apply_action(&game.spec, act).unwrap();
            while let prizeline_core::StepOutcome::Chance { spec: chance_spec, outcomes } = out {
                let choice = if outcomes <= 1 { 0 } else { (step as u16) % outcomes };
                let is_shuffle = outcomes == 1
                    && matches!(chance_spec, prizeline_core::ChanceSpec::MacroShuffle { .. });
                let mut perms = is_shuffle.then(|| {
                    [Seat::P0, Seat::P1].map(|viewer| {
                        (
                            viewer,
                            game.st.clone_with_permuted_hidden(
                                &game.spec,
                                viewer,
                                g * 9_973 + step as u64 * 2 + viewer as u64,
                            ),
                        )
                    })
                });
                out = game.st.apply_chance(&game.spec, choice).unwrap();
                if let Some(perms) = perms.as_mut() {
                    for (viewer, perm) in perms.iter_mut() {
                        perm.apply_chance(&game.spec, choice).unwrap();
                        perm.verify_invariants().unwrap();
                        let a = game.st.player_view(&game.spec, *viewer);
                        let b = perm.player_view(&game.spec, *viewer);
                        let opp = viewer.opponent() as usize;
                        assert_eq!(
                            (
                                &a.phase,
                                &a.prompt_kind,
                                &a.opp_hand_len,
                                &a.opp_revealed_hand,
                                &a.opp_deck_len,
                                &a.opp_deck_known_top,
                                &a.opp_deck_known_bottom_groups,
                                &a.known_prizes[opp],
                                &a.known_prize_groups[opp],
                                &a.public_events,
                                &a.board,
                            ),
                            (
                                &b.phase,
                                &b.prompt_kind,
                                &b.opp_hand_len,
                                &b.opp_revealed_hand,
                                &b.opp_deck_len,
                                &b.opp_deck_known_top,
                                &b.opp_deck_known_bottom_groups,
                                &b.known_prizes[opp],
                                &b.known_prize_groups[opp],
                                &b.public_events,
                                &b.board,
                            ),
                            "shuffle-transition leak g{g} s{step} {viewer:?} {chance_spec:?}"
                        );
                        shuffle_checks += 1;
                    }
                }
            }
        }
    }
    assert!(shuffle_checks > 50, "too few shuffle checks: {shuffle_checks}");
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

/// Canary 4 (paired roots): during setup the only difference between two worlds
/// is whether the opponent's concealed face-down Basic carries a both-players
/// zero-retreat passive. Every viewer-visible value, including the viewer's own
/// displayed retreat cost, must be identical.
#[test]
fn canary_concealed_setup_passive_cannot_change_visible_retreat_cost() {
    use prizeline_core::{BoardFilter, MatchState, PassiveEffect, StepOutcome, active_slot};
    use prizeline_env::fixtures::{
        FX_BASIC_WATER, deck_fire, deck_water, match_decks, synthetic_card_pool, synthetic_vocab,
    };
    use prizeline_env::{ObsPacker, SchemaDescriptor};

    let mut pool = synthetic_card_pool();
    pool.card_defs[FX_BASIC_WATER.0 as usize].passive = PassiveEffect::ZeroRetreatForBoardFilter {
        filter: BoardFilter::Any,
        both_players: true,
    };
    let n_defs = pool.card_defs.len();
    let packers = modes().map(|m| {
        ObsPacker::new(
            SchemaDescriptor::reference_v4(),
            synthetic_vocab(),
            n_defs,
            m,
            ActionAdapter::DittoCompat,
        )
        .expect("packer")
    });
    let mut paired = 0usize;
    for g in 0..40u64 {
        let (a, b) = if g % 2 == 0 { (deck_fire(), deck_water()) } else { (deck_water(), deck_fire()) };
        let spec = pool.match_spec(&match_decks(&a, &b)).expect("spec");
        let ext = {
            let mut e = [0i32; prizeline_core::MAX_CARDS];
            for (c, x) in e.iter_mut().enumerate().take(spec.card_count as usize) {
                *x = prizeline_env::fixtures::base_ext(spec.card_to_def[c].0);
            }
            e
        };
        let mut st = MatchState::new_initial(&spec, 0xC0FFEE + g, 0, Seat::from_u8((g / 2 % 2) as u8));
        let mut out = st.advance(&spec);
        let mut ctr = 0u64;
        while matches!(out, StepOutcome::Chance { .. } | StepOutcome::Decision { .. }) && ctr < 64 {
            if let StepOutcome::Chance { .. } = out {
                out = st.sample_chance(&spec).expect("chance").1;
                continue;
            }
            let viewer = st.chooser();
            let opp = viewer.opponent();
            let vis = st.visible_card_refs(&spec, viewer, &ext);
            let own_act = active_slot(viewer);
            let concealed_opp_root =
                vis.board[active_slot(opp)].as_ref().is_some_and(|s| s.root.is_none());
            if concealed_opp_root && vis.board[own_act].as_ref().is_some_and(|s| s.root.is_some()) {
                let concealed_def = |w: &MatchState| {
                    w.visible_card_refs(&spec, opp, &ext).board[active_slot(opp)]
                        .as_ref()
                        .and_then(|s| s.root)
                        .map(|r| r.def_id)
                };
                let mut worlds = vec![st.snapshot()];
                for ps in 0..96u64 {
                    let w = st.clone_with_permuted_hidden(&spec, viewer, ps);
                    w.verify_invariants().expect("permuted invariants");
                    worlds.push(w);
                }
                let has = |want: bool| {
                    worlds.iter().any(|w| (concealed_def(w) == Some(FX_BASIC_WATER)) == want)
                };
                if has(true) && has(false) {
                    paired += 1;
                    let cost = st.effective_retreat_cost(&spec, own_act);
                    for w in &worlds {
                        assert_eq!(
                            w.effective_retreat_cost(&spec, own_act),
                            cost,
                            "concealed opposing passive changed the viewer's retreat cost (g{g})"
                        );
                        for p in &packers {
                            let key = MaskKey { seed: g, seat: viewer as u32, dec_idx: ctr };
                            let enc = |x: &MatchState| {
                                p.encode_as(x, &spec, &ext, viewer, AdapterState::Idle, key, ctr as u32)
                            };
                            assert_eq!(enc(&st), enc(w), "concealed setup passive leaked (g{g})");
                        }
                    }
                }
            }
            let legal = st.legal_actions(&spec);
            ctr += 1;
            let idx = (common::mix(g, ctr) % legal.len() as u64) as usize;
            out = st.apply_action(&spec, legal.as_slice()[idx]).expect("legal");
        }
    }
    assert!(paired > 0, "no paired setup roots exercised the concealed passive");
}
