//! R3: pools validate the card registry once and share it across every slot,
//! reset, refill, and search registration; only the physical mapping is per slot.

mod common;

use common::{make_pool, reset_inputs, slot_decks, slot_seed};
use prizeline_env::fixtures::{
    FX_BASIC_FIRE, FX_FIRE_ENERGY, deck_fire, deck_water, ext_ids_for, match_decks,
    synthetic_card_pool, synthetic_vocab,
};
use prizeline_env::{EnvError, PoolConfig, SchemaDescriptor, VecEnvPool};

const N: usize = 6;

#[test]
fn pool_slots_share_one_registry_with_independent_mappings() {
    let mut pool = make_pool(PoolConfig::new(N, 2));
    let snaps: Vec<_> = (0..N).map(|s| pool.snapshot_slot(s).unwrap()).collect();
    for s in 1..N {
        assert!(snaps[0].spec.same_registry(&snaps[s].spec), "slot {s}");
    }
    // Adjacent slots alternate seat order: distinct physical mappings.
    assert_ne!(snaps[0].spec.card_to_def, snaps[1].spec.card_to_def);
    let cards = synthetic_card_pool();
    for (s, snap) in snaps.iter().enumerate() {
        let (def, _) = slot_decks(s, 0);
        assert_eq!(*snap.spec, cards.match_spec(&def).unwrap(), "slot {s}");
    }

    // A refill and a full reset reuse the same registry.
    let (def, ext) = slot_decks(2, 1);
    pool.reset_slot(2, &def, &ext, slot_seed(2, 1)).unwrap();
    let refilled = pool.snapshot_slot(2).unwrap();
    assert!(refilled.spec.same_registry(&snaps[0].spec));
    assert_eq!(refilled.spec.card_to_def, snaps[1].spec.card_to_def);
    let (d, e, s) = reset_inputs(N);
    pool.reset_all(&d, &e, &s).unwrap();
    for slot in 0..N {
        let snap = pool.snapshot_slot(slot).unwrap();
        assert!(snap.spec.same_registry(&snaps[0].spec));
        assert_eq!(snap.state, snaps[slot].state, "full reset reproduces slot {slot}");
    }
}

#[test]
fn separate_pools_do_not_share_registries() {
    let a = make_pool(PoolConfig::new(2, 1));
    let b = make_pool(PoolConfig::new(2, 1));
    let (sa, sb) = (a.snapshot_slot(0).unwrap(), b.snapshot_slot(0).unwrap());
    assert_eq!(*sa.spec, *sb.spec);
    assert!(!sa.spec.same_registry(&sb.spec));

    // Supplying one explicit catalog shares storage across differently
    // configured handles, even after the original handle is dropped.
    let cards = synthetic_card_pool();
    let catalog = prizeline_env::CardCatalog::from(cards.clone());
    let create = |version| {
        let mut pool = VecEnvPool::new_versioned(
            catalog.clone(), SchemaDescriptor::reference_v4(), synthetic_vocab(),
            PoolConfig::new(1, 1), version,
        ).unwrap();
        let (d, e, s) = reset_inputs(1);
        pool.reset_all(&d, &e, &s).unwrap();
        pool
    };
    let legacy = create(prizeline_env::SimulationVersion::Legacy);
    let v2 = create(prizeline_env::SimulationVersion::V2);
    let left = legacy.snapshot_slot(0).unwrap();
    drop(legacy);
    drop(catalog);
    let right = v2.snapshot_slot(0).unwrap();
    assert!(left.spec.same_registry(&right.spec));
    assert_ne!(left.spec.defers_trainer_discard(), right.spec.defers_trainer_discard());
    assert_eq!(v2.cards(), &cards);
}

#[test]
fn prepared_cards_bind_like_match_spec() {
    let cards = synthetic_card_pool();
    let prepared = cards.prepare().unwrap();
    let ab = match_decks(&deck_fire(), &deck_water());
    let ba = match_decks(&deck_water(), &deck_fire());
    let x = prepared.match_spec(&ab).unwrap();
    let y = prepared.match_spec(&ba).unwrap();
    assert!(x.same_registry(&y));
    assert!(prepared.registry().backs(&x));
    assert_eq!(x, cards.match_spec(&ab).unwrap());
    assert_eq!(y, cards.match_spec(&ba).unwrap());

    let mut bad = ab.clone();
    bad[7] = 999;
    let no_basic = match_decks(&[FX_FIRE_ENERGY.0; 60], &deck_water());
    for decks in [&bad[..], &no_basic[..], &ab[..59]] {
        assert_eq!(prepared.match_spec(decks).unwrap_err(), cards.match_spec(decks).unwrap_err());
    }
    assert_eq!(prepared.match_spec(&bad).unwrap_err(), EnvError::UnsupportedCard { def_id: 999 });
}

#[test]
fn pool_reset_rejects_bad_ids_and_missing_basics() {
    let mut pool = make_pool(PoolConfig::new(2, 1));
    let before = pool.snapshot_slot(0).unwrap();
    let mut bad = match_decks(&deck_fire(), &deck_water());
    bad[3] = 999;
    let ext = ext_ids_for(&bad.iter().map(|&d| d.min(63)).collect::<Vec<_>>());
    assert_eq!(
        pool.reset_slot(0, &bad, &ext, 1).unwrap_err(),
        EnvError::UnsupportedCard { def_id: 999 }
    );
    let no_basic = match_decks(&[FX_FIRE_ENERGY.0; 60], &deck_water());
    assert_eq!(
        pool.reset_slot(0, &no_basic, &ext_ids_for(&no_basic), 1).unwrap_err(),
        EnvError::InvalidArg("each deck must contain at least one Basic creature")
    );
    assert_eq!(pool.snapshot_slot(0).unwrap().state, before.state);
}

#[test]
fn invalid_registry_reports_the_same_error_at_reset() {
    let mut cards = synthetic_card_pool();
    cards.card_defs[FX_BASIC_FIRE.0 as usize].hp = 0;
    let decks = match_decks(&deck_fire(), &deck_water());
    let want = cards.match_spec(&decks).unwrap_err();
    assert!(cards.prepare().is_err());
    let mut pool = VecEnvPool::new(
        cards,
        SchemaDescriptor::reference_v4(),
        synthetic_vocab(),
        PoolConfig::new(1, 1),
    )
    .expect("registry errors surface at reset, as before");
    let ext = ext_ids_for(&decks);
    assert_eq!(pool.reset_slot(0, &decks, &ext, 1).unwrap_err(), want);
    // Deck-shape errors still take precedence over registry errors.
    let short = &decks[..119];
    assert_eq!(
        pool.reset_slot(0, short, &ext[..119], 1).unwrap_err(),
        EnvError::InvalidArg("deck arrays must hold match_cards entries")
    );
}
