//! Pre-registered bit-exact parity guardrails for the v0.3 byte-reduction campaign
//! (`docs/BENCHMARKS.md` §2). Goldens were measured on unmodified `cb5160f`; any
//! change to encoded bytes, padding, binary16 bits, integer clamping, record
//! layout, or `infoset_hash` must fail here, never be re-blessed silently.

mod common;

use std::collections::{BTreeSet, HashMap};
use std::sync::Arc;

use common::{BIG_CAPS, Game, buffers, make_pool, mix, packer, policy, slot_decks, slot_seed};
use prizeline_core::{PromptKind, Seat};
use prizeline_env::fixtures::{synthetic_card_pool, synthetic_vocab};
use prizeline_env::obs::{f32_to_f16_bits, rec};
use prizeline_env::{
    ActionAdapter, AdapterState, ArrayId, Cells, DType, EncodedObs, Family, LiveMaskConfig,
    ObsMode, OutBuffers, PoolConfig, SchemaDescriptor, SearchPool, SlotRecord, StepInputs,
};

fn modes() -> [ObsMode; 2] {
    [
        ObsMode::NativePlayerView,
        ObsMode::ServedLiveMasked(LiveMaskConfig::default()),
    ]
}

/// Raw cell bits of batch row `b` of `a`, rows `[from_row, cap)`.
fn tail_bits(buf: &OutBuffers, a: ArrayId, b: usize, from_row: usize) -> Vec<u32> {
    let w = buf.widths[a as usize] as usize;
    let cap = buf.row_caps[a.family() as usize] as usize;
    let r = (b * cap + from_row) * w..(b + 1) * cap * w;
    let k = ArrayId::ALL[..a as usize]
        .iter()
        .filter(|x| x.dtype() == a.dtype())
        .count();
    match a.dtype() {
        DType::I8 => buf.i8s[k][r].iter().map(|&v| u32::from(v as u8)).collect(),
        DType::I16 => buf.i16s[k][r]
            .iter()
            .map(|&v| u32::from(v as u16))
            .collect(),
        DType::I32 => buf.i32s[k][r].iter().map(|&v| v as u32).collect(),
        DType::F16 => buf.f16s[k][r].iter().map(|&v| u32::from(v)).collect(),
        DType::F32 => buf.f32s[k][r].iter().map(|v| v.to_bits()).collect(),
    }
}

/// Assert every padding cell `[count, cap)` of every array of every active row is
/// bit-zero. Returns how many active rows had stale non-zero bits in that region
/// in `prev` (the same buffer before this call), i.e. how often zeroing mattered.
fn assert_padding_zero(buf: &OutBuffers, prev: &OutBuffers, active: usize, ctx: &str) -> usize {
    let mut stale = 0;
    for b in 0..active {
        let mut hit = false;
        for a in ArrayId::ALL {
            let rows = buf.family_count[b * Family::COUNT + a.family() as usize] as usize;
            let pad = tail_bits(buf, a, b, rows);
            assert!(
                pad.iter().all(|&v| v == 0),
                "{ctx}: stale padding in {a:?} row {b}"
            );
            hit |= tail_bits(prev, a, b, rows).iter().any(|&v| v != 0);
        }
        stale += usize::from(hit);
    }
    stale
}

fn fold(xs: impl IntoIterator<Item = u64>) -> u64 {
    xs.into_iter().fold(0x9A21_7E00, mix)
}

// ---------------------------------------------------------------------------
// 1. VecEnvPool.
// ---------------------------------------------------------------------------

const POOL_SLOTS: usize = 16;
const POOL_TICKS: usize = 24;
/// `(fold of per-tick OutBuffers::digest(), fold of per-tick slot/record/row digests)`
/// per mode (`NativePlayerView`, `ServedLiveMasked`), measured on `cb5160f`.
const POOL_GOLDEN: [(u64, u64); 2] = [
    (0x75b3_72d5_01a0_47a6, 0x9adc_5858_7a04_f500),
    (0x894f_cc35_5b33_d76d, 0x6063_31cc_f862_ced7),
];

struct PoolRun {
    /// Per tick, per group: `OutBuffers::digest()`.
    digests: Vec<u64>,
    /// Per tick: every slot's `(slot, record hash, row_digest or 0)`, slot order.
    rows: Vec<Vec<(usize, u64, u64)>>,
    stale: usize,
    refills: usize,
    shrinks: usize,
}

/// Next step per group: `(actions, refill slots, refill defs, refill exts, refill seeds)`.
type Plan = (Vec<i32>, Vec<u32>, Vec<u16>, Vec<i32>, Vec<u64>);

fn run_pool(mode: ObsMode, workers: usize, groups: u8) -> PoolRun {
    let mut c = PoolConfig::new(POOL_SLOTS, workers);
    (c.n_groups, c.obs_mode, c.ctde_priv, c.decision_limit) = (groups, mode, true, 9);
    let mut pool = make_pool(c);
    let gids: Vec<i32> = if groups == 1 { vec![-1] } else { vec![0, 1] };
    let ranges: Vec<_> = gids.iter().map(|&g| pool.group_range(g).unwrap()).collect();
    let mut bufs: Vec<_> = ranges
        .iter()
        .map(|(lo, hi)| buffers(hi - lo, BIG_CAPS, true))
        .collect();
    let mut games = [0u64; POOL_SLOTS];
    let mut run = PoolRun {
        digests: vec![],
        rows: vec![],
        stale: 0,
        refills: 0,
        shrinks: 0,
    };
    let mut pending: Vec<Plan> = vec![Plan::default(); gids.len()];
    for tick in 0..=POOL_TICKS {
        let mut rows = Vec::new();
        for (gi, &g) in gids.iter().enumerate() {
            let prev = bufs[gi].clone();
            let meta = if tick == 0 {
                pool.encode_sync(g, &mut bufs[gi].view())
                    .expect("encode_sync")
            } else {
                let mut fin = Vec::new();
                pool.wait_group(g, &mut fin, &mut bufs[gi].view())
                    .expect("wait_group")
            };
            bufs[gi].take_meta(meta);
            let buf = &bufs[gi];
            let active = meta.active_count as usize;
            run.stale += assert_padding_zero(buf, &prev, active, &format!("pool t{tick} g{g}"));
            run.shrinks += (0..active.min(prev.meta.active_count as usize) * Family::COUNT)
                .filter(|&i| buf.family_count[i] < prev.family_count[i])
                .count();
            run.digests.push(buf.digest());
            let (lo, hi) = ranges[gi];
            let mut p = (vec![-1; hi - lo], vec![], vec![], vec![], vec![]);
            for local in 0..hi - lo {
                let slot = lo + local;
                let mut r = buf.record(local);
                let b = r[rec::BATCH_ROW];
                r[rec::BATCH_ROW] = 0;
                let row = if b >= 0 {
                    buf.row_digest(b as usize)
                } else {
                    0
                };
                rows.push((slot, fold(r.iter().map(|&v| u64::from(v as u32))), row));
                if r[rec::LIVE] == 1 && (slot + tick) % 5 != 0 {
                    p.0[local] = policy(slot, r[rec::DECISION_INDEX], r[rec::VISIBLE_COUNT]);
                } else if r[rec::TERMINAL] == 1 {
                    games[slot] += 1;
                    let (d, e) = slot_decks(slot, games[slot]);
                    p.1.push(slot as u32);
                    p.2.extend(d);
                    p.3.extend(e);
                    p.4.push(slot_seed(slot, games[slot]));
                    run.refills += 1;
                }
            }
            pending[gi] = p;
        }
        rows.sort_unstable();
        run.rows.push(rows);
        if tick == POOL_TICKS {
            break;
        }
        for (gi, &g) in gids.iter().enumerate() {
            let p = &pending[gi];
            let inputs = StepInputs {
                actions: &p.0,
                refill_slots: &p.1,
                refill_decks_def: &p.2,
                refill_decks_ext: &p.3,
                refill_seeds: &p.4,
            };
            pool.submit_step_and_encode(g, &inputs, p.0.len())
                .expect("submit");
        }
    }
    run
}

#[test]
fn vec_env_pool_golden_bit_exact_parity() {
    for (mode, golden) in modes().into_iter().zip(POOL_GOLDEN) {
        let a = run_pool(mode, 4, 1);
        assert!(
            a.refills >= POOL_SLOTS,
            "{mode:?}: too few refills ({})",
            a.refills
        );
        assert!(
            a.stale > 0 && a.shrinks > 0,
            "{mode:?}: buffer reuse never shrank a row"
        );
        let got = (
            fold(a.digests.iter().copied()),
            fold(
                a.rows
                    .iter()
                    .flatten()
                    .map(|&(s, r, d)| mix(mix(s as u64, r), d)),
            ),
        );
        assert_eq!(
            got, golden,
            "{mode:?}: pool golden drifted, got ({:#018x}, {:#018x})",
            got.0, got.1
        );
        let sync1 = run_pool(mode, 1, 1);
        assert_eq!(
            sync1.digests, a.digests,
            "{mode:?}: 1 vs 4 workers OutBuffers bytes"
        );
        let async2 = run_pool(mode, 4, 2);
        for (t, (x, y)) in a.rows.iter().zip(&async2.rows).enumerate() {
            assert_eq!(
                x, y,
                "{mode:?}: 1-group vs 2-group async rows diverge at tick {t}"
            );
        }
    }
}

// ---------------------------------------------------------------------------
// 2. SearchPool::step_many.
// ---------------------------------------------------------------------------

const SEARCH_LANES: usize = 16;
const SEARCH_STEPS: u64 = 40;
/// `(fold of record hashes, fold of OutBuffers::digest())` per mode, on `cb5160f`.
const SEARCH_GOLDEN: [(u64, u64); 2] = [
    (0x4e56_ae7b_8249_0733, 0x51b1_6a81_94ee_f538),
    (0x4e56_ae7b_8249_0733, 0xbae5_6a42_ab87_ddec),
];

struct SearchRun {
    recs: Vec<u64>,
    digests: Vec<u64>,
    stale: usize,
    honest_rows: [usize; 2],
}

fn run_search(mode: ObsMode, threads: usize) -> SearchRun {
    let mut sp = SearchPool::new_with_threads(
        synthetic_card_pool(),
        SchemaDescriptor::reference_v4(),
        synthetic_vocab(),
        ActionAdapter::DittoCompat,
        mode,
        threads,
    )
    .unwrap();
    let roots: Vec<i64> = (0..6u64)
        .map(|g| {
            let mut game = Game::new(0x5EA2 + g);
            for _ in 0..g * 9 {
                game.random_step();
            }
            sp.insert_root(
                1,
                game.st,
                Arc::clone(&game.spec),
                game.ext,
                AdapterState::Idle,
            )
        })
        .collect();
    let mut nodes: Vec<i64> = (0..SEARCH_LANES).map(|l| roots[l % roots.len()]).collect();
    let mut buf = buffers(SEARCH_LANES, BIG_CAPS, false);
    let mut run = SearchRun {
        recs: vec![],
        digests: vec![],
        stale: 0,
        honest_rows: [0; 2],
    };
    for step in 0..SEARCH_STEPS {
        // Lane count shrinks and regrows so later calls emit fewer rows into reused buffers.
        let lanes = SEARCH_LANES - 4 * (step % 4) as usize;
        let mut actions = Vec::with_capacity(lanes);
        for (l, &id) in nodes[..lanes].iter().enumerate() {
            let visible = sp.get_legal_actions(id).unwrap().visible_count() as u64;
            let r = mix(l as u64, step);
            actions.push(if visible == 0 || r.is_multiple_of(7) {
                -1
            } else {
                (r % visible) as i32
            });
        }
        let honest: Vec<bool> = (0..lanes)
            .map(|l| (l as u64 + step).is_multiple_of(2))
            .collect();
        let nonces: Vec<u64> = (0..lanes)
            .map(|l| mix(0xC0, step * 64 + (l / 2) as u64))
            .collect();
        let prev = buf.clone();
        let (recs, meta) = {
            let mut v = buf.view();
            let recs = sp
                .step_many(&nodes[..lanes], &actions, &honest, &nonces, Some(&mut v))
                .expect("step_many");
            (recs, v.meta)
        };
        buf.take_meta(meta);
        let active = recs.iter().filter(|r| r.batch_row >= 0).count();
        assert_eq!(meta.active_count as usize, active);
        run.stale += assert_padding_zero(&buf, &prev, active, &format!("search s{step}"));
        for (l, r) in recs.iter().enumerate() {
            if r.batch_row >= 0 {
                run.honest_rows[usize::from(honest[l])] += 1;
            }
            run.recs.push(fold(
                [
                    r.status,
                    r.terminal,
                    r.winner,
                    r.select_player,
                    r.option_count,
                    r.can_submit,
                    r.batch_row,
                    r.turn,
                    r.context,
                ]
                .map(|v| u64::from(v as u32))
                .into_iter()
                .chain([r.child_id as u64]),
            ));
            // Terminal children restart from a root; others continue the rollout.
            nodes[l] = if r.terminal == 1 {
                roots[(l + step as usize) % roots.len()]
            } else {
                r.child_id
            };
        }
        run.digests.push(buf.digest());
    }
    run
}

#[test]
fn search_pool_golden_bit_exact_parity_and_padding_zero() {
    for (mode, golden) in modes().into_iter().zip(SEARCH_GOLDEN) {
        let a = run_search(mode, 1);
        assert!(
            a.stale > 0,
            "{mode:?}: buffer reuse never left stale padding to clear"
        );
        assert!(
            a.honest_rows.iter().all(|&n| n > 0),
            "{mode:?}: honest mix {:?}",
            a.honest_rows
        );
        let got = (
            fold(a.recs.iter().copied()),
            fold(a.digests.iter().copied()),
        );
        assert_eq!(
            got, golden,
            "{mode:?}: search golden drifted, got ({:#018x}, {:#018x})",
            got.0, got.1
        );
        let b = run_search(mode, 4);
        assert_eq!(
            (&a.recs, &a.digests),
            (&b.recs, &b.digests),
            "{mode:?}: 1 vs 4 threads"
        );
    }
}

// ---------------------------------------------------------------------------
// 3. PlayerView::infoset_hash.
// ---------------------------------------------------------------------------

/// Fold of every `(game, step, seat, infoset_hash)`, measured on `cb5160f`.
const INFOSET_GOLDEN: u64 = 0xac07_1e98_c332_7af1;

#[test]
fn player_view_infoset_hash_golden_and_noninterference_prereg() {
    let mut acc = 0u64;
    let mut kinds = BTreeSet::new();
    let (mut checks, mut permuted) = (0usize, 0usize);
    for g in 0..6u64 {
        let mut game = Game::new(0x1F05 + g);
        let mut step = 0u64;
        while game.running() && step < 250 {
            for seat in [Seat::P0, Seat::P1] {
                let pv = game.st.player_view(&game.spec, seat);
                let h = pv.infoset_hash();
                kinds.insert(pv.prompt_kind as u8);
                acc = mix(mix(mix(mix(acc, g), step), seat as u64), h);
                let perm = game
                    .st
                    .clone_with_permuted_hidden(&game.spec, seat, mix(g, step));
                assert_eq!(
                    perm.player_view(&game.spec, seat).infoset_hash(),
                    h,
                    "g{g} s{step} {seat:?}"
                );
                permuted += usize::from(
                    perm.canonical_hash(&game.spec, false)
                        != game.st.canonical_hash(&game.spec, false),
                );
                checks += 1;
            }
            step += 1;
            game.random_step();
        }
    }
    for k in [
        PromptKind::SetupActive,
        PromptKind::SetupBench,
        PromptKind::MainAction,
        PromptKind::ChooseDeckSearchCard,
    ] {
        assert!(
            kinds.contains(&(k as u8)),
            "prompt {k:?} never reached: {kinds:?}"
        );
    }
    assert!(
        checks > 1_000 && permuted * 2 > checks,
        "{checks} checks, {permuted} permuted"
    );
    assert_eq!(
        acc, INFOSET_GOLDEN,
        "infoset golden drifted, got {acc:#018x}"
    );
}

// ---------------------------------------------------------------------------
// 4. binary16 rounding and integer clamping through assembly.
// ---------------------------------------------------------------------------

/// Independent round-to-nearest-even binary16 reference (exhaustive search over
/// finite halves), so it shares no code with `f32_to_f16_bits`.
fn ref_f16(x: f32) -> u16 {
    let sign = if x.is_sign_negative() { 0x8000 } else { 0 };
    if x.is_nan() {
        return sign | 0x7E00;
    }
    let ax = f64::from(x.abs());
    if ax >= 65520.0 {
        return sign | 0x7C00;
    }
    let val = |h: u16| {
        let (e, m) = (i32::from(h >> 10), f64::from(h & 0x3FF));
        if e == 0 {
            m * 2f64.powi(-24)
        } else {
            (1024.0 + m) * 2f64.powi(e - 25)
        }
    };
    let best = (0..0x7C00u16)
        .min_by(|&p, &q| {
            let (dp, dq) = ((val(p) - ax).abs(), (val(q) - ax).abs());
            dp.total_cmp(&dq).then((p & 1).cmp(&(q & 1)))
        })
        .unwrap();
    sign | best
}

#[test]
fn obs_packer_all_dtypes_and_f16_rounding_edges() {
    let pinned: [(f32, u16); 16] = [
        (0.0, 0x0000),
        (-0.0, 0x8000),
        (1.0, 0x3C00),
        (-1.0, 0xBC00),
        (0.1, 0x2E66),
        (1.0 / 3.0, 0x3555),
        (65504.0, 0x7BFF),
        (65520.0, 0x7C00),
        (2049.0, 0x6800),
        (2051.0, 0x6802),
        (2f32.powi(-25), 0x0000),
        (3.0 * 2f32.powi(-25), 0x0002),
        (-(2f32.powi(-24)), 0x8001),
        (2f32.powi(-14), 0x0400),
        (f32::NEG_INFINITY, 0xFC00),
        (f32::NAN, 0x7E00),
    ];
    let mut floats: Vec<f32> = pinned.iter().map(|p| p.0).collect();
    // Damage / HP fractions and near-tie values the encoder emits in practice.
    floats.extend((1..=34).map(|k| k as f32 * 10.0 / 340.0));
    floats.extend([
        1023.0 * 2f32.powi(-24),
        1e-8,
        1e-5,
        -1e-5,
        2048.5,
        65519.0,
        f32::INFINITY,
        0.5 + 2f32.powi(-12),
    ]);
    for &(x, h) in &pinned {
        assert_eq!(ref_f16(x), h, "reference self-check {x:e}");
    }
    let want_f16: HashMap<u32, u16> = floats.iter().map(|x| (x.to_bits(), ref_f16(*x))).collect();
    for &x in &floats {
        assert_eq!(
            f32_to_f16_bits(x),
            want_f16[&x.to_bits()],
            "f16 bits of {x:e} ({:#010x})",
            x.to_bits()
        );
    }
    let ints = [
        i32::MIN,
        -32769,
        -32768,
        -129,
        -128,
        -1,
        0,
        1,
        127,
        128,
        255,
        32767,
        32768,
        i32::MAX,
    ];

    let p = packer(ObsMode::NativePlayerView, ActionAdapter::DittoCompat);
    let widths = p.widths();
    let obs = |counts: [u32; 6], salt: usize| EncodedObs {
        counts,
        native_seq_rows: 0,
        cells: ArrayId::ALL
            .iter()
            .map(|&a| {
                let n = counts[a.family() as usize] as usize * widths[a as usize] as usize;
                if a.dtype().is_float() {
                    Cells::Float((0..n).map(|i| floats[(i + salt) % floats.len()]).collect())
                } else {
                    Cells::Int((0..n).map(|i| ints[(i + salt) % ints.len()]).collect())
                }
            })
            .collect(),
    };
    let big = obs([3, 4, 5, 4, 5, 3], 0);
    let small = obs([1, 2, 1, 0, 2, 1], 7);
    let mut buf = buffers(2, BIG_CAPS, false);
    // Poison every cell so a writer that skips zeroing the padding is caught.
    buf.i8s.iter_mut().flatten().for_each(|v| *v = -1);
    buf.i16s.iter_mut().flatten().for_each(|v| *v = -1);
    buf.i32s.iter_mut().flatten().for_each(|v| *v = -1);
    buf.f16s.iter_mut().flatten().for_each(|v| *v = 0x7E00);
    buf.f32s.iter_mut().flatten().for_each(|v| *v = f32::NAN);
    let prev = buf.clone();
    let recs = [SlotRecord {
        live: 1,
        ..SlotRecord::default()
    }; 2];
    let meta = p
        .assemble(
            &recs,
            &[(0, Seat::P0, &big), (1, Seat::P1, &small)],
            &mut buf.view(),
        )
        .expect("assemble");
    buf.take_meta(meta);
    assert_eq!(assert_padding_zero(&buf, &prev, 2, "assemble"), 2);
    for (b, o) in [&big, &small].into_iter().enumerate() {
        for a in ArrayId::ALL {
            let n = o.counts[a.family() as usize] as usize * widths[a as usize] as usize;
            let got = &tail_bits(&buf, a, b, 0)[..n];
            let want: Vec<u32> = match (&o.cells[a as usize], a.dtype()) {
                (Cells::Int(c), DType::I8) => c
                    .iter()
                    .map(|&v| u32::from(v.clamp(-128, 127) as i8 as u8))
                    .collect(),
                (Cells::Int(c), DType::I16) => c
                    .iter()
                    .map(|&v| u32::from(v.clamp(-32768, 32767) as i16 as u16))
                    .collect(),
                (Cells::Int(c), _) => c.iter().map(|&v| v as u32).collect(),
                (Cells::Float(c), DType::F16) => c
                    .iter()
                    .map(|v| u32::from(want_f16[&v.to_bits()]))
                    .collect(),
                (Cells::Float(c), _) => c.iter().map(|v| v.to_bits()).collect(),
            };
            assert_eq!(got, &want[..], "row {b} {a:?}");
        }
    }
}
