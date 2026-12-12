//! `VecEnvPool` determinism, async lane groups, and error-path contracts.

mod common;

use common::{BIG_CAPS, buffers, make_pool, mix, policy, slot_decks, slot_seed};
use prizeline_core::{CardDefId, Seat};
use prizeline_env::fixtures::synthetic_vocab;
use prizeline_env::obs::rec;
use prizeline_env::{
    EnvError, FinishedGame, GroupState, OutBuffers, OutMeta, PoolConfig, StepInputs, VecEnvPool,
};

const N: usize = 24;

/// Drives every lane group of a pool with the deterministic test policy and
/// folds each slot's observation stream into a per-slot hash chain.
struct Driver {
    pool: VecEnvPool,
    groups: Vec<i32>,
    bufs: Vec<OutBuffers>,
    games: Vec<u64>,
    chains: Vec<u64>,
    finished: Vec<FinishedGame>,
    refills_left: usize,
}

struct Pending {
    actions: Vec<i32>,
    refill_slots: Vec<u32>,
    defs: Vec<u16>,
    exts: Vec<i32>,
    seeds: Vec<u64>,
}

impl Pending {
    fn inputs(&self) -> StepInputs<'_> {
        StepInputs {
            actions: &self.actions,
            refill_slots: &self.refill_slots,
            refill_decks_def: &self.defs,
            refill_decks_ext: &self.exts,
            refill_seeds: &self.seeds,
        }
    }
}

fn record_hash(mut r: [i32; rec::WIDTH]) -> u64 {
    r[rec::BATCH_ROW] = 0;
    r.iter().fold(0x1234_5678, |h, &v| mix(h, v as u32 as u64))
}

impl Driver {
    fn new(cfg: PoolConfig) -> Self {
        let pool = make_pool(cfg);
        let groups: Vec<i32> = if cfg.n_groups == 1 { vec![-1] } else { vec![0, 1] };
        let bufs = groups
            .iter()
            .map(|&g| {
                let (lo, hi) = pool.group_range(g).unwrap();
                buffers(hi - lo, BIG_CAPS, cfg.ctde_priv)
            })
            .collect();
        Self {
            pool,
            groups,
            bufs,
            games: vec![0; N],
            chains: vec![0; N],
            finished: Vec::new(),
            refills_left: 1_000,
        }
    }

    fn gi(&self, g: i32) -> usize {
        self.groups.iter().position(|&x| x == g).unwrap()
    }

    /// Fold group `g`'s freshly assembled batch into the chains and plan its
    /// next step.
    fn absorb(&mut self, g: i32, meta: OutMeta) -> Pending {
        let gi = self.gi(g);
        self.bufs[gi].take_meta(meta);
        let (lo, hi) = self.pool.group_range(g).unwrap();
        let mut p = Pending {
            actions: vec![-1; hi - lo],
            refill_slots: Vec::new(),
            defs: Vec::new(),
            exts: Vec::new(),
            seeds: Vec::new(),
        };
        let buf = &self.bufs[gi];
        let mut live = 0;
        for local in 0..hi - lo {
            let slot = lo + local;
            let r = buf.record(local);
            let mut h = record_hash(r);
            if r[rec::LIVE] == 1 {
                live += 1;
                let b = r[rec::BATCH_ROW] as usize;
                assert_eq!(buf.active_slots[b], slot as i64);
                assert_eq!(buf.acting_seats[b], i64::from(r[rec::SELECT_PLAYER]));
                h ^= buf.row_digest(b);
                assert!(r[rec::VISIBLE_COUNT] >= 1);
                p.actions[local] = policy(slot, r[rec::DECISION_INDEX], r[rec::VISIBLE_COUNT]);
            } else if r[rec::TERMINAL] == 1 && self.refills_left > 0 {
                self.refills_left -= 1;
                self.games[slot] += 1;
                let (d, e) = slot_decks(slot, self.games[slot]);
                p.refill_slots.push(slot as u32);
                p.defs.extend(d);
                p.exts.extend(e);
                p.seeds.push(slot_seed(slot, self.games[slot]));
            }
            self.chains[slot] = mix(self.chains[slot], h);
        }
        assert_eq!(meta.active_count, live);
        p
    }

    fn encode(&mut self, g: i32) -> Pending {
        let gi = self.gi(g);
        let meta = {
            let mut v = self.bufs[gi].view();
            self.pool.encode_sync(g, &mut v).expect("encode_sync")
        };
        self.absorb(g, meta)
    }

    fn submit(&mut self, g: i32, p: &Pending) {
        let (lo, hi) = self.pool.group_range(g).unwrap();
        self.pool
            .submit_step_and_encode(g, &p.inputs(), hi - lo)
            .expect("submit");
    }

    fn wait(&mut self, g: i32) -> Pending {
        let gi = self.gi(g);
        let mut fin = Vec::new();
        let meta = {
            let mut v = self.bufs[gi].view();
            self.pool.wait_group(g, &mut fin, &mut v).expect("wait_group")
        };
        self.finished.extend(fin);
        self.absorb(g, meta)
    }

    /// 1-group: submit/wait. 2-group: submit0, submit1, wait0, wait1.
    fn run(mut self, ticks: usize) -> (Vec<u64>, Vec<FinishedGame>) {
        let mut pend: Vec<Pending> = self.groups.clone().into_iter().map(|g| self.encode(g)).collect();
        for _ in 0..ticks {
            for (k, g) in self.groups.clone().into_iter().enumerate() {
                self.submit(g, &pend[k]);
                assert_eq!(self.pool.group_state(g).unwrap(), GroupState::SteppingInFlight);
            }
            for (k, g) in self.groups.clone().into_iter().enumerate() {
                pend[k] = self.wait(g);
            }
        }
        // R3: step refills bind to the same registry as the initial reset.
        let first = self.pool.snapshot_slot(0).unwrap().spec;
        for s in 1..N {
            assert!(self.pool.snapshot_slot(s).unwrap().spec.same_registry(&first));
        }
        self.finished.sort_by_key(|f| (f.slot, f.seed));
        (self.chains, self.finished)
    }
}

fn cfg(workers: usize, groups: u8) -> PoolConfig {
    let mut c = PoolConfig::new(N, workers);
    c.n_groups = groups;
    c.decision_limit = 150;
    c
}

#[test]
fn trace_hash_identical_across_1_8_12_workers_and_async_groups() {
    let (ref_chains, ref_fin) = Driver::new(cfg(1, 1)).run(200);
    assert!(ref_fin.len() >= N, "expected refills, got {} finished", ref_fin.len());
    assert!(ref_fin.iter().any(|f| f.censored) && ref_fin.iter().any(|f| !f.censored));
    for (w, g) in [(8, 1), (12, 1), (1, 2), (8, 2), (12, 2)] {
        let (chains, fin) = Driver::new(cfg(w, g)).run(200);
        assert_eq!(chains, ref_chains, "trace diverged with {w} workers, {g} groups");
        assert_eq!(fin, ref_fin, "finished games diverged with {w} workers, {g} groups");
    }
}

/// Stress: 2 groups, many workers, interleaved encode_sync on the idle group
/// while the other is in flight; must match the plain 1-group trace.
#[test]
fn two_group_async_stress_with_interleaved_encode_sync() {
    let (ref_chains, ref_fin) = Driver::new(cfg(3, 1)).run(120);
    let mut d = Driver::new(cfg(7, 2));
    let mut p0 = d.encode(0);
    let mut p1 = d.encode(1);
    let mut extra = [0u64; N];
    for t in 0..120 {
        d.submit(0, &p0);
        // Re-encoding an idle group while group 0 is in flight is pure.
        if t % 3 == 0 {
            let (lo, hi) = d.pool.group_range(1).unwrap();
            let mut b = buffers(hi - lo, BIG_CAPS, false);
            let meta = d.pool.encode_sync(1, &mut b.view()).expect("encode idle group");
            for local in 0..hi - lo {
                let r = b.record(local);
                if r[rec::LIVE] == 1 {
                    let row = r[rec::BATCH_ROW] as usize;
                    let br = d.bufs[1].record(local)[rec::BATCH_ROW] as usize;
                    assert_eq!(b.row_digest(row), d.bufs[1].row_digest(br));
                }
                extra[lo + local] += 1;
            }
            assert_eq!(meta.active_count, d.bufs[1].meta.active_count);
        }
        d.submit(1, &p1);
        assert_eq!(d.pool.encode_sync(0, &mut d.bufs[0].view()), Err(EnvError::Busy));
        if t % 2 == 0 {
            p1 = d.wait(1);
            p0 = d.wait(0);
        } else {
            p0 = d.wait(0);
            p1 = d.wait(1);
        }
    }
    assert!(extra.iter().sum::<u64>() > 0);
    d.finished.sort_by_key(|f| (f.slot, f.seed));
    assert_eq!(d.chains, ref_chains);
    assert_eq!(d.finished, ref_fin);
}

fn live_rows(buf: &OutBuffers) -> Vec<(i64, u64)> {
    (0..buf.meta.active_count as usize)
        .map(|b| (buf.active_slots[b], buf.row_digest(b)))
        .collect()
}

#[test]
fn buffer_too_small_commits_finished_and_recovers_via_encode_sync() {
    let mut c = cfg(4, 1);
    c.decision_limit = 12; // games finish quickly
    let mut a = Driver::new(c);
    let mut b = Driver::new(c);
    let mut pa = a.encode(-1);
    let mut pb = b.encode(-1);
    let mut tested = 0;
    for t in 0..30 {
        // Stagger slots with no-op ticks so finishes and live decisions mix.
        for (s, (x, y)) in pa.actions.iter_mut().zip(&mut pb.actions).enumerate() {
            if s % 4 > t {
                (*x, *y) = (-1, -1);
            }
        }
        a.submit(-1, &pa);
        b.submit(-1, &pb);
        pb = b.wait(-1);
        let mut small = buffers(N, [16, 18, 8, 2, 2, 40], false);
        let mut fin = vec![FinishedGame {
            slot: 999,
            winner: 0,
            censored: false,
            decisions: 0,
            seed: 0,
        }];
        let err = match a.pool.wait_group(-1, &mut fin, &mut small.view()) {
            // Every slot terminal this tick (synchronized censoring): nothing to encode.
            Ok(meta) => {
                assert_eq!((meta.active_count, b.bufs[0].meta.active_count), (0, 0));
                a.finished.extend(fin);
                a.bufs[0] = small.clone();
                pa = a.absorb(-1, meta);
                a.bufs[0] = buffers(N, BIG_CAPS, false);
                continue;
            }
            Err(e) => e,
        };
        let EnvError::BufferTooSmall { req_cap } = err else {
            panic!("expected BufferTooSmall, got {err:?}");
        };
        assert!(req_cap[3] > 2 || req_cap[4] > 2, "req_cap {req_cap:?}");
        assert!(req_cap.iter().zip(BIG_CAPS).all(|(r, c)| *r <= c));
        assert_eq!(a.pool.group_state(-1).unwrap(), GroupState::Idle);
        // Finished games committed (and the stale entry cleared).
        let tail = &b.finished[b.finished.len() - fin.len()..];
        assert_eq!(fin, tail);
        tested += usize::from(!fin.is_empty());
        a.finished.extend(fin);
        // Records are written even on BufferTooSmall.
        assert_eq!(small.records, b.bufs[0].records);
        // Retry encode with grown buffers; the step must not run again.
        pa = a.encode(-1);
        assert_eq!(live_rows(&a.bufs[0]), live_rows(&b.bufs[0]));
        assert_eq!(a.bufs[0].records, b.bufs[0].records);
    }
    assert_eq!(a.chains, b.chains);
    assert!(tested > 0, "no tick finished a game");
    let _ = pa;
}

#[test]
fn busy_and_group_id_contracts() {
    let mut d = Driver::new(cfg(3, 2));
    let p0 = d.encode(0);
    let p1 = d.encode(1);
    let (lo1, _) = d.pool.group_range(1).unwrap();
    d.submit(0, &p0);
    let (n0, inputs) = (p0.actions.len(), p0.inputs());
    assert_eq!(d.pool.submit_step_and_encode(0, &inputs, n0), Err(EnvError::Busy));
    assert_eq!(d.pool.encode_sync(0, &mut d.bufs[0].view()), Err(EnvError::Busy));
    let (dd, ee) = slot_decks(0, 9);
    assert_eq!(d.pool.reset_slot(0, &dd, &ee, 1), Err(EnvError::Busy));
    assert!(matches!(d.pool.snapshot_slot(0), Err(EnvError::Busy)));
    let (defs, exts, seeds) = common::reset_inputs(N);
    assert_eq!(d.pool.reset_all(&defs, &exts, &seeds), Err(EnvError::Busy));
    let mut fin = Vec::new();
    assert_eq!(
        d.pool.step_sync(0, &inputs, n0, &mut fin),
        Err(EnvError::Busy)
    );
    // The other group stays fully usable.
    assert!(d.pool.snapshot_slot(lo1).is_ok());
    d.pool.reset_slot(lo1, &dd, &ee, 5).expect("reset idle-group slot");
    let q = d.encode(1);
    d.submit(1, &q);
    // Wrong group ids.
    assert!(matches!(d.pool.group_state(-1), Err(EnvError::InvalidArg(_))));
    assert!(matches!(d.pool.group_state(2), Err(EnvError::InvalidArg(_))));
    let _ = d.wait(0);
    let _ = d.wait(1);
    // wait_group on an idle group.
    assert!(matches!(
        d.pool.wait_group(0, &mut fin, &mut d.bufs[0].view()),
        Err(EnvError::InvalidArg(_))
    ));
    let _ = p1;
    let mut one = make_pool(PoolConfig::new(4, 2));
    assert!(matches!(one.group_state(0), Err(EnvError::InvalidArg(_))));
    assert!(one.group_state(-1).is_ok());
    let mut b = buffers(4, BIG_CAPS, false);
    assert!(one.encode_sync(-1, &mut b.view()).is_ok());
}

#[test]
fn invalid_action_and_finished_cap_leave_state_untouched() {
    let mut d = Driver::new(cfg(2, 1));
    // Before any encode, no action index is valid.
    let mut acts = vec![-1; N];
    acts[0] = 0;
    assert_eq!(
        d.pool.submit_step_and_encode(-1, &StepInputs::actions_only(&acts), N),
        Err(EnvError::InvalidAction { slot: 0, action: 0 })
    );
    let p = d.encode(-1);
    let before: Vec<u64> = (0..N)
        .map(|s| {
            let snap = d.pool.snapshot_slot(s).unwrap();
            snap.state.canonical_hash(&snap.spec, true)
        })
        .collect();
    let vis = d.bufs[0].record(5)[rec::VISIBLE_COUNT];
    for bad in [vis, vis + 7, -2] {
        let mut a = p.actions.clone();
        a[5] = bad;
        assert_eq!(
            d.pool.submit_step_and_encode(-1, &StepInputs::actions_only(&a), N),
            Err(EnvError::InvalidAction { slot: 5, action: bad })
        );
        assert_eq!(d.pool.group_state(-1).unwrap(), GroupState::Idle);
    }
    // finished_cap below the group size is rejected before stepping.
    assert!(matches!(
        d.pool.submit_step_and_encode(-1, &p.inputs(), N - 1),
        Err(EnvError::InvalidArg(_))
    ));
    let mut fin = Vec::new();
    assert!(matches!(
        d.pool.step_sync(-1, &p.inputs(), N - 1, &mut fin),
        Err(EnvError::InvalidArg(_))
    ));
    // Wrong actions length.
    assert!(matches!(
        d.pool.submit_step_and_encode(-1, &StepInputs::actions_only(&p.actions[1..]), N),
        Err(EnvError::InvalidArg(_))
    ));
    // Refilling a live slot is rejected.
    let (dd, ee) = slot_decks(0, 3);
    let bad_refill = StepInputs {
        actions: &[-1; N],
        refill_slots: &[0],
        refill_decks_def: &dd,
        refill_decks_ext: &ee,
        refill_seeds: &[1],
    };
    assert!(matches!(
        d.pool.submit_step_and_encode(-1, &bad_refill, N),
        Err(EnvError::InvalidArg(_))
    ));
    let after: Vec<u64> = (0..N)
        .map(|s| {
            let snap = d.pool.snapshot_slot(s).unwrap();
            snap.state.canonical_hash(&snap.spec, true)
        })
        .collect();
    assert_eq!(before, after, "rejected calls mutated slot state");
    // The cached action map survives rejections: the original plan still works.
    d.submit(-1, &p);
    let _ = d.wait(-1);
    // step_sync path: valid after a fresh encode, then actions must be -1.
    let p = d.encode(-1);
    d.pool.step_sync(-1, &p.inputs(), N, &mut fin).expect("step_sync");
    assert!(matches!(
        d.pool.step_sync(-1, &p.inputs(), N, &mut fin),
        Err(EnvError::InvalidAction { .. })
    ));
}

#[test]
fn drop_while_both_groups_in_flight_drains_and_joins() {
    for workers in [1, 5] {
        let mut d = Driver::new(cfg(workers, 2));
        let p0 = d.encode(0);
        let p1 = d.encode(1);
        d.submit(0, &p0);
        d.submit(1, &p1);
        drop(d); // must not hang or panic
    }
}

#[test]
fn censoring_reset_slot_and_priv_bags() {
    let mut c = cfg(3, 1);
    c.decision_limit = 10;
    c.ctde_priv = true;
    let mut d = Driver::new(c);
    d.refills_left = 0;
    let mut p = d.encode(-1);
    let vocab = synthetic_vocab();
    let mut bag_checks = 0;
    let mut aliased_seen = false;
    for _ in 0..10 {
        // Privileged bags equal the opponent's hand / own prizes as printing-specific
        // ext ids (definition fallback only for copies without one), sorted.
        let buf = &d.bufs[0];
        for b in 0..buf.meta.active_count as usize {
            let slot = buf.active_slots[b] as usize;
            let seat = Seat::from_u8(buf.acting_seats[b] as u8);
            let snap = d.pool.snapshot_slot(slot).unwrap();
            let blank = prizeline_core::VisibleCardRef { def_id: CardDefId(0), ext_id: 0 };
            let mut hand = [blank; 60];
            let mut prizes = [blank; 6];
            let (nh, np) = snap.state.ctde_privileged_bags_with_ext(
                &snap.spec,
                seat,
                &snap.deck_ext_ids,
                &mut hand,
                &mut prizes,
            );
            let ext = |r: &prizeline_core::VisibleCardRef| {
                if r.ext_id != 0 { r.ext_id } else { vocab.ext_of_def(r.def_id) }
            };
            aliased_seen |= hand[..nh]
                .iter()
                .chain(&prizes[..np])
                .any(|r| r.ext_id != vocab.ext_of_def(r.def_id));
            let mut want_h: Vec<i32> = hand[..nh].iter().map(ext).collect();
            let mut want_p: Vec<i32> = prizes[..np].iter().map(ext).collect();
            want_h.sort_unstable();
            want_p.sort_unstable();
            want_h.resize(60, 0);
            want_p.resize(6, 0);
            let ph = buf.priv_opp_hand.as_ref().unwrap();
            let pp = buf.priv_own_prizes.as_ref().unwrap();
            assert_eq!(&ph[b * 60..(b + 1) * 60], &want_h[..]);
            assert_eq!(&pp[b * 6..(b + 1) * 6], &want_p[..]);
            assert_eq!(nh, snap.state.player_view(&snap.spec, seat).opp_hand_len as usize);
            bag_checks += 1;
        }
        d.submit(-1, &p);
        p = d.wait(-1);
    }
    assert!(bag_checks > 100);
    assert!(aliased_seen, "bags must carry a reprint printing id, not only definition fallbacks");
    assert_eq!(d.finished.len(), N, "every slot censored or finished");
    for f in &d.finished {
        assert!(f.decisions <= 10);
        if f.censored {
            assert_eq!((f.winner, f.decisions), (-1, 10));
        }
    }
    assert!(d.finished.iter().any(|f| f.censored));
    for local in 0..N {
        assert_eq!(d.bufs[0].record(local)[rec::TERMINAL], 1);
    }
    // Unconditional reset_slot: terminal slot and (after reset) live slot.
    let (dd, ee) = slot_decks(3, 50);
    d.pool.reset_slot(3, &dd, &ee, 0xABC).unwrap();
    let _ = d.encode(-1);
    assert_eq!(d.bufs[0].record(3)[rec::LIVE], 1);
    assert_eq!(d.bufs[0].record(3)[rec::DECISION_INDEX], 0);
    d.pool.reset_slot(3, &dd, &ee, 0xABD).unwrap(); // live slot
    assert_eq!(d.pool.snapshot_slot(3).unwrap().seed, 0xABD);
    assert!(matches!(
        d.pool.reset_slot(N, &dd, &ee, 1),
        Err(EnvError::InvalidArg(_))
    ));
    assert!(matches!(
        d.pool.reset_slot(3, &dd[1..], &ee, 1),
        Err(EnvError::InvalidArg(_))
    ));
}
