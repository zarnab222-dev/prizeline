//! R3: one prevalidated immutable registry shared by every bound `MatchSpec`.

use prizeline_core::predicates::Predicates;
use prizeline_core::replay::DualReplayLog;
use prizeline_core::{
    CardDef, CardDefId, Element, FormatConfig, MatchSpec, MatchState, RngDomain,
    Seat, SharedRegistry, StepOutcome, keyed_u64,
};

const FIRE: CardDefId = CardDefId(0);
const WATER: CardDefId = CardDefId(1);
const FIRE_E: CardDefId = CardDefId(2);
const WATER_E: CardDefId = CardDefId(3);

const FORMAT: FormatConfig = FormatConfig {
    deck_size_per_seat: 20,
    opening_hand_size: 5,
    prizes_per_seat: 2,
    bench_limit: 3,
    turn_limit: 40,
    ..FormatConfig::STANDARD_2026_02
};

fn defs(fire_hp: u16) -> Vec<CardDef> {
    vec![
        CardDef::basic_creature(FIRE, 0, Element::Fire, fire_hp),
        CardDef::basic_creature(WATER, 1, Element::Water, 70),
        CardDef::basic_energy(FIRE_E, 2, Element::Fire),
        CardDef::basic_energy(WATER_E, 3, Element::Water),
    ]
}

fn deck(parts: &[(CardDefId, usize)]) -> Vec<CardDefId> {
    parts
        .iter()
        .flat_map(|&(d, n)| core::iter::repeat_n(d, n))
        .collect()
}

fn fire_deck() -> Vec<CardDefId> {
    deck(&[(FIRE, 8), (FIRE_E, 12)])
}

fn water_deck() -> Vec<CardDefId> {
    deck(&[(WATER, 6), (FIRE, 2), (WATER_E, 12)])
}

fn rules(fire_hp: u16) -> SharedRegistry {
    SharedRegistry::new(defs(fire_hp), Vec::new(), Predicates::default()).expect("valid registry")
}

fn independent(p0: &[CardDefId], p1: &[CardDefId]) -> MatchSpec {
    MatchSpec::new(FORMAT, defs(60), p0, p1).expect("independent spec")
}

#[test]
fn bound_specs_share_one_registry_across_physical_mappings() {
    let r = rules(60);
    let a = MatchSpec::bind(&r, FORMAT, &fire_deck(), &water_deck()).unwrap();
    let b = MatchSpec::bind(&r, FORMAT, &water_deck(), &fire_deck()).unwrap();
    assert!(a.same_registry(&b));
    assert!(r.backs(&a) && r.backs(&b));
    assert_ne!(a.card_to_def, b.card_to_def);
    assert_eq!(a.def_id_of(prizeline_core::CardId(0)), FIRE);
    assert_eq!(b.def_id_of(prizeline_core::CardId(0)), WATER);
    assert_eq!(a.card_defs.len(), 4);
    assert_eq!(a, independent(&fire_deck(), &water_deck()));
    assert_eq!(b, independent(&water_deck(), &fire_deck()));
    // Independently built specs are equal but do not share storage.
    let c = independent(&fire_deck(), &water_deck());
    assert!(!a.same_registry(&c));
    assert!(!r.backs(&c));
}

#[test]
fn bound_spec_keeps_rejections_and_precedence() {
    let r = rules(60);
    let bad = {
        let mut d = fire_deck();
        d[3] = CardDefId(99);
        d
    };
    let no_basic = deck(&[(FIRE_E, 20)]);
    let short = deck(&[(FIRE, 19)]);
    for (p0, p1) in [
        (&bad, &water_deck()),
        (&water_deck(), &bad),
        (&no_basic, &fire_deck()),
        (&fire_deck(), &no_basic),
        (&short, &bad),
    ] {
        let want = MatchSpec::new(FORMAT, defs(60), p0, p1).unwrap_err();
        assert_eq!(MatchSpec::bind(&r, FORMAT, p0, p1).unwrap_err(), want);
    }
    assert_eq!(
        MatchSpec::bind(&r, FORMAT, &bad, &water_deck()).unwrap_err(),
        "p0 deck references unknown CardDefId"
    );
    assert_eq!(
        MatchSpec::bind(&r, FORMAT, &no_basic, &fire_deck()).unwrap_err(),
        "each deck must contain at least one Basic creature"
    );
}

#[test]
fn invalid_registry_is_rejected_with_the_same_error() {
    let want = MatchSpec::new(FORMAT, defs(0), &fire_deck(), &water_deck()).unwrap_err();
    let got = SharedRegistry::new(defs(0), Vec::new(), Predicates::default()).unwrap_err();
    assert_eq!(got, want);
}

#[test]
fn registries_with_different_content_never_collide() {
    let (r60, r90) = (rules(60), rules(90));
    let a = MatchSpec::bind(&r60, FORMAT, &fire_deck(), &water_deck()).unwrap();
    let b = MatchSpec::bind(&r90, FORMAT, &fire_deck(), &water_deck()).unwrap();
    assert!(!a.same_registry(&b));
    assert!(!r60.backs(&b) && !r90.backs(&a));
    assert_ne!(a, b);
    assert_eq!(a.def(FIRE).hp, 60);
    assert_eq!(b.def(FIRE).hp, 90);
    // Two registries with identical content are equal yet separately owned.
    let r60b = rules(60);
    let c = MatchSpec::bind(&r60b, FORMAT, &fire_deck(), &water_deck()).unwrap();
    assert_eq!(a, c);
    assert!(!a.same_registry(&c));
}

#[test]
fn mutating_a_bound_spec_copies_on_write_and_never_reuses_stale_validation() {
    let r = rules(60);
    let shared = MatchSpec::bind(&r, FORMAT, &fire_deck(), &water_deck()).unwrap();
    let mut patched = shared.clone();
    assert!(patched.same_registry(&shared));
    patched.card_defs[FIRE.0 as usize].hp = 999;
    assert!(!patched.same_registry(&shared));
    assert!(!r.backs(&patched));
    assert_eq!(patched.def(FIRE).hp, 999);
    assert_eq!(shared.def(FIRE).hp, 60);
    assert_eq!(r.card_defs[FIRE.0 as usize].hp, 60);
    let fresh = MatchSpec::bind(&r, FORMAT, &fire_deck(), &water_deck()).unwrap();
    assert_eq!(fresh.def(FIRE).hp, 60);
    assert_eq!(fresh, shared);
}

fn settle(st: &mut MatchState, spec: &MatchSpec, mut out: StepOutcome) -> StepOutcome {
    while let StepOutcome::Chance { .. } = out {
        out = st.sample_chance(spec).unwrap().1;
    }
    out
}

#[test]
fn shared_specs_drive_independent_states() {
    let r = rules(60);
    let a = MatchSpec::bind(&r, FORMAT, &fire_deck(), &water_deck()).unwrap();
    let b = MatchSpec::bind(&r, FORMAT, &fire_deck(), &water_deck()).unwrap();
    let mut sa = MatchState::new_initial(&a, 7, 1, Seat::P0);
    let sb0 = MatchState::new_initial(&b, 7, 1, Seat::P0);
    let mut sb = sb0.clone();
    let out = sa.advance(&a);
    let mut out = settle(&mut sa, &a, out);
    let mut k = 0;
    while let StepOutcome::Decision { .. } = out {
        let legal = sa.legal_actions(&a);
        let i = (keyed_u64(7, k, RngDomain::DrawChoice, 3) % legal.len() as u64) as usize;
        out = sa.apply_action(&a, legal.as_slice()[i]).unwrap();
        out = settle(&mut sa, &a, out);
        k += 1;
        if k > 40 {
            break;
        }
    }
    assert_eq!(sb, sb0, "stepping one match must not touch another");
    let out = sb.advance(&b);
    let _ = settle(&mut sb, &b, out);
    assert_ne!(sa.canonical_hash(&a, true), sb.canonical_hash(&b, true));
}

#[test]
fn replay_identity_is_stable_across_shared_and_independent_specs() {
    let r = rules(60);
    let shared = MatchSpec::bind(&r, FORMAT, &fire_deck(), &water_deck()).unwrap();
    let own = independent(&fire_deck(), &water_deck());
    for seed in 0..4u64 {
        let pick = |seed: u64| {
            let mut k = 0u64;
            move |_: &prizeline_core::PlayerView, legal: &[prizeline_core::Action]| {
                k += 1;
                legal[(keyed_u64(seed, k, RngDomain::DrawChoice, 5) % legal.len() as u64) as usize]
            }
        };
        let (log_own, st_own) =
            DualReplayLog::record(&own, seed, 2, Seat::from_u8((seed & 1) as u8), 400, pick(seed))
                .unwrap();
        let (log_shared, st_shared) =
            DualReplayLog::record(&shared, seed, 2, Seat::from_u8((seed & 1) as u8), 400, pick(seed))
                .unwrap();
        assert_eq!(log_own, log_shared);
        assert_eq!(st_own, st_shared);
        assert_eq!(log_own.replay_by_seed(&shared).unwrap(), st_own);
        assert_eq!(log_shared.replay_by_outcomes(&own).unwrap(), st_shared);
    }
}
