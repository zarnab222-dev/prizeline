//! Run `cargo run -p prizeline-cli --release --example bench_reset -- 30`.
//! Only complete cohort resets enter the timer. The registry includes every definition.
use std::time::{Duration, Instant};

use prizeline_cards_standard::{
    compile_standard_card_pool, worlds_2026::build_worlds_2026_match_spec,
};
use prizeline_core::{RngDomain, keyed_u64};
use prizeline_env::{CardPool, PoolConfig, SchemaDescriptor, VecEnvPool, VocabRemap};

const N: usize = 256;
const SEED: u64 = 202602;

fn main() {
    let seconds = std::env::args()
        .nth(1)
        .map_or(30, |s| s.parse().expect("seconds"));
    assert!(seconds > 0);
    let (spec, _) = build_worlds_2026_match_spec();
    let mut pair = spec.card_to_def.map(|id| id.0);
    let mut defs = Vec::with_capacity(N * pair.len());
    for _ in 0..N {
        defs.extend(pair);
        pair.rotate_left(60);
    }
    let ext: Vec<_> = defs.iter().map(|&id| i32::from(id) + 1).collect();
    let seeds: Vec<_> = (0..N)
        .map(|i| keyed_u64(SEED, i as u64, RngDomain::SetupShuffle, 0))
        .collect();
    let registry = compile_standard_card_pool().unwrap();
    let vocab = VocabRemap::identity(&registry.card_defs);
    let count = registry.card_defs.len();
    let cards = CardPool {
        format: spec.format,
        card_defs: registry.card_defs,
        display_names: registry.display_names,
        programs: registry.programs,
        predicates: registry.predicates,
    };
    let mut pool = VecEnvPool::new(
        cards,
        SchemaDescriptor::reference_v4(),
        vocab,
        PoolConfig::new(N, 8),
    )
    .unwrap();
    let hash = |pool: &VecEnvPool| {
        (0..N).fold(0u64, |acc, slot| {
            let s = pool.snapshot_slot(slot).unwrap();
            assert_eq!(s.decisions, 0);
            assert_eq!(s.seed, seeds[slot]);
            assert_eq!(
                s.spec.card_to_def.map(|d| d.0),
                defs[slot * 120..(slot + 1) * 120]
            );
            assert_eq!(s.deck_ext_ids[..], ext[slot * 120..(slot + 1) * 120]);
            keyed_u64(
                acc,
                slot as u64,
                RngDomain::DrawChoice,
                s.state.canonical_hash(&s.spec, true),
            )
        })
    };
    for _ in 0..3 {
        pool.reset_all(&defs, &ext, &seeds).unwrap();
    }
    let golden = hash(&pool);
    let mut matches = 0u64;
    let start = Instant::now();
    while start.elapsed() < Duration::from_secs(seconds) {
        pool.reset_all(&defs, &ext, &seeds).unwrap();
        matches += N as u64;
    }
    let elapsed = start.elapsed().as_secs_f64();
    assert_eq!(hash(&pool), golden);
    let rate = matches as f64 / elapsed;
    println!(
        r#"{{"defs":{count},"slots":{N},"threads":8,"seed":{SEED},"matches":{matches},"elapsed_s":{elapsed:.8},"matches_s":{rate:.6},"trace_hash":"{golden:016x}"}}"#
    );
}
