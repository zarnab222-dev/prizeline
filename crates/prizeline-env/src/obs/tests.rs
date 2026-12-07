//! Unit tests for live masking, the snapshot-belief row plan, and f16 conversion.

use prizeline_core::{CardDefId, VisibleCardRef};

use crate::schema::{Family, PromptCode};

use super::buffers::{f16_bits_to_f32, f32_to_f16_bits};
use super::encode::{CardRow, CardSrc, F4Row, RowRef};
use super::mask::{
    KnownTop, LiveMaskConfig, RowPlan, SelectionFields, SelectionInputs, live_mask_draws,
    served_selection_mask, served_unknown_pick, snapshot_plan,
};

#[test]
fn f16_conversion_matches_reference_points() {
    assert_eq!(f32_to_f16_bits(1.0), 0x3C00);
    assert_eq!(f32_to_f16_bits(0.5), 0x3800);
    assert_eq!(f32_to_f16_bits(-2.0), 0xC000);
    assert_eq!(f32_to_f16_bits(65504.0), 0x7BFF);
    assert_eq!(f32_to_f16_bits(1.0e6), 0x7C00);
    assert_eq!(f32_to_f16_bits(0.0), 0);
    assert_eq!(f32_to_f16_bits(5.960_464_5e-8), 0x0001);
    for v in [0.0f32, 1.0, 0.25, 60.0, 130.0, 0.333, -7.5, 1234.0] {
        let back = f16_bits_to_f32(f32_to_f16_bits(v));
        assert!((back - v).abs() <= v.abs() * 1e-3 + 1e-7, "{v} -> {back}");
    }
}

#[test]
fn live_mask_draws_are_keyed_deterministic_and_uniform_range() {
    let a = live_mask_draws(42, 1, 7);
    assert_eq!(a, live_mask_draws(42, 1, 7));
    assert_ne!(a, live_mask_draws(42, 0, 7));
    assert_ne!(a, live_mask_draws(42, 1, 8));
    assert_ne!(a, live_mask_draws(43, 1, 7));
    assert!(a.iter().all(|&x| (0.0..1.0).contains(&x)));
    let mut mean = 0.0;
    for i in 0..4000u64 {
        mean += live_mask_draws(i, (i % 2) as u32, i * 3)[0];
    }
    mean /= 4000.0;
    assert!((mean - 0.5).abs() < 0.03, "mean {mean}");
}

/// Reference vectors produced by the trainer's host draw twin (`x * 2^32`).
#[test]
fn live_mask_draws_match_reference_twin() {
    let cases: [((u64, u32, u64), [u32; 4]); 6] = [
        ((0x2026_1205, 1, 33), [546_432_890, 1_397_873_722, 1_368_774_311, 3_709_915_998]),
        ((0, 0, 0), [651_919_620, 4_021_617_421, 905_199_091, 2_662_005_443]),
        ((42, 1, 7), [763_362_523, 1_556_037_416, 2_022_596_029, 1_400_706_218]),
        ((123_456_789_012_345, 0, 999), [4_261_424_999, 830_596_225, 4_069_918_889, 1_435_781_356]),
        ((u64::MAX, 1, (1 << 40) + 5), [875_371_556, 2_593_292_470, 1_320_149_084, 2_298_754_342]),
        ((7, 1, 1), [1_086_939_529, 57_295_409, 2_379_112_551, 4_135_781_302]),
    ];
    for ((seed, seat, dec), want) in cases {
        let got = live_mask_draws(seed, seat, dec).map(|x| (x * 4_294_967_296.0) as u32);
        assert_eq!(got, want, "key ({seed}, {seat}, {dec})");
    }
}

struct Fnv(u64);
impl Fnv {
    fn eat(&mut self, v: i64) {
        for x in v.to_le_bytes() {
            self.0 ^= u64::from(x);
            self.0 = self.0.wrapping_mul(0x0000_0100_0000_01B3);
        }
    }
}

/// Full synthetic grid (type x context x effect x remaining counters x prize
/// option x attach option x draw 0) digested exactly as the reference harness
/// digests the trainer's selection transform on the same rows (synthetic
/// override ids 901 / 902, own Active id 777).
#[test]
fn served_selection_mask_matches_reference_grid() {
    let mut desc = crate::schema::SchemaDescriptor::reference_v4();
    desc.overrides.energy_fetch_attach_ext_id = 901;
    desc.overrides.card_only_reparent_ext_id = 902;
    let cfg = LiveMaskConfig::default();
    let mut h = Fnv(0xCBF2_9CE4_8422_2325);
    let mut card = Fnv(0xCBF2_9CE4_8422_2325);
    let mut cards_kept = 0;
    let mut n = 0;
    for ty in [0, 3, 8, 9] {
        for ctx in [0, 1, 2, 3, 4, 7, 14, 16, 21] {
            for eff in [0, 901, 902, 555] {
                for rem in [None, Some(0), Some(3)] {
                    for prize in [false, true] {
                        for attach in [false, true] {
                            for d0 in [0.01, 0.1, 0.3, 0.6] {
                                let mut f = SelectionFields {
                                    select_type: ty,
                                    context: ctx,
                                    effect: eff,
                                    valid_type: true,
                                    valid_context: true,
                                    valid_effect: eff != 0,
                                    remain_damage: rem.unwrap_or(0),
                                    valid_remain_damage: rem.is_some(),
                                    ..SelectionFields::default()
                                };
                                let inputs = SelectionInputs {
                                    has_prize_option: prize,
                                    has_attach_option: attach,
                                    own_active_ext: 777,
                                };
                                served_selection_mask(&cfg, &desc, d0, &inputs, &mut f);
                                for v in [
                                    f.select_type,
                                    i32::from(f.valid_type),
                                    f.context,
                                    i32::from(f.valid_context),
                                    f.effect,
                                    i32::from(f.valid_effect),
                                    f.remain_damage,
                                    i32::from(f.valid_remain_damage),
                                ] {
                                    h.eat(i64::from(v));
                                }
                                card.eat(i64::from(f.card));
                                card.eat(i64::from(f.valid_card));
                                cards_kept += usize::from(f.card != 0);
                                n += 1;
                            }
                        }
                    }
                }
            }
        }
    }
    assert_eq!(n, 6912);
    assert_eq!(h.0, 0xcf25_ce42_4747_1b75, "selection transform diverged from reference");
    // Context card id and validity of the same rows, digested the same way.
    assert_eq!(cards_kept, 1032);
    assert_eq!(card.0, 0x3e75_9434_e210_9785, "context card diverged from reference");
}

/// Context-card outcomes of the reference transform on single grid rows
/// (synthetic override ids 901 / 902, own Active id 777).
#[test]
fn served_selection_mask_derives_the_context_card() {
    let mut desc = crate::schema::SchemaDescriptor::reference_v4();
    desc.overrides.energy_fetch_attach_ext_id = 901;
    desc.overrides.card_only_reparent_ext_id = 902;
    let cfg = LiveMaskConfig::default();
    let run = |ty, ctx, eff, attach, d0| {
        let mut f = SelectionFields {
            select_type: ty,
            context: ctx,
            effect: eff,
            valid_type: true,
            valid_context: true,
            valid_effect: eff != 0,
            ..SelectionFields::default()
        };
        let inputs = SelectionInputs {
            has_attach_option: attach,
            own_active_ext: 777,
            ..SelectionInputs::default()
        };
        served_selection_mask(&cfg, &desc, d0, &inputs, &mut f);
        (f.card, f.valid_card, f.effect, f.valid_effect)
    };
    // Entity prompt: the effect source names both the card and the effect.
    assert_eq!(run(3, 13, 555, false, 0.3), (555, true, 555, true));
    // Card-only prompts keep the card and lose the effect: attach-target of
    // the fetch-attach override, the reparent override, and promotion.
    assert_eq!(run(3, 21, 901, true, 0.3), (901, true, 0, false));
    assert_eq!(run(3, 4, 902, false, 0.3), (902, true, 0, false));
    // A switch without an effect source names the own Active.
    assert_eq!(run(3, 3, 0, false, 0.3), (777, true, 0, false));
    // Damage allocation is not an entity prompt: the card borrows the effect.
    assert_eq!(run(3, 14, 555, false, 0.3), (555, true, 555, true));
    // Text prompt: card and effect survive together below the pair threshold only.
    assert_eq!(run(8, 7, 555, false, 0.1), (555, true, 555, true));
    assert_eq!(run(8, 7, 555, false, 0.3), (0, false, 0, false));
    // Action prompts never carry a card.
    assert_eq!(run(0, 0, 555, false, 0.3), (0, false, 0, false));
    // No origin at all: nothing to name.
    assert_eq!(run(3, 13, 0, false, 0.3), (0, false, 0, false));
}

fn card_row(zone: i32, owner: i32, ext_id: i32) -> CardRow {
    CardRow {
        r: VisibleCardRef {
            def_id: CardDefId(0),
            ext_id,
        },
        src: CardSrc::OwnHand,
        zone,
        owner,
        parent: None,
        count: 1,
        raw_index: 0,
    }
}

fn option(area: i32, src: (Family, usize), tgt: Option<(Family, usize)>) -> F4Row {
    let row = |(fam, idx)| RowRef { fam, idx };
    F4Row {
        ty: 3,
        area,
        src: Some(row(src)),
        tgt: tgt.map(row),
        ..F4Row::default()
    }
}

/// `(F1a rows as (ext id, zone, owner, count), F1b ext ids, F4 (src, tgt)
/// token rows, F4 areas)` of a snapshot plan over 9 F5 rows and `n_f2` bodies.
#[allow(clippy::type_complexity)]
fn planned(
    desc: &crate::schema::SchemaDescriptor,
    n_f2: i64,
    context: i32,
    effect_ext: i32,
    buckets: [u8; 5],
    cards: &[CardRow],
    mut f4: Vec<F4Row>,
) -> (Vec<(i32, i32, i32, i32)>, Vec<i32>, Vec<(i64, i64)>, Vec<i32>) {
    let z = desc.zone_codes;
    let zones = [(z.deck, 0), (z.prizes, 0), (z.hand, 1), (z.deck, 1), (z.prizes, 1)];
    let hidden: [(i32, i32, u8); 5] = std::array::from_fn(|i| (zones[i].0, zones[i].1, buckets[i]));
    let code = PromptCode {
        select_type: 4,
        context,
    };
    let plan = snapshot_plan(desc, code, effect_ext, &hidden, &[], cards, &mut f4);
    assert!(plan.hidden.iter().all(|h| h.evidence), "snapshot rows are evidence-backed");
    let n_f1a = plan.hidden.len() as i64;
    let n_f1b = plan.seen.len() as i64;
    let offset = [0, 9, 9 + n_f2, 9 + n_f2 + n_f1a, 9 + n_f2 + n_f1a + n_f1b, 0];
    let at = |r: Option<RowRef>| r.map_or(-1, |r| plan.token_row(&offset, r));
    (
        plan.hidden.iter().map(|h| (h.ext_id, h.zone, h.owner, h.count)).collect(),
        plan.seen.iter().map(|&k| cards[k].r.ext_id).collect(),
        f4.iter().map(|r| (at(r.src), at(r.tgt))).collect(),
        f4.iter().map(|r| r.area).collect(),
    )
}

/// Reference vectors: the trainer's snapshot transform run on the same
/// synthetic native rows (recon directive id 901 here).
#[test]
fn snapshot_plan_matches_reference_vectors() {
    use Family::{F1a, F1b, F2};
    let mut desc = crate::schema::SchemaDescriptor::reference_v4();
    desc.overrides.recon_directive_ext_id = 901;
    let (z, a) = (desc.zone_codes, desc.area_codes);
    let recon = desc.selection_contexts.recon_context;

    // Empty buckets are dropped. A reference to a dropped bucket lands on the
    // last kept row before it, or on the row preceding F1a when there is none.
    let cards = [
        card_row(z.hand, 0, 501),
        card_row(z.hand, 0, 502),
        card_row(z.discard, 1, 503),
        card_row(z.discard, 1, 504),
    ];
    let f4 = vec![
        option(a.hand, (F1b, 0), None),
        option(a.hand, (F1b, 1), Some((F2, 1))),
        option(a.prize, (F1a, 1), None),
        option(a.deck, (F1a, 0), None),
        option(a.hand, (F1a, 2), None),
        option(a.deck, (F1a, 4), Some((F1b, 3))),
    ];
    let (f1a, f1b, refs, areas) = planned(&desc, 2, 22, 555, [0, 6, 0, 38, 6], &cards, f4);
    assert_eq!(f1a, [(0, z.prizes, 0, 6), (0, z.deck, 1, 38), (0, z.prizes, 1, 6)]);
    assert_eq!(f1b, [501, 502, 503, 504]);
    assert_eq!(refs, [(14, -1), (15, 10), (11, -1), (10, -1), (11, -1), (13, 17)]);
    assert_eq!(areas, [a.hand, a.hand, a.prize, a.deck, a.hand, a.deck]);

    // Top-deck look: own looking cards become named own-deck rows after the
    // buckets, their options move to the deck area, the opponent-owned
    // looking card stays.
    let look_cards = || {
        vec![
            card_row(z.hand, 0, 501),
            card_row(z.looking, 0, 502),
            card_row(z.looking, 0, 503),
            card_row(z.discard, 1, 504),
            card_row(z.looking, 0, 505),
            card_row(z.looking, 1, 506),
        ]
    };
    let cards = look_cards();
    let f4 = || {
        vec![
            option(a.trash, (F1b, 1), None),
            option(a.trash, (F1b, 4), None),
            option(a.trash, (F1b, 2), Some((F2, 0))),
            option(a.hand, (F1b, 0), None),
            option(a.trash, (F1b, 5), None),
            option(a.trash, (F1b, 3), Some((F1b, 4))),
            option(a.prize, (F1a, 1), None),
        ]
    };
    let buckets = [
        (0, z.deck, 0, 40),
        (0, z.prizes, 0, 6),
        (0, z.hand, 1, 5),
        (0, z.deck, 1, 38),
        (0, z.prizes, 1, 6),
    ];
    let named = [(502, z.deck, 0, 1), (503, z.deck, 0, 1), (505, z.deck, 0, 1)];
    let (f1a, f1b, refs, areas) = planned(&desc, 1, recon, 901, [40, 6, 5, 38, 6], &cards, f4());
    assert_eq!(f1a, [&buckets[..], &named[..]].concat());
    assert_eq!(f1b, [501, 504, 506]);
    assert_eq!(refs, [(15, -1), (17, -1), (16, 9), (18, -1), (20, -1), (19, 17), (11, -1)]);
    assert_eq!(areas, [a.deck, a.deck, a.deck, a.hand, a.trash, a.trash, a.prize]);

    // Same prompt from another effect source: nothing moves.
    let unmoved = (
        buckets.to_vec(),
        vec![501, 502, 503, 504, 505, 506],
        vec![(16, -1), (19, -1), (17, 9), (15, -1), (20, -1), (18, 19), (11, -1)],
        vec![a.trash, a.trash, a.trash, a.hand, a.trash, a.trash, a.prize],
    );
    assert_eq!(planned(&desc, 1, recon, 555, [40, 6, 5, 38, 6], &cards, f4()), unmoved);
    // Same effect source under another prompt context: nothing moves.
    assert_eq!(planned(&desc, 1, 22, 901, [40, 6, 5, 38, 6], &cards, f4()), unmoved);

    // Recon directive, but no option offers an own looking card: nothing moves.
    let none_offered = vec![option(a.hand, (F1b, 0), None), option(a.trash, (F1b, 5), None)];
    let (f1a, f1b, refs, _) = planned(&desc, 1, recon, 901, [40, 6, 5, 38, 6], &cards, none_offered);
    assert_eq!((f1a.len(), f1b.len()), (5, 6));
    assert_eq!(refs, [(15, -1), (20, -1)]);

    // A looking card offered only as a target still triggers the look, and
    // only source references change the option area.
    let as_target = vec![option(a.hand, (F1b, 0), Some((F1b, 2)))];
    let (f1a, f1b, refs, areas) = planned(&desc, 1, recon, 901, [40, 6, 5, 38, 6], &cards, as_target);
    assert_eq!((f1a.len(), f1b), (8, vec![501, 504, 506]));
    assert_eq!((refs, areas), (vec![(18, 16)], vec![a.hand]));

    // Look with empty buckets: named rows follow the kept buckets.
    let mut more = look_cards();
    more.extend((0..3).map(|_| card_row(z.hand, 0, 507)));
    let (f1a, f1b, refs, _) = planned(&desc, 1, recon, 901, [0, 6, 0, 38, 6], &more, f4());
    assert_eq!(f1a, [&[buckets[1], buckets[3], buckets[4]][..], &named[..]].concat());
    assert_eq!(f1b, [501, 504, 506, 507, 507, 507]);
    assert_eq!(refs, [(13, -1), (15, -1), (14, 9), (16, -1), (18, -1), (17, 15), (10, -1)]);
}

#[test]
fn known_deck_tops_become_positioned_named_rows_after_the_buckets() {
    let known = [
        KnownTop { ext_id: 901, owner: 0, position: 1 },
        KnownTop { ext_id: 902, owner: 0, position: 2 },
        KnownTop { ext_id: 777, owner: 1, position: 1 },
    ];
    let buckets = [(2, 0, 38), (4, 0, 6), (1, 1, 5), (2, 1, 0), (4, 1, 6)];
    let rows = |plan: &RowPlan| -> Vec<(i32, i32, i32, u8)> {
        plan.hidden.iter().filter(|h| h.bucket.is_none()).map(|h| (h.ext_id, h.zone, h.owner, h.deck_pos)).collect()
    };
    let expect = [(901, 2, 0, 1), (902, 2, 0, 2), (777, 2, 1, 1)];
    let native = RowPlan::native(&buckets, &known, 2, 3);
    assert_eq!(native.hidden.len(), 8);
    assert_eq!(rows(&native), expect);
    assert!(native.hidden[5..].iter().all(|h| h.evidence && h.count == 1));
    assert_eq!(native.hidden_at, [0, 1, 2, 3, 4, 5, 6, 7], "bucket and known-top references are unchanged");
    assert!(native.hidden[..5].iter().all(|h| h.deck_pos == 0));
    // Snapshot: empty buckets drop, named deck tops follow the kept buckets in order.
    let snap = RowPlan::snapshot(&buckets, &known, &[], &[], 2);
    assert_eq!(snap.hidden.len(), 7);
    assert_eq!(rows(&snap), expect);
    assert_eq!(snap.hidden_at, [0, 1, 2, 2, 3, 4, 5, 6]);
}

#[test]
fn native_row_plan_is_the_identity() {
    let plan = RowPlan::native(&[(2, 0, 40), (4, 0, 0), (1, 1, 5), (2, 1, 0), (4, 1, 6)], &[], 2, 3);
    assert_eq!(plan.hidden.len(), 5, "native keeps empty buckets");
    assert!(plan.hidden.iter().all(|h| !h.evidence && h.ext_id == 0));
    assert_eq!(plan.seen, [0, 1, 2]);
    let offset = [0, 9, 11, 16, 19, 0];
    let at = |fam, idx| plan.token_row(&offset, RowRef { fam, idx });
    assert_eq!((at(Family::F1a, 3), at(Family::F1b, 2), at(Family::F2, 1)), (14, 18, 10));
}

#[test]
fn served_selection_mask_spot_checks() {
    let desc = crate::schema::SchemaDescriptor::reference_v4();
    let cfg = LiveMaskConfig::default();
    let run = |ty, ctx, eff, rem: Option<i32>, d0| {
        let mut f = SelectionFields {
            select_type: ty,
            context: ctx,
            effect: eff,
            valid_type: true,
            valid_context: true,
            valid_effect: eff != 0,
            remain_damage: rem.unwrap_or(0),
            valid_remain_damage: rem.is_some(),
            ..SelectionFields::default()
        };
        served_selection_mask(&cfg, &desc, d0, &SelectionInputs::default(), &mut f);
        f
    };
    // Damage allocation with counters left keeps the budget; otherwise zeroed.
    let f = run(3, 14, 0, Some(3), 0.3);
    assert_eq!((f.remain_damage, f.valid_remain_damage), (3, true));
    let f = run(3, 21, 0, Some(3), 0.3);
    assert_eq!((f.remain_damage, f.valid_remain_damage), (0, false));
    // Text prompt: effect kept and context hidden below the pair threshold.
    let f = run(8, 7, 555, None, 0.1);
    assert_eq!((f.effect, f.valid_effect, f.context, f.valid_context), (555, true, 0, false));
    // Text prompt between thresholds: effect dropped, context kept.
    let f = run(8, 7, 555, None, 0.3);
    assert_eq!((f.effect, f.context, f.valid_context), (0, 7, true));
    // Switch is re-labelled as promotion and keeps its context.
    let f = run(3, 3, 0, None, 0.3);
    assert_eq!((f.context, f.valid_context, f.effect), (4, true, 0));
    // Setup zeroes type (validity kept), context, and effect.
    let f = run(1, 1, 555, None, 0.3);
    assert_eq!((f.select_type, f.valid_type, f.context, f.valid_context), (0, true, 0, false));
}

/// Unknown-opponent-id picks against the reference harness: both rates, eligible
/// counts 0..=6 (truncated to 5 eligible rows by the harness's 8-row layout).
#[test]
fn served_unknown_pick_matches_reference_grid() {
    const WANT: &str = "........................................000000000000000.........................001110011100111.........................001220012200122.........................002330023300233.........................012440124401244.........................012440124401244.................................................................000000000000000000000000000000..........001110011100111001110011100111..........001220012200122001220012200122..........002330023300233002330023300233..........012440124401244012440124401244..........012440124401244012440124401244..........";
    let mut got = String::new();
    let mut h = Fnv(0xCBF2_9CE4_8422_2325);
    for rate in [(79, 1659), (1, 2)] {
        for n_el in 0..7usize {
            for d2 in [0.0, 0.03, 0.0602, 0.0603, 0.5, 0.62, 0.64, 0.99] {
                for d3 in [0.0, 0.2, 0.5, 0.8, 0.999] {
                    let pick = served_unknown_pick(rate, d2, d3, n_el.min(5));
                    got.push(pick.map_or('.', |k| char::from(b'0' + k as u8)));
                    h.eat(pick.map_or(-1, |k| k as i64));
                }
            }
        }
    }
    assert_eq!(got, WANT);
    assert_eq!(h.0, 0xb656_d131_5eac_ff97);
    assert_eq!(served_unknown_pick((0, 1), 0.0, 0.0, 3), None);
}
