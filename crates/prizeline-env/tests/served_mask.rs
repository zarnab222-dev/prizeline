//! `ServedLiveMasked` is the reference live-mask transform of `NativePlayerView`.
//! The transform is replayed here cell by cell on native encodings, in the
//! reference order (static zeroes, snapshot belief, selection rewrite, unknown
//! opponent id), and must reproduce the fused masked encoding on every
//! self-play decision.

mod common;

use common::{BIG_CAPS, Game, buffers};
use prizeline_core::PromptKind;
use prizeline_env::fixtures::{FX_ITEM_SEARCH, base_ext, synthetic_card_pool, synthetic_vocab};
use prizeline_env::schema::valid_array_of;
use prizeline_env::{
    ActionAdapter, AdapterState, ArrayId, Cells, EncodedObs, Family, LiveMaskConfig, MaskKey, ObsMode,
    ObsPacker, SchemaDescriptor, SelectionFields, SelectionInputs, SemanticField as S, SlotRecord,
    live_mask_draws, served_selection_mask, served_unknown_pick,
};

const SELECTION_ROW: usize = 3;

/// Reference layout with the recon directive bound to the synthetic search
/// item's prompt. The engine names no effect source on its own top-deck prompt,
/// so the search prompt (which does, and shows looking rows) stands in to
/// exercise the top-deck-look branch.
fn descriptor() -> SchemaDescriptor {
    let mut d = SchemaDescriptor::reference_v4();
    d.overrides.recon_directive_ext_id = base_ext(FX_ITEM_SEARCH.0);
    d.prompt_codes[PromptKind::ChooseDeckSearchCard as usize].context = d.selection_contexts.recon_context;
    d
}

fn packer(mode: ObsMode) -> ObsPacker {
    let pool = synthetic_card_pool();
    ObsPacker::new(descriptor(), synthetic_vocab(), pool.card_defs.len(), mode, ActionAdapter::DittoCompat)
        .expect("packer")
}

/// Cell access to one encoding through the packer's field placement.
struct Grid<'a> {
    p: &'a ObsPacker,
    o: EncodedObs,
}

impl Grid<'_> {
    fn width(&self, arr: ArrayId) -> usize {
        self.p.widths()[arr as usize] as usize
    }

    fn rows(&self, fam: Family) -> usize {
        self.o.counts[fam as usize] as usize
    }

    fn at(&self, arr: ArrayId, row: usize, col: usize) -> f64 {
        let i = row * self.width(arr) + col;
        match &self.o.cells[arr as usize] {
            Cells::Int(c) => f64::from(c[i]),
            Cells::Float(c) => f64::from(c[i]),
        }
    }

    fn put(&mut self, arr: ArrayId, row: usize, col: usize, v: f64) {
        let i = row * self.width(arr) + col;
        match &mut self.o.cells[arr as usize] {
            Cells::Int(c) => c[i] = v as i32,
            Cells::Float(c) => c[i] = v as f32,
        }
    }

    fn get(&self, f: S, row: usize) -> f64 {
        let (arr, col) = self.p.field(f).expect("mapped");
        self.at(arr, row, col)
    }

    fn set(&mut self, f: S, row: usize, v: f64) {
        let (arr, col) = self.p.field(f).expect("mapped");
        self.put(arr, row, col, v);
    }

    /// Reference valid arrays mirror their value array column for column.
    fn valid(&self, f: S, row: usize) -> bool {
        let (arr, col) = self.p.field(f).expect("mapped");
        self.at(valid_array_of(arr).expect("valid companion"), row, col) != 0.0
    }

    fn set_valid(&mut self, f: S, row: usize, v: f64, valid: bool) {
        let (arr, col) = self.p.field(f).expect("mapped");
        self.put(arr, row, col, if valid { v } else { 0.0 });
        self.put(valid_array_of(arr).expect("valid companion"), row, col, f64::from(u8::from(valid)));
    }

    /// Rebuild every array of `fam` from `src` rows (`None` = an all-zero row).
    fn rebuild(&mut self, fam: Family, src: &[Option<usize>]) {
        for arr in ArrayId::ALL.into_iter().filter(|a| a.family() == fam) {
            let w = self.width(arr);
            self.o.cells[arr as usize] = match &self.o.cells[arr as usize] {
                Cells::Int(c) => Cells::Int(
                    src.iter()
                        .flat_map(|s| s.map_or(vec![0; w], |r| c[r * w..(r + 1) * w].to_vec()))
                        .collect(),
                ),
                Cells::Float(c) => Cells::Float(
                    src.iter()
                        .flat_map(|s| s.map_or(vec![0.0; w], |r| c[r * w..(r + 1) * w].to_vec()))
                        .collect(),
                ),
            };
        }
        self.o.counts[fam as usize] = src.len() as u32;
    }
}

/// What the replay did to one decision (coverage accounting).
#[derive(Default)]
struct Applied {
    dropped_buckets: usize,
    named_deck_rows: usize,
    unknown_id: bool,
}

/// The reference transform, replayed on a native encoding.
fn reference_mask(
    p: &ObsPacker,
    d: &SchemaDescriptor,
    cfg: &LiveMaskConfig,
    key: MaskKey,
    native: &EncodedObs,
) -> (EncodedObs, Applied) {
    let mut g = Grid {
        p,
        o: native.clone(),
    };
    let mut applied = Applied::default();
    let draws = live_mask_draws(key.seed, key.seat, key.dec_idx);

    // 1. Static zeroes.
    for group in &d.static_zero_groups {
        if cfg.mask_flags & group.mask_flag == 0 {
            continue;
        }
        for row in 0..g.rows(group.array_id.family()) {
            if group.token_filter >= 0 && g.get(S::F5Token, row) != f64::from(group.token_filter) {
                continue;
            }
            for &col in &group.col_indices {
                g.put(group.array_id, row, col as usize, 0.0);
            }
        }
    }

    // 2. Snapshot belief: drop empty hidden buckets, return a recon top-deck
    // look to the deck as named rows, and rebase every option reference.
    if cfg.snapshot_belief {
        let (n1a, n1b, n4) = (g.rows(Family::F1a), g.rows(Family::F1b), g.rows(Family::F4));
        let base = (g.rows(Family::F5) + g.rows(Family::F2)) as i64;
        let hidden_of = |r: i64| (base..base + n1a as i64).contains(&r).then(|| (r - base) as usize);
        let seen_base = base + n1a as i64;
        let seen_of =
            |r: i64| (seen_base..seen_base + n1b as i64).contains(&r).then(|| (r - seen_base) as usize);
        let keep: Vec<bool> = (0..n1a).map(|r| g.get(S::F1aMultiplicity, r) > 0.0).collect();
        let own_looking: Vec<bool> = (0..n1b)
            .map(|r| {
                g.get(S::F1bZone, r) == f64::from(d.zone_codes.looking) && g.get(S::F1bOwner, r) == 0.0
            })
            .collect();
        let refs: Vec<[i64; 2]> = (0..n4)
            .map(|r| [g.get(S::F4SrcRow, r) as i64, g.get(S::F4TgtRow, r) as i64])
            .collect();
        let recon = g.get(S::SelectContext, SELECTION_ROW) == f64::from(d.selection_contexts.recon_context)
            && g.get(S::SelectEffectExtId, SELECTION_ROW) == f64::from(d.overrides.recon_directive_ext_id);
        let top_look = recon
            && refs
                .iter()
                .flatten()
                .any(|&r| seen_of(r).is_some_and(|k| own_looking[k]));
        let moved: Vec<bool> = own_looking.iter().map(|&l| l && top_look).collect();

        // Position of a row among the kept rows up to and including it, minus one.
        let position = |flags: &[bool]| -> Vec<i64> {
            flags
                .iter()
                .scan(-1i64, |at, &f| {
                    *at += i64::from(f);
                    Some(*at)
                })
                .collect()
        };
        let hidden_pos = position(&keep);
        let look_pos = position(&moved);
        let stays: Vec<bool> = moved.iter().map(|&m| !m).collect();
        let seen_pos = position(&stays);
        let kept_hidden = keep.iter().filter(|&&k| k).count() as i64;
        let look_count = moved.iter().filter(|&&m| m).count() as i64;
        let new_n1a = kept_hidden + look_count;
        let growth = new_n1a + (n1b as i64 - look_count) - (n1a + n1b) as i64;
        applied.dropped_buckets = n1a - kept_hidden as usize;
        applied.named_deck_rows = look_count as usize;

        for (row, pair) in refs.iter().enumerate() {
            for (field, &r) in [S::F4SrcRow, S::F4TgtRow].into_iter().zip(pair) {
                let rebased = if let Some(i) = hidden_of(r) {
                    base + hidden_pos[i]
                } else if let Some(k) = seen_of(r) {
                    if moved[k] {
                        base + kept_hidden + look_pos[k]
                    } else {
                        base + new_n1a + seen_pos[k]
                    }
                } else if r >= seen_base + n1b as i64 {
                    r + growth
                } else {
                    r
                };
                g.set(field, row, rebased as f64);
            }
            if seen_of(pair[0]).is_some_and(|k| moved[k]) {
                g.set(S::F4Area, row, f64::from(d.area_codes.deck));
            }
        }

        let named: Vec<f64> = (0..n1b).filter(|&k| moved[k]).map(|k| g.get(S::F1bCardId, k)).collect();
        let mut hidden_src: Vec<Option<usize>> = (0..n1a).filter(|&r| keep[r]).map(Some).collect();
        hidden_src.resize(new_n1a as usize, None);
        g.rebuild(Family::F1a, &hidden_src);
        for row in 0..kept_hidden as usize {
            g.set(S::F1aEvidenceBacked, row, 1.0);
        }
        for (k, id) in named.into_iter().enumerate() {
            let row = kept_hidden as usize + k;
            g.set(S::F1aCardId, row, id);
            g.set(S::F1aZone, row, f64::from(d.zone_codes.deck));
            g.set(S::F1aMultiplicity, row, 1.0);
            g.set(S::F1aEvidenceBacked, row, 1.0);
            g.set(S::F1aParentRow, row, -1.0);
        }
        let seen_src: Vec<Option<usize>> = (0..n1b).filter(|&k| stays[k]).map(Some).collect();
        g.rebuild(Family::F1b, &seen_src);
        if look_count > 0 {
            let cur_deck = g.get(S::TurnOwnDeckSize, 2);
            g.set(S::TurnOwnDeckSize, 2, cur_deck + look_count as f64);
            let cur_look = g.get(S::SelectLookingCount, SELECTION_ROW);
            g.set(S::SelectLookingCount, SELECTION_ROW, cur_look - look_count as f64);
        }
    }

    // 3. Selection context and damage budget, from the cells as they now stand.
    let field = |g: &Grid<'_>, f: S| g.get(f, SELECTION_ROW) as i32;
    let mut sel = SelectionFields {
        select_type: field(&g, S::SelectType),
        context: field(&g, S::SelectContext),
        effect: field(&g, S::SelectEffectExtId),
        card: field(&g, S::SelectContextCard),
        valid_type: g.valid(S::SelectType, SELECTION_ROW),
        valid_context: g.valid(S::SelectContext, SELECTION_ROW),
        valid_effect: g.valid(S::SelectEffectExtId, SELECTION_ROW),
        valid_card: g.valid(S::SelectContextCard, SELECTION_ROW),
        remain_damage: field(&g, S::RemainDamageCounter),
        valid_remain_damage: g.valid(S::RemainDamageCounter, SELECTION_ROW),
    };
    let n4 = g.rows(Family::F4);
    let inputs = SelectionInputs {
        has_prize_option: (0..n4).any(|r| g.get(S::F4Area, r) == f64::from(d.area_codes.prize)),
        has_attach_option: (0..n4).any(|r| g.get(S::F4Type, r) == f64::from(d.f4_types.attach)),
        own_active_ext: (0..g.rows(Family::F2))
            .filter(|&r| g.get(S::F2Zone, r) == f64::from(d.zone_codes.active) && g.get(S::F2Owner, r) == 0.0)
            .map(|r| g.get(S::F2CardId, r) as i32)
            .sum(),
    };
    served_selection_mask(cfg, d, draws[0], &inputs, &mut sel);
    for (f, v, valid) in [
        (S::SelectType, sel.select_type, sel.valid_type),
        (S::SelectContext, sel.context, sel.valid_context),
        (S::SelectContextCard, sel.card, sel.valid_card),
        (S::SelectEffectExtId, sel.effect, sel.valid_effect),
        (S::RemainDamageCounter, sel.remain_damage, sel.valid_remain_damage),
    ] {
        g.set_valid(f, SELECTION_ROW, f64::from(v), valid);
    }

    // 4. Unknown opponent id: one known opponent discard row loses its id.
    let eligible: Vec<usize> = (0..g.rows(Family::F1b))
        .filter(|&r| {
            g.get(S::F1bZone, r) == f64::from(d.zone_codes.discard)
                && g.get(S::F1bOwner, r) == 1.0
                && g.get(S::F1bCardId, r) != 0.0
        })
        .collect();
    if let Some(k) = served_unknown_pick(cfg.unknown_opponent_rate, draws[2], draws[3], eligible.len()) {
        g.set(S::F1bCardId, eligible[k], 0.0);
        applied.unknown_id = true;
    }
    (g.o, applied)
}

fn assert_same(want: &EncodedObs, got: &EncodedObs, ctx: &str) {
    assert_eq!(want.counts, got.counts, "family counts {ctx}");
    for arr in ArrayId::ALL {
        assert_eq!(want.cells[arr as usize], got.cells[arr as usize], "{arr:?} {ctx}");
    }
    assert_eq!(want, got, "{ctx}");
}

#[test]
fn served_mask_is_the_reference_transform_of_the_native_encoding() {
    let d = descriptor();
    let configs = [
        LiveMaskConfig::default(),
        // Fire the unknown-id pick often.
        LiveMaskConfig {
            unknown_opponent_rate: (1, 2),
            ..LiveMaskConfig::default()
        },
        // Selection rewrite and static zeroes without the snapshot.
        LiveMaskConfig {
            snapshot_belief: false,
            ..LiveMaskConfig::default()
        },
    ];
    let native = packer(ObsMode::NativePlayerView);
    let (mut decisions, mut dropped, mut named, mut unknown, mut cards, mut f3_rows) = (0, 0, 0, 0, 0, 0);
    for (c, cfg) in configs.iter().enumerate() {
        let masked = packer(ObsMode::ServedLiveMasked(*cfg));
        for g in 0..10u64 {
            let mut game = Game::new(0x5E12 + g);
            let mut step = 0u32;
            while game.running() && step < 300 {
                step += 1;
                let chooser = game.st.chooser();
                let key = MaskKey {
                    seed: game.seed,
                    seat: chooser as u32,
                    dec_idx: u64::from(step),
                };
                let encode = |p: &ObsPacker| {
                    p.encode_as(&game.st, &game.spec, &game.ext, chooser, AdapterState::Idle, key, step)
                        .0
                };
                let (plain, got) = (encode(&native), encode(&masked));
                let (want, applied) = reference_mask(&native, &d, cfg, key, &plain);
                assert_same(&want, &got, &format!("config {c} game {g} step {step}"));

                // The body-attack rows survive the mask.
                assert_eq!(got.counts[Family::F3 as usize], plain.counts[Family::F3 as usize]);
                // The batch is still padded for the native rows.
                assert_eq!(got.seq_rows(), plain.seq_rows());
                decisions += 1;
                dropped += applied.dropped_buckets;
                named += applied.named_deck_rows;
                unknown += usize::from(applied.unknown_id);
                f3_rows += got.counts[Family::F3 as usize];
                let (arr, col) = masked.field(S::SelectContextCard).expect("mapped");
                let w = masked.widths()[arr as usize] as usize;
                if let Cells::Int(ids) = &got.cells[arr as usize] {
                    cards += usize::from(ids[SELECTION_ROW * w + col] != 0);
                }
                game.random_step();
            }
        }
    }
    assert!(decisions > 3_000, "too few decisions: {decisions}");
    assert!(dropped > 100, "empty hidden buckets never dropped: {dropped}");
    assert!(named > 100, "recon top-deck look never exercised: {named}");
    assert!(unknown > 100, "unknown-id pick never fired: {unknown}");
    assert!(cards > 100, "context card never written: {cards}");
    assert_eq!(f3_rows, 0, "F3 must emit 0 rows when no extra attack sources (depth >= 1) exist: {f3_rows}");
}

/// A decision whose mask drops rows keeps the native sequence length through
/// batch assembly, while its family counts report the emitted rows.
#[test]
fn served_mask_reports_the_native_sequence_length() {
    let native = packer(ObsMode::NativePlayerView);
    let masked = packer(ObsMode::ServedLiveMasked(LiveMaskConfig::default()));
    // Setup: no prizes are dealt yet, so both prize buckets are empty.
    let game = Game::new(0x5E12);
    let chooser = game.st.chooser();
    let encode = |p: &ObsPacker| {
        p.encode_as(&game.st, &game.spec, &game.ext, chooser, AdapterState::Idle, MaskKey::default(), 0)
            .0
    };
    let (plain, got) = (encode(&native), encode(&masked));
    let emitted = |o: &EncodedObs| o.counts[..5].iter().sum::<u32>();
    assert_eq!(plain.counts[Family::F1a as usize], 5);
    assert_eq!(got.counts[Family::F1a as usize], 3);
    assert_eq!(emitted(&got) + 2, emitted(&plain));
    assert_eq!(plain.seq_rows(), emitted(&plain));
    assert_eq!(got.seq_rows(), emitted(&plain));

    let record = SlotRecord {
        live: 1,
        ..SlotRecord::default()
    };
    let mut meta = Vec::new();
    for (p, obs) in [(&native, &plain), (&masked, &got)] {
        let mut buf = buffers(1, BIG_CAPS, false);
        let mut view = buf.view();
        let m = p.assemble(&[record], &[(0, chooser, obs)], &mut view).expect("assemble");
        assert_eq!(m.req_cap, obs.counts);
        meta.push(m.seq_len);
    }
    assert_eq!(meta[0], emitted(&plain).div_ceil(16) * 16);
    assert_eq!(meta[1], meta[0]);
}
