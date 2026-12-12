//! The unscheduled path is the oracle. Never compare by packed row index.
mod common;
use common::{BIG_CAPS, buffers, make_pool, policy, reset_inputs, slot_decks};
use prizeline_env::{
    EnvError, GroupState, LiveMaskConfig, ObsMode, PoolConfig, StepInputs, TerminalReason, obs::rec,
};

#[test]
fn frozen_policy_rows_drain_the_same_cohort_as_split() {
    const N: usize = 11;
    let mut cfg = PoolConfig::new(N, 3);
    cfg.ctde_priv = true;
    cfg.decision_limit = 100;
    cfg.obs_mode = ObsMode::ServedLiveMasked(LiveMaskConfig::default());
    let mut routed = make_pool(cfg);
    cfg.n_workers = 1;
    let mut plain = make_pool(cfg);
    let policies = (0..N)
        .map(|s| [(s % 3) as u64, 77 + (s % 2) as u64])
        .collect::<Vec<_>>();
    routed.configure_batches(&policies, 4, 2).unwrap();
    let mut a = buffers(N, BIG_CAPS, true);
    let mut b = buffers(N, BIG_CAPS, true);
    let mut batch = routed.batch_encode(-1, 0, &mut b.view()).unwrap();
    let mut seen = [0; N];
    let (mut total, mut reordered, mut padded) = (0, false, false);
    let (mut fa, mut fb) = (vec![], vec![]);
    for tick in 0..=cfg.decision_limit {
        let expected = plain.encode_sync(-1, &mut a.view()).unwrap();
        let ticket = batch.ticket;
        assert_eq!(batch.meta, expected);
        let n = expected.active_count as usize;
        assert_eq!(batch.episodes.len(), n);
        assert!(batch.spans.windows(2).all(|w| w[0].policy < w[1].policy));
        let mut offset = 0;
        for span in batch.spans {
            assert_eq!(span.first_row, offset);
            assert_ne!(span.rows, 0);
            assert_eq!(span.padded_rows, span.rows.div_ceil(4) * 4);
            padded |= span.padded_rows > span.rows;
            let mut previous = None;
            for row in offset..offset + span.rows {
                let i = row as usize;
                let s = b.active_slots[i] as usize;
                let seat = b.acting_seats[i] as usize;
                assert_eq!(policies[s][seat], span.policy);
                assert!(previous.is_none_or(|p| p < s));
                previous = Some(s);
                assert_eq!(b.record(s)[rec::BATCH_ROW], i as i32);
                assert_ne!(batch.episodes[i], 0);
                if seen[s] == 0 {
                    seen[s] = batch.episodes[i];
                }
                assert_eq!(seen[s], batch.episodes[i]);
                let j = a.record(s)[rec::BATCH_ROW] as usize;
                reordered |= i != j;
                assert_eq!(b.row_digest(i), a.row_digest(j), "slot {s}, tick {tick}");
            }
            offset += span.rows;
            assert_eq!(span.seq_len % 16, 0);
            assert!(span.seq_len <= expected.seq_len);
        }
        assert_eq!(offset, expected.active_count);
        assert_eq!(
            batch.spans.iter().map(|s| s.seq_len).max().unwrap_or(0),
            expected.seq_len
        );
        let mut plain_actions = [-1; N];
        let mut packed = vec![-1; n];
        for (s, action) in plain_actions.iter_mut().enumerate() {
            let ar = a.record(s);
            let mut br = b.record(s);
            let row = br[rec::BATCH_ROW];
            br[rec::BATCH_ROW] = ar[rec::BATCH_ROW];
            assert_eq!(br, ar);
            if row >= 0 {
                *action = policy(s, ar[rec::DECISION_INDEX], ar[rec::VISIBLE_COUNT]);
                packed[row as usize] = *action;
            }
        }
        routed.release_batch(ticket).unwrap();
        if n == 0 {
            break;
        }
        plain
            .step_sync(-1, &StepInputs::actions_only(&plain_actions), N, &mut fa)
            .unwrap();
        routed
            .batch_submit(-1, ticket, &StepInputs::actions_only(&packed))
            .unwrap();
        let next = routed
            .batch_wait(-1, (tick + 1) % 2, &mut fb, &mut b.view())
            .unwrap();
        assert_eq!(fa, fb);
        total += fb.len();
        batch = next;
    }
    assert!(reordered && padded);
    assert_eq!(total, N);
    for slot in 0..N {
        let a = plain.snapshot_slot(slot).unwrap();
        let b = routed.snapshot_slot(slot).unwrap();
        assert_eq!(a.state, b.state);
        assert_eq!(a.decisions, b.decisions);
        assert_eq!(
            plain.terminal_reason(slot).unwrap(),
            routed.terminal_reason(slot).unwrap()
        );
    }
}

#[test]
fn leased_buffers_and_action_tickets_have_independent_lifetimes() {
    let mut cfg = PoolConfig::new(5, 2);
    cfg.n_groups = 2;
    cfg.decision_limit = 1;
    let mut pool = make_pool(cfg);
    let policies = [[42, 18]; 5];
    assert!(pool.configure_batches(&policies[..4], 1, 2).is_err());
    assert!(pool.configure_batches(&policies, 0, 2).is_err());
    pool.configure_batches(&policies, 1, 2).unwrap();
    let mut a = buffers(2, BIG_CAPS, false);
    let mut b = buffers(3, BIG_CAPS, false);
    let mut done = vec![];
    let x = pool.batch_encode(0, 0, &mut a.view()).unwrap();
    let (old, episode) = (x.ticket, x.episodes[0]);
    assert!(matches!(
        pool.batch_encode(1, 0, &mut b.view()),
        Err(EnvError::Busy)
    ));
    let other = pool.batch_encode(1, 1, &mut b.view()).unwrap().ticket;
    assert_ne!(old, other);
    let act = StepInputs::actions_only(&[0, 0]);
    assert!(pool.step_sync(0, &act, 2, &mut done).is_err());
    assert!(pool.batch_submit(0, other, &act).is_err());
    assert!(
        pool.batch_submit(0, old, &StepInputs::actions_only(&[0, -1]))
            .is_err()
    );
    assert!(
        pool.batch_submit(0, old, &StepInputs::actions_only(&[0, 999]))
            .is_err()
    );
    pool.batch_submit(0, old, &act).unwrap();
    pool.batch_submit(1, other, &StepInputs::actions_only(&[0; 3]))
        .unwrap();
    assert!(pool.batch_submit(0, old, &act).is_err());
    assert!(pool.wait_group(0, &mut done, &mut a.view()).is_err());
    assert!(matches!(
        pool.batch_wait(1, 0, &mut done, &mut a.view()),
        Err(EnvError::Busy)
    ));
    assert_eq!(pool.group_state(1).unwrap(), GroupState::SteppingInFlight);
    pool.release_batch(other).unwrap();
    // A malformed host view can be replaced without consuming the wait.
    assert!(matches!(
        pool.batch_wait(1, 1, &mut done, &mut a.view()),
        Err(EnvError::InvalidArg(_))
    ));
    assert_eq!(pool.group_state(1).unwrap(), GroupState::SteppingInFlight);
    let drained = pool
        .batch_wait(1, 1, &mut done, &mut b.view())
        .unwrap()
        .ticket;
    assert_eq!(done.len(), 3);
    assert!(done.iter().all(|f| f.censored));
    assert_eq!(
        pool.terminal_reason(3).unwrap(),
        TerminalReason::DecisionLimit
    );
    assert!(pool.release_batch(other).is_err());
    pool.release_batch(old).unwrap();
    let refill = pool.batch_wait(0, 0, &mut done, &mut a.view()).unwrap();
    assert_eq!(done.len(), 2);
    assert!(refill.spans.is_empty());
    let ticket = refill.ticket;
    pool.release_batch(ticket).unwrap();
    assert!(pool.batch_submit(0, old, &act).is_err());
    let (defs, ext) = slot_decks(0, 0);
    let step = StepInputs {
        actions: &[],
        refill_slots: &[0],
        refill_decks_def: &defs,
        refill_decks_ext: &ext,
        refill_seeds: &[common::slot_seed(0, 0)],
    };
    pool.batch_submit(0, ticket, &step).unwrap();
    let mut tiny = buffers(2, [0; 6], false);
    assert!(matches!(
        pool.batch_wait(0, 0, &mut done, &mut tiny.view()),
        Err(EnvError::BufferTooSmall { .. })
    ));
    assert!(done.is_empty());
    assert!(pool.batch_submit(0, ticket, &step).is_err());
    let fresh = pool.batch_encode(0, 0, &mut a.view()).unwrap();
    assert_eq!(fresh.episodes.len(), 1);
    assert_ne!(episode, fresh.episodes[0]);
    assert_eq!(a.record(0)[rec::DECISION_INDEX], 0);
    let last = fresh.ticket;
    assert!(pool.configure_batches(&policies, 1, 4).is_err());
    pool.reset_slot(0, &defs, &ext, 0).unwrap();
    assert!(
        pool.batch_submit(0, last, &StepInputs::actions_only(&[0]))
            .is_err()
    );
    let (d, e, s) = reset_inputs(5);
    pool.reset_all(&d, &e, &s).unwrap();
    assert!(
        pool.batch_submit(1, drained, &StepInputs::actions_only(&[]))
            .is_err()
    );
    assert!(pool.configure_batches(&policies, 1, 4).is_err());
    pool.release_batch(drained).unwrap();
    pool.release_batch(last).unwrap();
    pool.configure_batches(&policies, 1, 4).unwrap();
}

#[test]
fn ready_lanes_form_one_device_batch_per_policy_without_crossing_generations() {
    let mut cfg = PoolConfig::new(7, 3);
    cfg.n_groups = 2;
    let mut pool = make_pool(cfg);
    // Two common policies, plus one exclusive to each lane. Include id zero.
    let policies = [9, 0, 7, 0, 7, 4, 7].map(|id| [id; 2]);
    pool.configure_batches(&policies, 4, 2).unwrap();
    let mut a = buffers(3, BIG_CAPS, false);
    let mut b = buffers(4, BIG_CAPS, false);
    let right = pool.batch_encode(1, 1, &mut b.view()).unwrap().ticket;
    let only = pool
        .inference_batches([0, right])
        .unwrap()
        .collect::<Vec<_>>();
    assert_eq!(only.len(), 3);
    assert!(only.iter().all(|p| p.rows[0] == 0));
    assert!(pool.inference_batches([0, 0]).is_err());
    let left = pool.batch_encode(0, 0, &mut a.view()).unwrap().ticket;
    assert!(pool.inference_batches([right, left]).is_err());
    let plan = pool
        .inference_batches([left, right])
        .unwrap()
        .collect::<Vec<_>>();
    assert_eq!(
        plan.iter().map(|p| p.policy).collect::<Vec<_>>(),
        [0, 4, 7, 9]
    );
    let mut offsets = [0, 0];
    for span in &plan {
        let mut last = None;
        for (i, buf) in [&a, &b].into_iter().enumerate() {
            if span.rows[i] == 0 {
                continue;
            }
            assert_eq!(span.first_row[i], offsets[i]);
            offsets[i] += span.rows[i];
            for j in span.first_row[i]..offsets[i] {
                let s = buf.active_slots[j as usize] as usize;
                assert!(last.is_none_or(|v| s > v));
                last = Some(s);
                assert_eq!(
                    policies[s][buf.acting_seats[j as usize] as usize],
                    span.policy
                );
            }
        }
        assert_eq!(span.padded_rows, 4);
        assert!(span.seq_len > 0 && span.seq_len % 16 == 0);
    }
    assert_eq!(offsets, [3, 4]);
    assert_eq!(plan[2].rows, [1, 2]);
    pool.release_batch(left).unwrap();
    assert!(pool.inference_batches([left, right]).is_err());
    assert!(pool.batch_ready(0).is_err());
    pool.batch_submit(0, left, &StepInputs::actions_only(&[0; 3]))
        .unwrap();
    assert!(pool.inference_batches([0, right]).is_ok());
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(30);
    while !pool.batch_ready(0).unwrap() {
        assert!(std::time::Instant::now() < deadline);
        std::thread::yield_now();
    }
    assert!(pool.batch_ready(0).unwrap());
    assert_eq!(pool.group_state(0).unwrap(), GroupState::SteppingInFlight);
    let next = pool
        .batch_wait(0, 0, &mut vec![], &mut a.view())
        .unwrap()
        .ticket;
    assert!(pool.batch_ready(0).is_err());
    assert!(pool.inference_batches([left, right]).is_err());
    let changed = pool.inference_batches([next, right]).unwrap();
    assert!(
        changed
            .map(|p| (p.policy, p.rows))
            .eq(plan.iter().map(|p| (p.policy, p.rows)))
    );
    pool.batch_submit(1, right, &StepInputs::actions_only(&[0; 4]))
        .unwrap();
    assert!(pool.inference_batches([next, right]).is_err());
    pool.release_batch(next).unwrap();
    pool.release_batch(right).unwrap();
}
