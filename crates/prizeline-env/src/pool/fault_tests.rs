//! Worker panic/recovery contract under deterministic, per-pool fault injection.

use super::{Fault, PoolConfig, StepInputs, VecEnvPool};
use crate::fixtures::{
    deck_fire, deck_water, ext_ids_for, match_decks, synthetic_card_pool, synthetic_vocab,
};
use crate::obs::rec;
use crate::{EnvError, OutBuffers, SchemaDescriptor};

const CAPS: [u32; 6] = [16, 18, 64, 160, 256, 40];

fn decks() -> (Vec<u16>, Vec<i32>) {
    let (a, b) = (deck_fire(), deck_water());
    let ext = ext_ids_for(&a).into_iter().chain(ext_ids_for(&b)).collect();
    (match_decks(&a, &b), ext)
}

fn reset_inputs(n: usize) -> (Vec<u16>, Vec<i32>, Vec<u64>) {
    let (d, e) = decks();
    (
        d.repeat(n),
        e.repeat(n),
        (0..n as u64).map(|s| 0xFA_0000 + s).collect(),
    )
}

fn pool(n: usize, workers: usize, groups: u8) -> VecEnvPool {
    let mut cfg = PoolConfig::new(n, workers);
    cfg.n_groups = groups;
    cfg.decision_limit = 1;
    let mut p = VecEnvPool::new(
        synthetic_card_pool(),
        SchemaDescriptor::reference_v4(),
        synthetic_vocab(),
        cfg,
    )
    .unwrap();
    let (d, e, s) = reset_inputs(n);
    p.reset_all(&d, &e, &s).unwrap();
    p
}

fn bufs(n: usize) -> OutBuffers {
    OutBuffers::new(
        SchemaDescriptor::reference_v4().array_widths,
        n,
        CAPS,
        false,
    )
}

fn reset_one(p: &mut VecEnvPool, slot: usize) -> Result<(), EnvError> {
    let (d, e) = decks();
    p.reset_slot(slot, &d, &e, 0xBEEF + slot as u64)
}

fn stale_finished() -> Vec<super::FinishedGame> {
    vec![super::FinishedGame {
        slot: 99,
        winner: 0,
        censored: false,
        decisions: 7,
        seed: 7,
    }]
}

#[test]
fn step_panic_poisons_sync_group_until_full_reset() {
    let mut p = pool(5, 2, 1);
    let mut b = bufs(5);
    assert_eq!(p.encode_sync(-1, &mut b.view()).unwrap().active_count, 5);
    p.inject_fault(Fault::Step, 2);
    let mut fin = stale_finished();
    assert_eq!(
        p.step_sync(-1, &StepInputs::actions_only(&[0; 5]), 5, &mut fin),
        Err(EnvError::Panic)
    );
    assert!(
        fin.is_empty(),
        "no stale or partial completions after a worker panic"
    );
    p.clear_faults();

    // Every consumer of the group's state fails closed.
    assert_eq!(p.encode_sync(-1, &mut b.view()), Err(EnvError::Panic));
    let mut fin = stale_finished();
    assert_eq!(
        p.step_sync(-1, &StepInputs::actions_only(&[-1; 5]), 5, &mut fin),
        Err(EnvError::Panic)
    );
    assert_eq!(
        p.submit_step_and_encode(-1, &StepInputs::actions_only(&[-1; 5]), 5),
        Err(EnvError::Panic)
    );
    for s in 0..5 {
        assert_eq!(p.snapshot_slot(s).map(|_| ()), Err(EnvError::Panic));
    }

    // Input validation stays distinct and does not clear poison.
    assert!(matches!(
        p.reset_all(&[], &[], &[]),
        Err(EnvError::InvalidArg(_))
    ));
    assert!(matches!(
        p.reset_slot(9, &[], &[], 0),
        Err(EnvError::InvalidArg(_))
    ));
    assert_eq!(p.encode_sync(-1, &mut b.view()), Err(EnvError::Panic));

    // A partial per-slot reset is not a full reset.
    reset_one(&mut p, 2).unwrap();
    assert_eq!(p.encode_sync(-1, &mut b.view()), Err(EnvError::Panic));
    assert_eq!(p.snapshot_slot(2).map(|_| ()), Err(EnvError::Panic));

    let (d, e, s) = reset_inputs(5);
    p.reset_all(&d, &e, &s).unwrap();
    assert_eq!(p.encode_sync(-1, &mut b.view()).unwrap().active_count, 5);
    for s in 0..5 {
        assert_eq!(b.record(s)[rec::DECISION_INDEX], 0);
    }
    assert!(p.snapshot_slot(0).is_ok());
    let mut fin = Vec::new();
    p.step_sync(-1, &StepInputs::actions_only(&[0; 5]), 5, &mut fin)
        .unwrap();
    assert_eq!(fin.len(), 5);
}

#[test]
fn async_panic_poisons_only_its_group_and_drains_the_other() {
    let mut p = pool(6, 2, 2);
    let mut b = bufs(3);
    p.encode_sync(0, &mut b.view()).unwrap();
    p.encode_sync(1, &mut b.view()).unwrap();
    p.inject_fault(Fault::Step, 1);
    p.submit_step_and_encode(1, &StepInputs::actions_only(&[0; 3]), 3)
        .unwrap();
    p.submit_step_and_encode(0, &StepInputs::actions_only(&[0; 3]), 3)
        .unwrap();
    let mut fin = stale_finished();
    assert_eq!(
        p.wait_group(0, &mut fin, &mut b.view()),
        Err(EnvError::Panic)
    );
    assert!(fin.is_empty());
    p.clear_faults();

    // The other group's pending wait drains and it stays fully usable.
    let mut fin = Vec::new();
    assert_eq!(
        p.wait_group(1, &mut fin, &mut b.view())
            .unwrap()
            .active_count,
        0
    );
    assert_eq!(fin.len(), 3);
    assert!(p.snapshot_slot(4).is_ok());
    p.encode_sync(1, &mut b.view()).unwrap();

    assert_eq!(p.encode_sync(0, &mut b.view()), Err(EnvError::Panic));
    assert_eq!(p.snapshot_slot(0).map(|_| ()), Err(EnvError::Panic));
    // Refills on the poisoned group are refused too.
    let (d, e) = decks();
    let refill = StepInputs {
        actions: &[-1; 3],
        refill_slots: &[0],
        refill_decks_def: &d,
        refill_decks_ext: &e,
        refill_seeds: &[1],
    };
    assert_eq!(
        p.submit_step_and_encode(0, &refill, 3),
        Err(EnvError::Panic)
    );

    // Resetting every slot of the poisoned group is a full reset of that group.
    for s in 0..3 {
        assert_eq!(p.encode_sync(0, &mut b.view()), Err(EnvError::Panic));
        reset_one(&mut p, s).unwrap();
    }
    assert_eq!(p.encode_sync(0, &mut b.view()).unwrap().active_count, 3);
    assert!(p.snapshot_slot(0).is_ok());
}

#[test]
fn drop_is_safe_with_a_poisoned_group_and_the_other_in_flight() {
    let mut p = pool(6, 3, 2);
    let mut b = bufs(3);
    p.encode_sync(0, &mut b.view()).unwrap();
    p.encode_sync(1, &mut b.view()).unwrap();
    p.inject_fault(Fault::Step, 2);
    p.submit_step_and_encode(0, &StepInputs::actions_only(&[0; 3]), 3)
        .unwrap();
    p.submit_step_and_encode(1, &StepInputs::actions_only(&[0; 3]), 3)
        .unwrap();
    assert_eq!(
        p.wait_group(0, &mut Vec::new(), &mut b.view()),
        Err(EnvError::Panic)
    );
    drop(p);
}

#[test]
fn encode_panic_poisons_until_reset() {
    let mut p = pool(4, 2, 1);
    let mut b = bufs(4);
    p.inject_fault(Fault::Encode, 1);
    assert_eq!(p.encode_sync(-1, &mut b.view()), Err(EnvError::Panic));
    p.clear_faults();
    assert_eq!(p.encode_sync(-1, &mut b.view()), Err(EnvError::Panic));
    assert_eq!(
        p.submit_step_and_encode(-1, &StepInputs::actions_only(&[-1; 4]), 4),
        Err(EnvError::Panic)
    );
    let (d, e, s) = reset_inputs(4);
    p.reset_all(&d, &e, &s).unwrap();
    assert_eq!(p.encode_sync(-1, &mut b.view()).unwrap().active_count, 4);
}

#[test]
fn partial_reset_panic_fails_closed_and_preserves_poison() {
    let mut p = pool(5, 2, 1);
    let mut b = bufs(5);
    let (d, e, s) = reset_inputs(5);
    p.inject_fault(Fault::Reset, 3);
    assert_eq!(p.reset_all(&d, &e, &s), Err(EnvError::Panic));
    assert_eq!(p.encode_sync(-1, &mut b.view()), Err(EnvError::Panic));
    assert_eq!(p.snapshot_slot(0).map(|_| ()), Err(EnvError::Panic));
    // A second failing reset keeps the poison; so does a failing per-slot reset.
    assert_eq!(p.reset_all(&d, &e, &s), Err(EnvError::Panic));
    for slot in 0..5 {
        let r = reset_one(&mut p, slot);
        assert_eq!(
            r,
            if slot == 3 {
                Err(EnvError::Panic)
            } else {
                Ok(())
            }
        );
    }
    assert_eq!(p.encode_sync(-1, &mut b.view()), Err(EnvError::Panic));
    p.clear_faults();
    p.reset_all(&d, &e, &s).unwrap();
    assert_eq!(p.encode_sync(-1, &mut b.view()).unwrap().active_count, 5);
}

#[test]
fn reset_slot_panic_poisons_only_its_group() {
    let mut p = pool(6, 2, 2);
    let mut b = bufs(3);
    p.inject_fault(Fault::Reset, 4);
    assert_eq!(reset_one(&mut p, 4), Err(EnvError::Panic));
    p.clear_faults();
    assert_eq!(p.encode_sync(1, &mut b.view()), Err(EnvError::Panic));
    assert_eq!(p.encode_sync(0, &mut b.view()).unwrap().active_count, 3);
    assert!(p.snapshot_slot(0).is_ok());
}

#[test]
fn validation_errors_do_not_poison() {
    let mut p = pool(4, 2, 1);
    let mut b = bufs(4);
    p.encode_sync(-1, &mut b.view()).unwrap();
    assert!(matches!(
        p.step_sync(-1, &StepInputs::actions_only(&[999; 4]), 4, &mut Vec::new()),
        Err(EnvError::InvalidAction { .. })
    ));
    assert!(matches!(
        p.reset_slot(0, &[1], &[1], 0),
        Err(EnvError::InvalidArg(_))
    ));
    assert_eq!(p.encode_sync(-1, &mut b.view()).unwrap().active_count, 4);
    assert!(p.snapshot_slot(0).is_ok());
}

#[test]
fn scheduled_failure_preserves_old_transfer_but_revokes_actions() {
    let mut p = pool(3, 2, 1);
    let mut a = bufs(3);
    let mut b = bufs(3);
    p.configure_batches(&[[1, 2]; 3], 8, 2).unwrap();
    let old = p.batch_encode(-1, 0, &mut a.view()).unwrap().ticket;
    p.inject_fault(Fault::Step, 1);
    let input = StepInputs::actions_only(&[0; 3]);
    p.batch_submit(-1, old, &input).unwrap();
    let mut done = stale_finished();
    assert!(matches!(p.batch_wait(-1, 1, &mut done, &mut b.view()), Err(EnvError::Panic)));
    assert!(done.is_empty());
    assert!(matches!(p.batch_encode(-1, 1, &mut b.view()), Err(EnvError::Panic)));
    p.clear_faults();
    let (d, e, s) = reset_inputs(3);
    p.reset_all(&d, &e, &s).unwrap();
    assert!(matches!(p.batch_encode(-1, 0, &mut b.view()), Err(EnvError::Busy)));
    p.release_batch(old).unwrap();
    let fresh = p.batch_encode(-1, 0, &mut b.view()).unwrap().ticket;
    assert_eq!(a.digest(), b.digest());
    assert!(p.batch_submit(-1, old, &input).is_err());
    p.release_batch(fresh).unwrap();
}
