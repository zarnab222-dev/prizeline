use super::*;
use prizeline_env::{ArrayBuf, ArrayId, OutBuffers, PoolConfig, fixtures::*};
use std::ptr::{null, null_mut};

fn config_c(n: u32, groups: u32) -> PrizelinePoolConfigC {
    PrizelinePoolConfigC {
        n_slots: n,
        n_groups: groups,
        n_workers: 1,
        ctde_priv: 1,
        tight_seq_len: 1,
        ..Default::default()
    }
}
fn schema_c() -> PrizelineSchemaDescriptorC {
    PrizelineSchemaDescriptorC {
        token_family_order: [0, 1, 2, 3, 4],
        area_codes: [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12],
        f4_types: std::array::from_fn(|i| i as i32),
        f4_eligible_col: 6,
        ..Default::default()
    }
}
fn create_pair() -> (*mut c_void, *mut c_void) {
    create_pair_version(1)
}
fn create_pair_version(version: u32) -> (*mut c_void, *mut c_void) {
    let r = synthetic_card_pool();
    let n = r.card_defs.len();
    let ids: Vec<_> = (0..n as i32).map(|i| 100 + i).collect();
    let meta = vec![PrizelineCardObsMetaC::default(); n];
    let vocab = PrizelineVocabMapC {
        card_def_to_ext_ptr: ids.as_ptr(),
        n_defs: n as u32,
        card_meta_ptr: meta.as_ptr(),
        n_card_meta: n as u32,
        ..Default::default()
    };
    let reg = REG.insert(r.into()).unwrap();
    let (mut p, mut s) = (null_mut(), null_mut());
    unsafe {
        let cfg = config_c(1, 1);
        let schema = schema_c();
        if version == 1 {
            assert_eq!(prizeline_pool_create(reg, &cfg, &schema, &vocab, &mut p), 0);
            assert_eq!(prizeline_search_create(reg, &cfg, &schema, &vocab, &mut s), 0);
        } else {
            assert_eq!(prizeline_pool_create_versioned(reg, &cfg, &schema, null(), 0, &vocab, version, &mut p), 0);
            assert_eq!(prizeline_search_create_versioned(reg, &cfg, &schema, null(), 0, &vocab, version, &mut s), 0);
        }
        assert_eq!(prizeline_registry_destroy(reg), 0);
    }
    // The two handles own the same validated rules after registry destruction.
    let actor = POOLS.with(p, |p| Ok(p.env.catalog().clone())).unwrap();
    SEARCH.with(s, |s| {
        assert!(std::ptr::eq(actor.card_defs(), s.env.catalog().card_defs()));
        Ok(())
    }).unwrap();
    (p, s)
}
fn decks() -> (Vec<u16>, Vec<i32>) {
    let defs = match_decks(&deck_fire(), &deck_water());
    let ext = ext_ids_for(&defs);
    (defs, ext)
}
fn buffers(n: usize, caps: [u32; 6]) -> OutBuffers {
    OutBuffers::new(ArrayId::ALL.map(ArrayId::reference_width), n, caps, true)
}
fn wire(buf: &mut OutBuffers, meta: &mut PrizelineOutMeta) -> PrizelineOutView {
    let mut view = buf.view();
    let arrays = std::array::from_fn(|i| match &mut view.arrays[i] {
        ArrayBuf::I8(a) => a.as_mut_ptr().cast(),
        ArrayBuf::I16(a) => a.as_mut_ptr().cast(),
        ArrayBuf::I32(a) => a.as_mut_ptr().cast(),
        ArrayBuf::F16(a) => a.as_mut_ptr().cast(),
        ArrayBuf::F32(a) => a.as_mut_ptr().cast(),
    });
    PrizelineOutView {
        meta,
        records_ptr: view.records.as_mut_ptr(),
        active_slots_ptr: view.active_slots.as_mut_ptr(),
        acting_seats_ptr: view.acting_seats.as_mut_ptr(),
        family_count_ptr: view.family_count.as_mut_ptr(),
        arrays,
        array_row_caps: view.row_caps,
        priv_opp_hand_ptr: view.priv_opp_hand.unwrap().as_mut_ptr(),
        priv_own_prizes_ptr: view.priv_own_prizes.unwrap().as_mut_ptr(),
    }
}

#[test]
fn registry_printings_and_stale_handles() {
    unsafe {
        let mut reg = null_mut();
        assert_eq!(prizeline_registry_create_standard(null_mut()), -1);
        assert_eq!(prizeline_registry_create_standard(&mut reg), 0);
        let cards = prizeline_cards_standard::all_standard_cards();
        let mut n = 0;
        assert_eq!(prizeline_registry_card_count(reg, &mut n), 0);
        assert_eq!(n as usize, cards.len());
        let example = &cards[n as usize - 1];
        let resolve = |set: &[u8], number: &[u8], id: &mut u16| {
            prizeline_registry_resolve_printing(
                reg,
                set.as_ptr(),
                set.len() as u32,
                number.as_ptr(),
                number.len() as u32,
                id,
            )
        };
        let mut id = 0;
        assert_eq!(
            resolve(
                example.canonical_set.as_bytes(),
                example.canonical_number.as_bytes(),
                &mut id
            ),
            0
        );
        assert_eq!(u32::from(id), n - 1);
        assert_eq!(resolve(b"?", b"?", &mut id), -5);
        assert_eq!(resolve(b"", b"1", &mut id), -1);
        assert_eq!(prizeline_pool_destroy(reg), -1);
        assert_eq!(prizeline_registry_destroy(reg), 0);
        assert_eq!(prizeline_registry_card_count(reg, &mut n), -1);
        assert_eq!(prizeline_registry_destroy(reg), -1);
        assert_eq!(boundary(|_| panic!("test panic boundary")), -7);
    }
}

#[test]
fn malformed_schema_and_buffers() {
    let mut schema = schema_c();
    let mut field = PrizelineFieldSlotSpecC {
        semantic_field: u16::MAX,
        valid_col_idx: -1,
        ..Default::default()
    };
    schema.field_slots_len = 1;
    schema.field_slots_ptr = &raw const field;
    let decode =
        |s: &PrizelineSchemaDescriptorC| unsafe { boundary(|g| config::schema(g, s).map(|_| ())) };
    assert_eq!(decode(&schema), -1);
    field.semantic_field = 0;
    field.array_id = 24;
    schema.field_slots_ptr = &field;
    assert_eq!(decode(&schema), -1);
    field.array_id = 0;
    schema.field_slots_ptr = &field;
    assert_eq!(decode(&schema), 0);
    // Scaled schema constructor validates count, finiteness, and positivity without changing slot stride.
    let decode_scaled = |s: &PrizelineSchemaDescriptorC, ptr: *const f32, n: u32| unsafe {
        boundary(|g| config::schema_with_scales(g, s, ptr, n).map(|_| ()))
    };
    let good = [0.5f32];
    let bad_zero = [0.0f32];
    let bad_neg = [-1.0f32];
    let bad_nan = [f32::NAN];
    let two = [1.0f32, 0.5f32];
    assert_eq!(decode_scaled(&schema, good.as_ptr(), 1), 0);
    assert_eq!(decode_scaled(&schema, null(), 0), 0);
    assert_eq!(decode_scaled(&schema, two.as_ptr(), 2), -1);
    assert_eq!(decode_scaled(&schema, bad_zero.as_ptr(), 1), -1);
    assert_eq!(decode_scaled(&schema, bad_neg.as_ptr(), 1), -1);
    assert_eq!(decode_scaled(&schema, bad_nan.as_ptr(), 1), -1);
    let mut zero = PrizelineStaticZeroGroupC {
        token_filter: -1,
        ..Default::default()
    };
    schema.static_zero_groups_ptr = &raw const zero;
    schema.static_zero_groups_len = 1;
    assert_eq!(decode(&schema), -1);
    zero.mask_flag = 16;
    schema.static_zero_groups_ptr = &zero;
    assert_eq!(decode(&schema), 0);
    let mut m = PrizelineOutMeta::default();
    let mut b = buffers(1, [1; 6]);
    let mut v = wire(&mut b, &mut m);
    let check =
        |v: &PrizelineOutView| unsafe { boundary(|g| View::check(g, v, 1, true).map(|_| ())) };
    assert_eq!(check(&v), 0);
    v.priv_own_prizes_ptr = null_mut();
    assert_eq!(check(&v), -1);
    v.priv_own_prizes_ptr = v.priv_opp_hand_ptr;
    assert_eq!(check(&v), -1);
    let mut bad = wire(&mut b, &mut m);
    bad.records_ptr = bad.records_ptr.cast::<u8>().wrapping_add(1).cast();
    assert_eq!(check(&bad), -1);
    bad.records_ptr = null_mut();
    assert_eq!(check(&bad), -1);
    assert_eq!(
        unsafe {
            boundary(|g| {
                g.output::<i64>(std::ptr::dangling_mut(), usize::MAX)?;
                Ok(())
            })
        },
        -1
    );
}

#[test]
fn async_completion_resize_retry_and_destroy() {
    let cards = synthetic_card_pool();
    let schema = SchemaDescriptor::reference_v4();
    let vocab = synthetic_vocab();
    let mut config = PoolConfig::new(4, 1);
    config.n_groups = 2;
    config.decision_limit = 1;
    config.ctde_priv = true;
    let pool = POOLS
        .insert(Pool {
            info: PrizelineRuntimeInfo::default(),
            leased: Vec::new(),
            plan: Vec::new(),
            env: VecEnvPool::new(cards, schema, vocab, config).unwrap(),
            pending: [None, None],
            cards: 120,
        })
        .unwrap();
    let (defs, ext) = decks();
    let mut large = buffers(2, [10, 18, 5, 30, 32, 36]);
    let mut tiny = buffers(2, [0; 6]);
    let (mut m, mut small) = (PrizelineOutMeta::default(), PrizelineOutMeta::default());
    let full = wire(&mut large, &mut m);
    let view = wire(&mut tiny, &mut small);
    let mut finished = [PrizelineFinishedGame::default(); 2];
    let fp = finished.as_mut_ptr();
    let submit = |id: u32, actions: *const i32, cap: u32, v: &PrizelineOutView| unsafe {
        prizeline_pool_step_and_encode_async_submit(
            pool,
            id,
            actions,
            2,
            null(),
            null(),
            null(),
            null(),
            0,
            fp,
            cap,
            v,
        )
    };
    unsafe {
        assert_eq!(
            prizeline_pool_reset_all(
                pool,
                defs.repeat(4).as_ptr(),
                ext.repeat(4).as_ptr(),
                [11, 12, 13, 14].as_ptr(),
                4
            ),
            0
        );
        assert_eq!(prizeline_pool_encode_sync(pool, 0, &full), 0);
        let mut actions = [0, -1];
        assert_eq!(submit(0, actions.as_ptr(), 1, &view), -1);
        let mut overlap = [0i32; 28];
        let alias = PrizelineOutView {
            records_ptr: overlap.as_mut_ptr(),
            ..view
        };
        assert_eq!(submit(0, overlap.as_ptr(), 2, &alias), -1);
        assert_eq!(submit(0, [i32::MAX, -1].as_ptr(), 2, &view), -4);
        assert_eq!(submit(0, actions.as_ptr(), 2, &view), 0);
        actions.fill(12345);
        assert_eq!(submit(0, actions.as_ptr(), 2, &view), -3);
        assert_eq!(prizeline_pool_encode_sync(pool, 0, &full), -3);
        assert_eq!(
            prizeline_pool_reset_slot(pool, 3, defs.as_ptr(), ext.as_ptr(), 2),
            -3
        );
        assert_eq!(prizeline_pool_encode_sync(pool, 1, &view), -1);
        assert_eq!(prizeline_pool_encode_sync(pool, 1, &full), 0);
        let mut n = 99;
        assert_eq!(
            prizeline_pool_step_and_encode_async_wait(pool, 0, fp.cast()),
            -1
        );
        assert_eq!(
            prizeline_pool_step_and_encode_async_wait(pool, 0, &mut n),
            -2
        );
        assert_eq!(n, 1);
        assert_eq!(
            (
                finished[0].slot,
                finished[0].censored,
                finished[0].decisions,
                finished[0].seed
            ),
            (0, 1, 1, 11)
        );
        assert_eq!(small.active_count, 1);
        assert_eq!(small.req_cap[0], 9);
        assert!(small.req_cap[3] > 0 && small.req_cap[4] > 0);
        let mut grown = buffers(2, small.req_cap);
        let mut m = PrizelineOutMeta::default();
        let retry = wire(&mut grown, &mut m);
        assert_eq!(prizeline_pool_encode_sync(pool, 0, &retry), 0);
        assert_eq!(m.req_cap, small.req_cap);
        assert_eq!(grown.record(0)[prizeline_env::obs::rec::DECISION_INDEX], 1);
        assert_eq!(
            prizeline_pool_step_and_encode_async_wait(pool, 0, &mut n),
            -1
        );
        let noops = [-1, -1];
        {
            // Every input allocation dies before wait, including the refill decks.
            let (defs, ext) = decks();
            assert_eq!(
                prizeline_pool_step_and_encode_async_submit(
                    pool,
                    0,
                    noops.as_ptr(),
                    2,
                    &0,
                    defs.as_ptr(),
                    ext.as_ptr(),
                    &456,
                    1,
                    fp,
                    2,
                    &full
                ),
                0
            );
        }
        assert_eq!(
            prizeline_pool_step_and_encode_async_wait(pool, 0, &mut n),
            0
        );
        assert_eq!(n, 0);
        assert_eq!(
            POOLS
                .with(pool, |p| Ok(p.env.snapshot_slot(0)?.seed))
                .unwrap(),
            456
        );
        // Destroy must join workers without borrowing retained caller buffers.
        assert_eq!(submit(1, noops.as_ptr(), 2, &view), 0);
        assert_eq!(prizeline_pool_destroy(pool), 0);
        assert_eq!(prizeline_pool_destroy(pool), -1);
    }
}

/// `n_workers` sets the search thread count; batches above the inline threshold
/// produce records and encoded batches identical to the single-threaded pool.
#[test]
fn search_n_workers_threads_match_sequential() {
    let r = synthetic_card_pool();
    let n_defs = r.card_defs.len();
    let ids: Vec<_> = (0..n_defs as i32).map(|i| 100 + i).collect();
    let meta = vec![PrizelineCardObsMetaC::default(); n_defs];
    let vocab = PrizelineVocabMapC {
        card_def_to_ext_ptr: ids.as_ptr(),
        n_defs: n_defs as u32,
        card_meta_ptr: meta.as_ptr(),
        n_card_meta: n_defs as u32,
        ..Default::default()
    };
    let reg = REG.insert(r.into()).unwrap();
    let (defs, ext) = decks();
    let (mut pool, mut seq, mut par) = (null_mut(), null_mut(), null_mut());
    let threaded = PrizelinePoolConfigC {
        n_workers: 3,
        ..config_c(1, 1)
    };
    let n = 8;
    let mut outs = Vec::new();
    unsafe {
        assert_eq!(prizeline_pool_create(reg, &config_c(1, 1), &schema_c(), &vocab, &mut pool), 0);
        assert_eq!(prizeline_search_create(reg, &config_c(1, 1), &schema_c(), &vocab, &mut seq), 0);
        assert_eq!(prizeline_search_create(reg, &threaded, &schema_c(), &vocab, &mut par), 0);
        assert_eq!(SEARCH.with(par, |s| Ok(s.env.threads())), Ok(3));
        assert_eq!(prizeline_pool_reset_slot(pool, 0, defs.as_ptr(), ext.as_ptr(), 5), 0);
        for search in [seq, par] {
            let mut node = 0;
            assert_eq!(prizeline_search_fork_vec_slot(search, pool, 0, 7, &mut node), 0);
            let nodes = vec![node; n];
            let actions: Vec<i32> = (0..n as i32).map(|i| -(i % 2)).collect();
            let honest: Vec<u8> = (0..n as u8).map(|i| i % 2).collect();
            let nonces: Vec<u64> = (0..n as u64).map(|i| i / 2).collect();
            let mut recs = vec![PrizelineSearchRecord::default(); n];
            let mut buf = buffers(n, [10, 18, 5, 30, 32, 36]);
            let mut m = PrizelineOutMeta::default();
            let v = wire(&mut buf, &mut m);
            assert_eq!(
                prizeline_search_step_many(
                    search,
                    nodes.as_ptr(),
                    actions.as_ptr(),
                    honest.as_ptr(),
                    nonces.as_ptr(),
                    n as u32,
                    recs.as_mut_ptr(),
                    &v
                ),
                0
            );
            let recs: Vec<_> = recs.iter().map(|r| format!("{r:?}")).collect();
            outs.push((recs, buf, format!("{m:?}")));
        }
        let excessive = PrizelinePoolConfigC {
            n_workers: (prizeline_env::MAX_SEARCH_THREADS as u32) + 1,
            ..config_c(1, 1)
        };
        let mut rejected = null_mut();
        assert_eq!(
            prizeline_search_create(reg, &excessive, &schema_c(), &vocab, &mut rejected),
            PRIZELINE_ERR_INVALID_ARG
        );
        assert!(rejected.is_null());
        assert_eq!(prizeline_search_destroy(par), 0);
        assert_eq!(prizeline_search_destroy(seq), 0);
        assert_eq!(prizeline_pool_destroy(pool), 0);
        assert_eq!(prizeline_registry_destroy(reg), 0);
    }
    assert!(outs[0] == outs[1], "threaded search diverged from sequential");
}

#[test]
fn synchronous_pool_search_and_live_root() {
    let (pool, search) = create_pair();
    let (defs, ext) = decks();
    let mut buf = buffers(1, [10, 18, 5, 30, 32, 36]);
    let mut m = PrizelineOutMeta::default();
    let v = wire(&mut buf, &mut m);
    let mut node = 0;
    unsafe {
        assert_eq!(
            prizeline_pool_reset_slot(pool, 0, defs.as_ptr(), ext.as_ptr(), 5),
            0
        );
        assert_eq!(prizeline_pool_encode_sync(pool, -1, &v), 0);
        let mut fin = PrizelineFinishedGame::default();
        let mut n = 88;
        let step = |a: &i32, fin: &mut PrizelineFinishedGame, n: &mut u32| {
            prizeline_pool_step_sync(pool, -1, a, 1, null(), null(), null(), null(), 0, fin, 1, n)
        };
        assert_eq!(step(&-2, &mut fin, &mut n), -4);
        assert_eq!(
            prizeline_search_fork_vec_slot(search, pool, 0, 7, &mut node),
            0
        );
        assert_eq!(step(&0, &mut fin, &mut n), 0);
        assert_eq!(n, 0);
        let mut h = [0; 60];
        let mut p = [0; 6];
        assert_eq!(
            prizeline_pool_priv_bags(pool, &0, 1, 60, 6, h.as_mut_ptr(), p.as_mut_ptr()),
            0
        );
        assert_eq!(
            prizeline_pool_priv_bags(pool, null(), 0, 60, 6, null_mut(), null_mut()),
            0
        );
        assert_eq!(
            prizeline_pool_priv_bags(pool, &0, 1, 0, 0, null_mut(), null_mut()),
            -2
        );
        assert_eq!(
            prizeline_search_get_legal_actions(search, node, null_mut(), 0, &mut n),
            -2
        );
        assert!(n > 0);
        let mut options = vec![PrizelineLegalActionC::default(); n as usize];
        assert_eq!(
            prizeline_search_get_legal_actions(search, node, options.as_mut_ptr(), n, &mut n),
            0
        );
        let mut rec = PrizelineSearchRecord::default();
        assert_eq!(
            prizeline_search_step_many(search, &node, &0, &2, &99, 1, &mut rec, &v),
            -1
        );
        let mut tiny = buffers(1, [0; 6]);
        let mut tm = PrizelineOutMeta::default();
        let tv = wire(&mut tiny, &mut tm);
        assert_eq!(
            prizeline_search_step_many(search, &node, &0, &0, &99, 1, &mut rec, &tv),
            -2
        );
        assert_eq!(tm.req_cap[0], 9);
        assert_eq!(
            prizeline_search_step_many(search, &node, &0, &0, &99, 1, &mut rec, &v),
            0
        );
        assert_eq!(rec.child_id, node + 1);
        assert_eq!(rec.batch_row, 0);
        assert_eq!(prizeline_search_end_context(search, 7), 0);
        assert_eq!(
            prizeline_search_get_legal_actions(search, node, null_mut(), 0, &mut n),
            -1
        );
        let mut areas = [1; 120];
        areas[0] = 4;
        areas[60] = 4;
        areas[1..3].fill(2);
        areas[30] = 8;
        areas[54..60].fill(6);
        areas[114..120].fill(6);
        let mut parents = [-1; 120];
        parents[30] = 0;
        let mut owners = [0; 120];
        owners[60..].fill(1);
        let mut ids = [0u16; 120];
        ids[30] = FX_FIRE_ENERGY.0;
        let mut prints = [10; 120];
        prints[1] = 95;
        prints[2] = 54;
        let zeros = [0; 120];
        let mut snap = PrizelineLiveMainSnapshotC {
            turn: 3,
            first_player: 0,
            n_cards: 120,
            seed: 27,
            card_def_ptr: ids.as_ptr(),
            card_ext_ptr: prints.as_ptr(),
            owner_ptr: owners.as_ptr(),
            area_ptr: areas.as_ptr(),
            parent_slot_ptr: parents.as_ptr(),
            damage_ptr: zeros.as_ptr(),
            appear_flag_ptr: zeros.as_ptr(),
            ability_used_ptr: zeros.as_ptr(),
            ..Default::default()
        };
        snap.bad_status = [4, 0];
        assert_eq!(
            prizeline_search_begin_live_main(search, 9, &snap, &mut node),
            -1
        );
        let mut missing = areas;
        missing[60] = 1;
        snap.bad_status = [0, 1];
        snap.area_ptr = missing.as_ptr();
        assert_eq!(
            prizeline_search_begin_live_main(search, 9, &snap, &mut node),
            -6
        );
        snap.area_ptr = areas.as_ptr();
        assert_eq!(
            prizeline_search_begin_live_main(search, 9, &snap, &mut node),
            0
        );
        let mut opts = [PrizelineLegalActionC::default(); 64];
        assert_eq!(
            prizeline_search_get_legal_actions(search, node, opts.as_mut_ptr(), 64, &mut n),
            0
        );
        let play = opts[..n as usize].iter().find(|a| a.f4_type == 7).unwrap();
        assert_eq!(
            (play.area, play.index, play.in_play_area, play.attack_id),
            (2, 1, -1, -1)
        );
        let mut used = [0; 120];
        used[0] = 3;
        used[60] = 2;
        snap.ability_used_ptr = used.as_ptr();
        snap.ko_last_turn = 1;
        let history = PrizelineLiveMainHistoryC {
            ability_group_used: [1 << 31, 1 << 19],
            ko_traits: [0b11, 1 << 31],
            ko_attack_traits: [1, 0],
            ko_by_attack: [1, 0],
            additional_seat_flags: [
                prizeline_core::state::PRIZE_REDUCTION_USED,
                prizeline_core::state::SEAT_FLAG_KO_BY_OPP_THIS_TURN,
            ],
        };
        let previous = node;
        let contradictory = PrizelineLiveMainHistoryC {
            additional_seat_flags: [prizeline_core::state::SEAT_FLAG_SUPPORTER_PLAYED, 0], ..history
        };
        assert_eq!(prizeline_search_begin_live_main_with_history(search, 9, &snap, &contradictory, &mut node), -1);
        assert_eq!(prizeline_search_begin_live_main_with_history(
            search, 9, &PrizelineLiveMainSnapshotC { turn: 1, ..snap }, &history, &mut node), -6);
        let mut bad_used = used;
        bad_used[0] = 4;
        let invalid_mask = PrizelineLiveMainSnapshotC { ability_used_ptr: bad_used.as_ptr(), ..snap };
        assert_eq!(prizeline_search_begin_live_main(search, 9, &invalid_mask, &mut node), -1);
        assert_eq!(node, previous);
        assert_eq!(
            prizeline_search_begin_live_main_with_history(search, 9, &snap, null(), &mut node),
            -1
        );
        let invalid_bool = PrizelineLiveMainHistoryC {
            ko_by_attack: [2, 0],
            ..history
        };
        assert_eq!(
            prizeline_search_begin_live_main_with_history(
                search,
                9,
                &snap,
                &invalid_bool,
                &mut node
            ),
            -1
        );
        let invalid_traits = PrizelineLiveMainHistoryC {
            ko_attack_traits: [4, 0],
            ..history
        };
        assert_eq!(
            prizeline_search_begin_live_main_with_history(
                search,
                9,
                &snap,
                &invalid_traits,
                &mut node
            ),
            -6
        );
        assert_eq!(node, previous);
        assert_eq!(
            prizeline_search_begin_live_main_with_history(search, 9, &snap, &history, &mut node),
            0
        );
        let supporter_snap = PrizelineLiveMainSnapshotC {
            supporter_played: 1,
            ..snap
        };
        assert_eq!(
            prizeline_search_begin_live_main_with_turn_history(
                search,
                9,
                &supporter_snap,
                &history,
                1 << 29,
                &mut node
            ),
            0
        );
        SEARCH
            .with(search, |s| {
                use prizeline_core::{Seat, SettledMainHistory};
                let state = s.env.node_state(node)?;
                assert_eq!(
                    state.settled_main_history(),
                    SettledMainHistory {
                        played_supporter_traits: 1 << 29,
                        ko_traits: [3, 1 << 31],
                        ko_attack_traits: [1, 0],
                        ko_by_attack: [true, false],
                    }
                );
                assert_eq!(state.ability_group_used(Seat::P0), 1 << 31);
                assert_eq!(state.ability_group_used(Seat::P1), 1 << 19);
                assert_eq!(state.slot_ability_used_mask(0), Some(3));
                assert_eq!(state.slot_ability_used_mask(9), Some(2));
                assert_eq!(state.slot_ability_used_mask(18), None);
                assert_eq!(
                    state.seat_flags(Seat::P0),
                    prizeline_core::state::SEAT_FLAG_SUPPORTER_PLAYED
                        | prizeline_core::state::SEAT_FLAG_KO_DURING_OPP_LAST_TURN
                        | prizeline_core::state::PRIZE_REDUCTION_USED
                );
                assert_eq!(
                    state.seat_flags(Seat::P1),
                    prizeline_core::state::SEAT_FLAG_KO_BY_OPP_THIS_TURN
                );
                state.verify_invariants().unwrap();
                let legacy = s.env.node_state(previous)?;
                assert_eq!(legacy.settled_main_history(), SettledMainHistory::default());
                assert_eq!(legacy.ability_group_used(Seat::P0), 0);
                Ok(())
            })
            .unwrap();
        assert_eq!(prizeline_search_end_context(search, 9), 0);
        assert_eq!(prizeline_search_destroy(search), 0);
        assert_eq!(prizeline_pool_destroy(pool), 0);
    }
}

#[test]
fn null_entrypoints() {
    unsafe {
        assert_eq!(prizeline_registry_create_standard(null_mut()), -1);
        assert_eq!(prizeline_registry_destroy(null_mut()), -1);
        assert_eq!(prizeline_registry_card_count(null_mut(), null_mut()), -1);
        assert_eq!(
            prizeline_registry_resolve_printing(null_mut(), null(), 0, null(), 0, null_mut()),
            -1
        );
        assert_eq!(
            prizeline_pool_create(null_mut(), null(), null(), null(), null_mut()),
            -1
        );
        assert_eq!(
            prizeline_search_create(null_mut(), null(), null(), null(), null_mut()),
            -1
        );
        assert_eq!(prizeline_pool_destroy(null_mut()), -1);
        assert_eq!(prizeline_search_destroy(null_mut()), -1);
        assert_eq!(
            prizeline_pool_reset_all(null_mut(), null(), null(), null(), 0),
            -1
        );
        assert_eq!(
            prizeline_pool_reset_slot(null_mut(), 0, null(), null(), 0),
            -1
        );
        assert_eq!(prizeline_pool_encode_sync(null_mut(), 0, null()), -1);
        assert_eq!(
            prizeline_pool_step_sync(
                null_mut(),
                0,
                null(),
                0,
                null(),
                null(),
                null(),
                null(),
                0,
                null_mut(),
                0,
                null_mut()
            ),
            -1
        );
        assert_eq!(
            prizeline_pool_step_and_encode_async_submit(
                null_mut(),
                0,
                null(),
                0,
                null(),
                null(),
                null(),
                null(),
                0,
                null_mut(),
                0,
                null()
            ),
            -1
        );
        assert_eq!(
            prizeline_pool_step_and_encode_async_wait(null_mut(), 0, null_mut()),
            -1
        );
        assert_eq!(
            prizeline_pool_priv_bags(null_mut(), null(), 0, 0, 0, null_mut(), null_mut()),
            -1
        );
        assert_eq!(prizeline_search_end_context(null_mut(), 0), -1);
        assert_eq!(
            prizeline_search_fork_vec_slot(null_mut(), null_mut(), 0, 0, null_mut()),
            -1
        );
        assert_eq!(
            prizeline_search_get_legal_actions(null_mut(), 0, null_mut(), 0, null_mut()),
            -1
        );
        assert_eq!(
            prizeline_search_step_many(
                null_mut(),
                null(),
                null(),
                null(),
                null(),
                0,
                null_mut(),
                null()
            ),
            -1
        );
        assert_eq!(
            prizeline_search_begin_live_main(null_mut(), 0, null(), null_mut()),
            -1
        );
    }
}

#[test]
fn vocabulary_and_mask_configuration() {
    let ids = [11];
    let meta = [PrizelineCardObsMetaC {
        energy_provides: 0x700,
        ..Default::default()
    }];
    let mut vocab = PrizelineVocabMapC {
        card_def_to_ext_ptr: ids.as_ptr(),
        n_defs: 1,
        card_meta_ptr: meta.as_ptr(),
        n_card_meta: 0,
        ..Default::default()
    };
    let read = |v: &PrizelineVocabMapC| unsafe {
        boundary(|g| {
            let mapped = config::vocab(g, v, 1)?;
            assert_eq!(mapped.card_meta[0].energy_provides, 0x700);
            Ok(())
        })
    };
    assert_eq!(read(&vocab), -1);
    vocab.n_card_meta = 1;
    assert_eq!(read(&vocab), 0);
    let mut cfg = config_c(2, 2);
    cfg.obs_mode = 1;
    cfg.mask_flags = 16 | 256 | 512;
    cfg.unknown_opponent_rate = 0.25;
    let prizeline_env::ObsMode::ServedLiveMasked(mask) = config::config(cfg).unwrap().obs_mode
    else {
        panic!("missing mask")
    };
    assert!(mask.selection_context && mask.snapshot_belief && mask.damage_budget);
    assert_eq!(mask.mask_flags, 16);
    assert_eq!(
        f64::from(mask.unknown_opponent_rate.0) / f64::from(mask.unknown_opponent_rate.1),
        0.25
    );
    cfg.unknown_opponent_rate = f32::NAN;
    assert!(config::config(cfg).is_err());
}

#[test]
fn search_mark_revealed_hand_and_ability_group_mask() {
    // Synthetic pool with an ability carrying named_group_bit = Some(5) on def 0.
    let mut r = synthetic_card_pool();
    let mut ab = prizeline_core::spec::AbilityDef::new(prizeline_core::SimpleEffect::Draw { count: 1 });
    ab.named_group_bit = Some(5);
    r.card_defs[0].ability = Some(ab);

    let n_defs = r.card_defs.len();
    let ids: Vec<_> = (0..n_defs as i32).map(|i| 100 + i).collect();
    let meta = vec![PrizelineCardObsMetaC::default(); n_defs];
    let vocab = PrizelineVocabMapC {
        card_def_to_ext_ptr: ids.as_ptr(),
        n_defs: n_defs as u32,
        card_meta_ptr: meta.as_ptr(),
        n_card_meta: n_defs as u32,
        ..Default::default()
    };
    let (defs, ext) = decks();
    let spec = r.match_spec(&defs).unwrap();
    let reg = REG.insert(r.into()).unwrap();
    let (mut pool, mut search) = (null_mut(), null_mut());
    unsafe {
        // 1. prizeline_registry_ability_group_mask checks valid, zero, and out-of-range defs.
        let mut mask = u32::MAX;
        assert_eq!(prizeline_registry_ability_group_mask(reg, 0, &mut mask), PRIZELINE_OK);
        assert_eq!(mask, 1u32 << 5);
        assert_eq!(prizeline_registry_ability_group_mask(reg, 1, &mut mask), PRIZELINE_OK);
        assert_eq!(mask, 0);
        assert_eq!(
            prizeline_registry_ability_group_mask(reg, n_defs as u16, &mut mask),
            PRIZELINE_ERR_UNSUPPORTED_CARD
        );
        assert_eq!(
            prizeline_registry_ability_group_mask(reg, 0, null_mut()),
            PRIZELINE_ERR_INVALID_ARG
        );

        // 2. prizeline_search_mark_revealed_hand pins revealed opponent hand cards across honest=true.
        assert_eq!(prizeline_pool_create(reg, &config_c(1, 1), &schema_c(), &vocab, &mut pool), 0);
        assert_eq!(prizeline_search_create(reg, &config_c(1, 1), &schema_c(), &vocab, &mut search), 0);
        assert_eq!(prizeline_pool_reset_slot(pool, 0, defs.as_ptr(), ext.as_ptr(), 17), 0);
        let mut node = 0;
        assert_eq!(prizeline_search_fork_vec_slot(search, pool, 0, 1, &mut node), 0);

        // Inspect opponent's current hand def_ids on the forked node.
        let (opp_seat, opp_hand_defs) = SEARCH
            .with(search, |s| {
                let st = s.env.node_state(node)?;
                let opp = st.chooser().opponent();
                Ok((opp, st.hand_defs(&spec, opp)))
            })
            .unwrap();
        assert!(!opp_hand_defs.is_empty());
        let pinned_def = opp_hand_defs[0].0;

        // Validation checks: bad seat, bad def_id, bad node, empty slice.
        let mut marked = 99u32;
        assert_eq!(
            prizeline_search_mark_revealed_hand(search, node, 2, &pinned_def, 1, &mut marked),
            PRIZELINE_ERR_INVALID_ARG
        );
        let bad_def = n_defs as u16;
        assert_eq!(
            prizeline_search_mark_revealed_hand(search, node, opp_seat as i32, &bad_def, 1, &mut marked),
            PRIZELINE_ERR_UNSUPPORTED_CARD
        );
        assert_eq!(
            prizeline_search_mark_revealed_hand(search, 999999, opp_seat as i32, &pinned_def, 1, &mut marked),
            PRIZELINE_ERR_INVALID_ARG
        );
        assert_eq!(
            prizeline_search_mark_revealed_hand(search, node, opp_seat as i32, null(), 0, &mut marked),
            PRIZELINE_OK
        );
        assert_eq!(marked, 0);

        // Mark exactly 1 copy of `pinned_def` in opponent's hand.
        assert_eq!(
            prizeline_search_mark_revealed_hand(search, node, opp_seat as i32, &pinned_def, 1, &mut marked),
            PRIZELINE_OK
        );
        assert_eq!(marked, 1);

        // Verify across 6 honest=true no-op steps with distinct nonces that the pinned copy stays in
        // opponent's hand with REVEAL_PUBLIC set.
        let k = 6usize;
        let nodes = vec![node; k];
        let actions = vec![-1i32; k];
        let honest = vec![1u8; k];
        let nonces: Vec<u64> = (1..=k as u64).map(|i| i * 97 + 13).collect();
        let mut recs = vec![PrizelineSearchRecord::default(); k];
        let mut buf = buffers(k, [10, 18, 5, 30, 32, 36]);
        let mut m = PrizelineOutMeta::default();
        let v = wire(&mut buf, &mut m);
        assert_eq!(
            prizeline_search_step_many(
                search,
                nodes.as_ptr(),
                actions.as_ptr(),
                honest.as_ptr(),
                nonces.as_ptr(),
                k as u32,
                recs.as_mut_ptr(),
                &v
            ),
            PRIZELINE_OK
        );
        for rec in &recs {
            let rev = SEARCH
                .with(search, |s| {
                    let st = s.env.node_state(rec.child_id)?;
                    Ok(st.revealed_hand_defs(&spec, opp_seat))
                })
                .unwrap();
            assert!(
                rev.iter().any(|d| d.0 == pinned_def),
                "pinned revealed hand card was lost under honest=true resampling: {rev:?}"
            );
        }

        assert_eq!(prizeline_search_destroy(search), 0);
        assert_eq!(prizeline_pool_destroy(pool), 0);
        assert_eq!(prizeline_registry_destroy(reg), 0);
    }
}

/// Minimal JSON value + parser for validating `prizeline_pool_snapshot_json` (std only).
#[derive(Debug, Clone, PartialEq)]
enum J {
    Null,
    Bool(bool),
    Num(f64),
    Str(String),
    Arr(Vec<J>),
    Obj(Vec<(String, J)>),
}
impl J {
    fn get(&self, k: &str) -> &J {
        match self {
            J::Obj(m) => &m.iter().find(|(key, _)| key == k).unwrap_or_else(|| panic!("missing key {k}")).1,
            _ => panic!("not an object looking up {k}"),
        }
    }
    fn keys(&self) -> Vec<&str> {
        match self {
            J::Obj(m) => m.iter().map(|(k, _)| k.as_str()).collect(),
            _ => panic!("not an object"),
        }
    }
    fn arr(&self) -> &[J] {
        match self {
            J::Arr(v) => v,
            _ => panic!("not an array: {self:?}"),
        }
    }
    fn num(&self) -> f64 {
        match self {
            J::Num(n) => *n,
            _ => panic!("not a number: {self:?}"),
        }
    }
    fn str(&self) -> &str {
        match self {
            J::Str(s) => s,
            _ => panic!("not a string: {self:?}"),
        }
    }
}
fn parse_json(s: &str) -> J {
    fn ws(b: &[u8], i: &mut usize) {
        while *i < b.len() && b[*i].is_ascii_whitespace() {
            *i += 1;
        }
    }
    fn string(s: &str, i: &mut usize) -> String {
        let b = s.as_bytes();
        assert_eq!(b[*i], b'"');
        *i += 1;
        let mut out = String::new();
        loop {
            let c = s[*i..].chars().next().expect("unterminated string");
            *i += c.len_utf8();
            match c {
                '"' => return out,
                '\\' => {
                    let e = b[*i];
                    *i += 1;
                    match e {
                        b'"' => out.push('"'),
                        b'\\' => out.push('\\'),
                        b'/' => out.push('/'),
                        b'n' => out.push('\n'),
                        b'r' => out.push('\r'),
                        b't' => out.push('\t'),
                        b'b' => out.push('\u{8}'),
                        b'f' => out.push('\u{c}'),
                        b'u' => {
                            let code = u32::from_str_radix(&s[*i..*i + 4], 16).expect("bad \\u escape");
                            *i += 4;
                            out.push(char::from_u32(code).expect("surrogates unsupported"));
                        }
                        _ => panic!("bad escape"),
                    }
                }
                c => {
                    assert!(u32::from(c) >= 0x20, "raw control char in string");
                    out.push(c);
                }
            }
        }
    }
    fn value(s: &str, i: &mut usize) -> J {
        let b = s.as_bytes();
        ws(b, i);
        let v = match b[*i] {
            b'{' => {
                *i += 1;
                let mut m = Vec::new();
                ws(b, i);
                if b[*i] == b'}' {
                    *i += 1;
                } else {
                    loop {
                        ws(b, i);
                        let k = string(s, i);
                        ws(b, i);
                        assert_eq!(b[*i], b':');
                        *i += 1;
                        let v = value(s, i);
                        assert!(m.iter().all(|(key, _): &(String, J)| *key != k), "duplicate key {k}");
                        m.push((k, v));
                        ws(b, i);
                        *i += 1;
                        match b[*i - 1] {
                            b',' => continue,
                            b'}' => break,
                            c => panic!("expected , or }} got {}", c as char),
                        }
                    }
                }
                J::Obj(m)
            }
            b'[' => {
                *i += 1;
                let mut v = Vec::new();
                ws(b, i);
                if b[*i] == b']' {
                    *i += 1;
                } else {
                    loop {
                        v.push(value(s, i));
                        ws(b, i);
                        *i += 1;
                        match b[*i - 1] {
                            b',' => continue,
                            b']' => break,
                            c => panic!("expected , or ] got {}", c as char),
                        }
                    }
                }
                J::Arr(v)
            }
            b'"' => J::Str(string(s, i)),
            b't' if s[*i..].starts_with("true") => {
                *i += 4;
                J::Bool(true)
            }
            b'f' if s[*i..].starts_with("false") => {
                *i += 5;
                J::Bool(false)
            }
            b'n' if s[*i..].starts_with("null") => {
                *i += 4;
                J::Null
            }
            _ => {
                let start = *i;
                while *i < b.len() && matches!(b[*i], b'-' | b'+' | b'.' | b'e' | b'E' | b'0'..=b'9') {
                    *i += 1;
                }
                J::Num(s[start..*i].parse().unwrap_or_else(|_| panic!("bad number at {start}")))
            }
        };
        ws(b, i);
        v
    }
    let mut i = 0;
    let v = value(s, &mut i);
    assert_eq!(i, s.len(), "trailing bytes after JSON document");
    v
}

const RECORD_WIDTH: usize = 14; // wire record: SlotRecord + batchRow at 7
const SNAP_PLAYER_KEYS: [&str; 9] = [
    "active", "bench", "hand", "prizes", "deckCount", "discardCount", "discardTop", "discardRecent", "status",
];
const SNAP_MON_KEYS: [&str; 7] = ["name", "hp", "maxHp", "dmg", "energies", "tools", "new"];
const ENERGY_KEYS: [&str; 11] = [
    "grass", "fire", "water", "lightning", "psychic", "fighting", "dark", "metal", "dragon", "colorless", "fairy",
];

/// Two-call sizing protocol, returning the parsed document.
fn snapshot(pool: *mut c_void, slot: u32) -> J {
    let mut len = 0u32;
    unsafe {
        assert_eq!(prizeline_pool_snapshot_json(pool, slot, null_mut(), 0, &mut len), -2);
        assert!(len > 2);
        let mut short = vec![0u8; len as usize - 1];
        let mut len2 = 0u32;
        assert_eq!(
            prizeline_pool_snapshot_json(pool, slot, short.as_mut_ptr(), len - 1, &mut len2),
            -2
        );
        assert_eq!(len2, len, "BUFFER_TOO_SMALL reports the same size");
        assert!(short.iter().all(|&b| b == 0), "nothing written on BUFFER_TOO_SMALL");
        let mut buf = vec![0xAAu8; len as usize + 16];
        let mut len3 = 0u32;
        assert_eq!(
            prizeline_pool_snapshot_json(pool, slot, buf.as_mut_ptr(), buf.len() as u32, &mut len3),
            0
        );
        assert_eq!(len3, len);
        assert!(buf[len as usize..].iter().all(|&b| b == 0xAA), "no bytes past out_len");
        parse_json(std::str::from_utf8(&buf[..len as usize]).expect("utf-8"))
    }
}

fn check_board(doc: &J) {
    for k in ["turn", "firstPlayer", "supporterPlayed", "energyAttached", "retreated", "stadium", "players", "select"] {
        doc.get(k);
    }
    let players = doc.get("players").arr();
    assert_eq!(players.len(), 2);
    for p in players {
        assert_eq!(p.keys(), SNAP_PLAYER_KEYS);
        assert!(p.get("active").arr().len() <= 1);
        assert!(p.get("bench").arr().len() <= 8);
        for mon in p.get("active").arr().iter().chain(p.get("bench").arr()) {
            assert_eq!(mon.keys(), SNAP_MON_KEYS);
            let (hp, max_hp, dmg) = (mon.get("hp").num(), mon.get("maxHp").num(), mon.get("dmg").num());
            assert!(max_hp > 0.0 && dmg >= 0.0);
            assert_eq!(hp, (max_hp - dmg).max(0.0));
            for e in mon.get("energies").arr() {
                assert!(ENERGY_KEYS.contains(&e.get("key").str()));
                assert!(!e.get("name").str().is_empty());
            }
        }
        for c in p.get("hand").arr() {
            assert!(!c.get("name").str().is_empty());
        }
        let recent = p.get("discardRecent").arr();
        let count = p.get("discardCount").num() as usize;
        assert_eq!(recent.len(), count.min(5));
        match p.get("discardTop") {
            J::Null => assert_eq!(count, 0),
            top => assert_eq!(top.get("name").str(), recent.last().unwrap().str()),
        }
        assert!(p.get("prizes").num() <= 6.0);
    }
}

#[test]
fn snapshot_json_contract_and_action_alignment() {
    let r = synthetic_card_pool();
    let n = r.card_defs.len();
    let ids: Vec<_> = (0..n as i32).map(|i| 100 + i).collect();
    let meta = vec![PrizelineCardObsMetaC::default(); n];
    let vocab = PrizelineVocabMapC {
        card_def_to_ext_ptr: ids.as_ptr(),
        n_defs: n as u32,
        card_meta_ptr: meta.as_ptr(),
        n_card_meta: n as u32,
        ..Default::default()
    };
    let cfg = PrizelinePoolConfigC {
        action_adapter: 1, // ditto_compat, as the Matchup Lab drives it
        ..config_c(2, 1)
    };
    let (defs, ext) = decks();
    let mut buf = buffers(2, [16, 32, 16, 64, 64, 64]);
    let mut m = PrizelineOutMeta::default();
    let v = wire(&mut buf, &mut m);
    unsafe {
        let reg = REG.insert(r.into()).unwrap();
        let mut pool = null_mut();
        assert_eq!(prizeline_pool_create(reg, &cfg, &schema_c(), &vocab, &mut pool), 0);
        let mut len = 0u32;
        // Null / stale handles, null out_len, never-reset and out-of-range slots.
        assert_eq!(prizeline_pool_snapshot_json(null_mut(), 0, null_mut(), 0, &mut len), -1);
        assert_eq!(prizeline_pool_snapshot_json(reg, 0, null_mut(), 0, &mut len), -1);
        assert_eq!(prizeline_pool_snapshot_json(pool, 0, null_mut(), 0, null_mut()), -1);
        assert_eq!(prizeline_pool_snapshot_json(pool, 0, null_mut(), 0, &mut len), -1);
        let both_defs: Vec<u16> = defs.iter().chain(&defs).copied().collect();
        let both_ext: Vec<i32> = ext.iter().chain(&ext).copied().collect();
        assert_eq!(
            prizeline_pool_reset_all(pool, both_defs.as_ptr(), both_ext.as_ptr(), [11u64, 12].as_ptr(), 2),
            0
        );
        assert_eq!(prizeline_pool_snapshot_json(pool, 2, null_mut(), 0, &mut len), -1);
        assert_eq!(prizeline_pool_snapshot_json(pool, u32::MAX, null_mut(), 0, &mut len), -1);

        let initial = snapshot(pool, 0);
        assert!(!initial.keys().contains(&"resolvingTrainer"));
        check_board(&initial);
        let mut seen_types = std::collections::BTreeSet::new();
        let mut saw_submit = false;
        let mut saw_board = false;
        let mut terminal_checked = [false; 2];
        let mut fin = [PrizelineFinishedGame::default(); 2];
        for decision in 0..5000u32 {
            assert_eq!(prizeline_pool_encode_sync(pool, -1, &v), 0);
            let mut actions = [-1i32; 2];
            for slot in 0..2usize {
                let rec = &buf.records[slot * RECORD_WIDTH..(slot + 1) * RECORD_WIDTH];
                let (live, terminal, select_player, can_submit, visible) = (rec[0], rec[1], rec[3], rec[11], rec[12]);
                let doc = snapshot(pool, slot as u32);
                check_board(&doc);
                let sel = doc.get("select");
                if terminal == 1 {
                    assert_eq!(sel.get("seat").num(), -1.0);
                    assert_eq!(sel.get("promptType").str(), "Terminal");
                    assert_eq!(sel.get("promptContext").str(), "GameOver");
                    assert!(sel.get("options").arr().is_empty());
                    terminal_checked[slot] = true;
                    continue;
                }
                assert_eq!(live, 1);
                assert_eq!(sel.get("seat").num(), f64::from(select_player));
                let ptype = sel.get("promptType").str().to_owned();
                assert!(["Main", "Select", "YesNo"].contains(&ptype.as_str()), "{ptype}");
                assert!(!sel.get("promptContext").str().is_empty());
                let opts = sel.get("options").arr();
                assert_eq!(opts.len(), visible as usize, "options cover every encoded column");
                for (i, o) in opts.iter().enumerate() {
                    assert_eq!(o.keys(), ["action", "label"]);
                    assert_eq!(o.get("action").num(), i as f64, "action index == F4 column");
                    let label = o.get("label").str();
                    assert!(!label.is_empty() && !label.starts_with("Action#"));
                }
                if can_submit == 1 {
                    saw_submit = true;
                    assert!(opts.last().unwrap().get("label").str().starts_with("Done"));
                }
                saw_board |= doc.get("players").arr().iter().all(|p| !p.get("active").arr().is_empty());
                seen_types.insert(ptype);
                // Deterministic spread over the columns; every column must step cleanly.
                actions[slot] = ((decision as i32) * 7 + slot as i32 * 3) % visible;
            }
            if terminal_checked == [true, true] {
                break;
            }
            let mut count = 0u32;
            assert_eq!(
                prizeline_pool_step_sync(
                    pool, -1, actions.as_ptr(), 2, null(), null(), null(), null(), 0,
                    fin.as_mut_ptr(), 2, &mut count
                ),
                0
            );
        }
        assert_eq!(terminal_checked, [true, true], "both games reached a terminal snapshot");
        assert!(seen_types.contains("Main") && seen_types.contains("Select"), "{seen_types:?}");
        assert!(saw_submit && saw_board);
        assert_eq!(prizeline_pool_destroy(pool), 0);
        assert_eq!(prizeline_pool_snapshot_json(pool, 0, null_mut(), 0, &mut len), -1);
        assert_eq!(prizeline_registry_destroy(reg), 0);
    }
}

#[test]
fn public_trainer_stays_in_the_v2_spectator_snapshot_until_resolution() {
    use prizeline_core::{Action, MatchState, Phase, Seat, StepOutcome};
    use prizeline_env::{AdapterState, SlotSnapshot};
    let cards = synthetic_card_pool();
    let decks = [FX_BASIC_FIRE.0, FX_ITEM_SEARCH.0].repeat(60);
    let spec = cards.match_spec(&decks).unwrap().with_deferred_trainer_discard();
    let mut state = MatchState::new_initial(&spec, 41, 0, Seat::P0);
    let mut next = state.advance(&spec);
    while state.phase() != Phase::Main {
        next = match next {
            StepOutcome::Decision { .. } => {
                let a = state.legal_actions(&spec).as_slice()[0];
                state.apply_action(&spec, a).unwrap()
            }
            StepOutcome::Chance { .. } => state.sample_chance(&spec).unwrap().1,
            other => panic!("unexpected setup result {other:?}"),
        };
    }
    state.apply_action(&spec, Action::PlayTrainer { def_id: FX_ITEM_SEARCH }).unwrap();
    let mut snap = SlotSnapshot {
        state, spec: spec.into(), deck_ext_ids: Box::new([0; 120]),
        adapter_state: AdapterState::Idle, seed: 41, decisions: 0,
    };
    let catalog = CardCatalog::from(cards);
    let render = |s: &SlotSnapshot| parse_json(&snapshot::render(&catalog, &PoolConfig::new(1, 1), s));
    let during = render(&snap);
    assert_eq!(during.get("resolvingTrainer").get("seat").num(), 0.0);
    assert_eq!(during.get("resolvingTrainer").get("name").str(), "Card 8");
    assert_eq!(during.get("players").arr()[0].get("discardCount").num(), 0.0);
    let mut next = snap.state.apply_action(&snap.spec, Action::Done).unwrap();
    while let StepOutcome::Chance { .. } = next {
        next = snap.state.sample_chance(&snap.spec).unwrap().1;
    }
    let after = render(&snap);
    assert_eq!(after.get("resolvingTrainer"), &J::Null);
    assert_eq!(after.get("players").arr()[0].get("discardCount").num(), 1.0);
}

#[test]
fn snapshot_json_escapes_strings() {
    let mut s = String::new();
    snapshot::escape(&mut s, "Ace\u{2019}s \"Card\"\\\n\t\u{1}é");
    assert_eq!(parse_json(&s), J::Str("Ace\u{2019}s \"Card\"\\\n\t\u{1}é".to_owned()));
}

#[test]
fn versioned_printings_and_fused_retry_commit_once() {
    let (defs, _) = decks();
    let ids: Vec<_> = defs.iter().enumerate().map(|(i, &d)| match i % 3 {
        0 => 0,
        1 => 100 + i32::from(d),
        _ => 1100 + i32::from(d),
    }).collect();
    for version in [1, 2] {
        let (p, s) = create_pair_version(version);
        let mut full = buffers(1, [16, 18, 64, 80, 64, 36]);
        let mut meta = PrizelineOutMeta::default();
        let view = wire(&mut full, &mut meta);
        let mut small = buffers(1, [0; 6]);
        let mut need = PrizelineOutMeta::default();
        let tiny = wire(&mut small, &mut need);
        let mut game = PrizelineFinishedGame::default();
        let mut n = 100;
        unsafe {
            assert_eq!(prizeline_pool_reset_slot(p, 0, defs.as_ptr(), ids.as_ptr(), 5), 0);
            assert_eq!(prizeline_pool_encode_sync(p, -1, &view), 0);
            let next = |v, game: &mut _, n: &mut _| prizeline_pool_step_and_encode_sync(
                p, -1, &0, 1, null(), null(), null(), null(), 0, game, 1, n, v,
            );
            assert_eq!(next(&tiny, &mut game, &mut n), -2);
            assert!(need.req_cap[0] > 0);
            assert_eq!(n, 0);
            assert_eq!(prizeline_pool_encode_sync(p, -1, &view), 0);
            assert_eq!(full.record(0)[prizeline_env::obs::rec::DECISION_INDEX], 1);
            for _ in 0..12 {
                if full.priv_own_prizes.as_ref().unwrap()[0] > 0 { break; }
                assert_eq!(next(&view, &mut game, &mut n), 0);
                assert_eq!(n, 0);
            }
            let (mut hand, mut prizes) = ([-99; 60], [-99; 6]);
            assert_eq!(prizeline_pool_priv_bags(p, &0, 1, 60, 6, hand.as_mut_ptr(), prizes.as_mut_ptr()), 0);
            assert_eq!(prizes[0], 101);
            assert_eq!(hand[..] == full.priv_opp_hand.as_deref().unwrap()[..], version == 2);
            assert_eq!(prizes[..] == full.priv_own_prizes.as_deref().unwrap()[..], version == 2);
            assert_eq!(prizes[5], if version == 2 { 1105 } else { 111 });
            let mut root = 0;
            assert_eq!(prizeline_search_fork_vec_slot(s, p, 0, 77, &mut root), 0);
            assert_eq!(prizeline_search_destroy(s), 0);
            assert_eq!(prizeline_pool_destroy(p), 0);
        }
    }
}

#[test]
fn scheduled_ffi_leases_cover_all_outputs_and_survive_rejected_calls() {
    let (p, s) = create_pair_version(2);
    let (defs, ext) = decks();
    let mut b = buffers(1, [16, 18, 64, 80, 64, 36]);
    let mut meta = PrizelineOutMeta::default();
    let view = wire(&mut b, &mut meta);
    let (mut id, mut episode, mut count) = (0, 0, 0);
    let mut span = PrizelinePolicySpan { policy: 0, first_row: 0, rows: 0, padded_rows: 0, seq_len: 0 };
    let batch = PrizelineBatchView {
        view: &view, spans: &mut span, episodes: &mut episode, span_count: &mut count,
        ticket: &mut id, capacity: 1,
    };
    unsafe {
        assert_eq!(prizeline_pool_reset_slot(p, 0, defs.as_ptr(), ext.as_ptr(), 4), 0);
        assert_eq!(prizeline_pool_configure_batches(p, [7, 7].as_ptr(), 1, 8, 1), 0);
        assert_eq!(prizeline_pool_batch_encode(p, -1, 0, &batch), 0);
        assert_eq!((count, span.policy, span.rows, span.padded_rows), (1, 7, 1, 8));
        let t = id;
        let mut root = 0;
        let mut plan = PrizelineInferenceBatch::default();
        let mut required = 0;
        assert_eq!(prizeline_pool_inference_batches(p, t, 0, null_mut(), 0, &mut required), -2);
        assert_eq!(required, 1);
        assert_eq!(prizeline_pool_inference_batches(p, t, 0, &mut plan, 1, &mut required), 0);
        assert_eq!((plan.rows, plan.padded_rows), ([1, 0], 8));
        // Other APIs on the same handle cannot overwrite an outstanding transfer.
        assert_eq!(prizeline_search_fork_vec_slot(s, p, 0, 3, batch.episodes.cast()), -1);
        assert_eq!(prizeline_pool_terminal_reason(p, 0, view.records_ptr.cast()), -1);
        assert_eq!(prizeline_pool_terminal_reason(p, 0, batch.spans.cast()), -1);
        assert_eq!(prizeline_search_fork_vec_slot(s, p, 0, 3, &mut root), 0);
        assert_eq!(prizeline_pool_batch_release(p, t), 0);
        assert_eq!(prizeline_pool_batch_submit(
            p, -1, t, &0, 1, null(), null(), null(), null(), 0
        ), 0);
        let mut done = PrizelineFinishedGame::default();
        let mut ready = 2;
        assert_eq!(prizeline_pool_batch_ready(p, -1, &mut ready), 0);
        assert!(ready <= 1);
        // An invalid completion sink must not consume the pending result.
        assert_eq!(prizeline_pool_batch_wait(p, -1, 0, &batch, &mut done, 1, batch.span_count), -1);
        let mut n = 99;
        assert_eq!(prizeline_pool_batch_wait(p, -1, 0, &batch, &mut done, 1, &mut n), 0);
        assert_eq!(n, 0);
        assert_ne!(id, t);
        assert_eq!(episode, t);
        assert_eq!(prizeline_pool_batch_release(p, id), 0);
        assert_eq!(prizeline_pool_destroy(p), 0);
        assert_eq!(prizeline_search_destroy(s), 0);
    }
}

#[test]
fn live_main_effects_import_validation_and_lifecycle() {
    unsafe {
        let mut reg: *mut c_void = null_mut();
        assert_eq!(prizeline_registry_create_standard(&mut reg), 0);
        let resolve = |sc: &str, cn: &str| -> u16 {
            let mut d = 0u16;
            assert_eq!(
                prizeline_registry_resolve_printing(
                    reg,
                    sc.as_ptr(),
                    sc.len() as u32,
                    cn.as_ptr(),
                    cn.len() as u32,
                    &mut d,
                ),
                0,
                "missing printing {sc}-{cn}"
            );
            d
        };
        let dreepy = resolve("TWM", "128");
        let drakloak = resolve("TWM", "129");
        let switch_item = resolve("SVI", "194");
        let basic_psychic = resolve("MEE", "9");

        let mut n_defs = 0u32;
        assert_eq!(prizeline_registry_card_count(reg, &mut n_defs), 0);
        let ext_map: Vec<i32> = (0..n_defs as i32).map(|i| 1000 + i).collect();
        let meta_map = vec![PrizelineCardObsMetaC::default(); n_defs as usize];
        let vocab = PrizelineVocabMapC {
            card_def_to_ext_ptr: ext_map.as_ptr(),
            n_defs,
            card_meta_ptr: meta_map.as_ptr(),
            n_card_meta: n_defs,
            ..Default::default()
        };
        let schema = schema_c();
        let mut search: *mut c_void = null_mut();
        let cfg = PrizelinePoolConfigC {
            action_adapter: 1,
            ..config_c(6, 1)
        };
        assert_eq!(prizeline_search_create(reg, &cfg, &schema, &vocab, &mut search), 0);

        // Seat 0 active Dreepy (retreat 1, with 1 Psychic Energy), 1 bench Dreepy,
        // Hand: [Switch (Item), Drakloak (Stage 1 evolution)]. Turn 3, first_player=0 -> seat 0 acts.
        let mut defs = [basic_psychic; 120];
        let mut exts = [100i32; 120];
        let mut owners = [0i32; 120];
        owners[60..].fill(1);
        let mut areas = [1i32; 120]; // deck
        let mut parents = [-1i32; 120];
        let zeros = [0i32; 120];

        // Seat 0: active=0 (Dreepy), energy attached to active=30, bench=1 (Dreepy), energy attached to bench=31,
        // hand=2 (Switch), 3 (Drakloak), prizes=54..60
        defs[0] = dreepy; areas[0] = 4;
        defs[1] = dreepy; areas[1] = 5;
        defs[2] = switch_item; areas[2] = 2; exts[2] = 200;
        defs[3] = drakloak; areas[3] = 2; exts[3] = 201;
        defs[30] = basic_psychic; areas[30] = 8; parents[30] = 0;
        defs[31] = basic_psychic; areas[31] = 8; parents[31] = 1;
        areas[54..60].fill(6);
        // Seat 1: active=60 (Dreepy), prizes=114..120
        defs[60] = dreepy; areas[60] = 4;
        areas[114..120].fill(6);

        let snap = PrizelineLiveMainSnapshotC {
            turn: 3,
            first_player: 0,
            n_cards: 120,
            seed: 42,
            card_def_ptr: defs.as_ptr(),
            card_ext_ptr: exts.as_ptr(),
            owner_ptr: owners.as_ptr(),
            area_ptr: areas.as_ptr(),
            parent_slot_ptr: parents.as_ptr(),
            damage_ptr: zeros.as_ptr(),
            appear_flag_ptr: zeros.as_ptr(),
            ability_used_ptr: zeros.as_ptr(),
            ..Default::default()
        };
        let hist = PrizelineLiveMainHistoryC::default();

        // Validation: invalid flag value, nonzero reserved, inactive-seat lock all reject (-1).
        let mut node = -1i64;
        let bad_val = PrizelineLiveMainEffectsC { item_lock: [2, 0], ..Default::default() };
        assert_eq!(prizeline_search_begin_live_main_with_effects(search, 0, &snap, &hist, 0, &bad_val, &mut node), -1);
        let bad_pad = PrizelineLiveMainEffectsC { _reserved: [0, 1, 0, 0], ..Default::default() };
        assert_eq!(prizeline_search_begin_live_main_with_effects(search, 0, &snap, &hist, 0, &bad_pad, &mut node), -1);
        let bad_seat = PrizelineLiveMainEffectsC { item_lock: [0, 1], ..Default::default() };
        assert_eq!(prizeline_search_begin_live_main_with_effects(search, 0, &snap, &hist, 0, &bad_seat, &mut node), -1);
        let bad_ret_seat = PrizelineLiveMainEffectsC { cant_retreat_active: [0, 1], ..Default::default() };
        assert_eq!(prizeline_search_begin_live_main_with_effects(search, 0, &snap, &hist, 0, &bad_ret_seat, &mut node), -1);

        let legal_of = |nd: i64| -> Vec<PrizelineLegalActionC> {
            let mut opts = [PrizelineLegalActionC::default(); 64];
            let mut n = 0u32;
            assert_eq!(prizeline_search_get_legal_actions(search, nd, opts.as_mut_ptr(), 64, &mut n), 0);
            opts[..n as usize].to_vec()
        };
        let has_play_item = |opts: &[PrizelineLegalActionC]| opts.iter().any(|o| o.f4_type == 7 && o.index == 0);
        let has_retreat = |opts: &[PrizelineLegalActionC]| opts.iter().any(|o| o.f4_type == 12);

        // Baseline (no effects): both Switch (Item) and Retreat are legal.
        let none_eff = PrizelineLiveMainEffectsC::default();
        assert_eq!(prizeline_search_begin_live_main_with_effects(search, 0, &snap, &hist, 0, &none_eff, &mut node), 0);
        let base_opts = legal_of(node);
        assert!(has_play_item(&base_opts), "baseline should allow Switch Item");
        assert!(has_retreat(&base_opts), "baseline should allow Retreat");

        // ItemLock only: Switch blocked, Retreat still legal.
        let item_eff = PrizelineLiveMainEffectsC { item_lock: [1, 0], ..Default::default() };
        assert_eq!(prizeline_search_begin_live_main_with_effects(search, 0, &snap, &hist, 0, &item_eff, &mut node), 0);
        let item_opts = legal_of(node);
        assert!(!has_play_item(&item_opts), "ItemLock should block Switch");
        assert!(has_retreat(&item_opts), "ItemLock must not block Retreat");

        // CantRetreat only: Retreat blocked, Switch still legal; multi-world parity across ctx 0 and ctx 1.
        let ret_eff = PrizelineLiveMainEffectsC { cant_retreat_active: [1, 0], ..Default::default() };
        let (mut n0, mut n1) = (-1i64, -1i64);
        assert_eq!(prizeline_search_begin_live_main_with_effects(search, 0, &snap, &hist, 0, &ret_eff, &mut n0), 0);
        assert_eq!(prizeline_search_begin_live_main_with_effects(search, 1, &snap, &hist, 0, &ret_eff, &mut n1), 0);
        let ret_opts0 = legal_of(n0);
        let ret_opts1 = legal_of(n1);
        assert_eq!(ret_opts0.len(), ret_opts1.len());
        assert!(!has_retreat(&ret_opts0), "CantRetreat should block Retreat");
        assert!(has_play_item(&ret_opts0), "CantRetreat must not block Switch");

        // Mixed ItemLock + CantRetreat: both blocked; verify native expiry & evolution clearing on core state.
        let both_eff = PrizelineLiveMainEffectsC { item_lock: [1, 0], cant_retreat_active: [1, 0], ..Default::default() };
        let mut n_both = -1i64;
        assert_eq!(prizeline_search_begin_live_main_with_effects(search, 2, &snap, &hist, 0, &both_eff, &mut n_both), 0);
        let both_opts = legal_of(n_both);
        assert!(!has_play_item(&both_opts));
        assert!(!has_retreat(&both_opts));

        // Verify effects on node_state: expiry_turn == 4 (turn+1) and CantRetreat bound to active slot 0.
        SEARCH.with(search, |s| {
            let st = s.env.node_state(n_both)?;
            let effs = st.active_effects_view();
            assert_eq!(effs.len(), 2);
            assert!(effs.iter().any(|e| e.kind == prizeline_core::EffectKind::ItemLock && e.subject_slot.is_none() && e.expiry_turn == 4));
            assert!(effs.iter().any(|e| e.kind == prizeline_core::EffectKind::CantRetreat && e.subject_slot == Some(0) && e.expiry_turn == 4));
            Ok(())
        }).unwrap();

        let step_once = |parent: i64, col: i32, nonce: u64| -> i64 {
            let mut child_buf = buffers(1, [64, 96, 128, 256, 128, 128]);
            let mut meta = PrizelineOutMeta::default();
            let view = wire(&mut child_buf, &mut meta);
            let mut rec = PrizelineSearchRecord::default();
            assert_eq!(
                prizeline_search_step_many(search, &parent, &col, &0u8, &nonce, 1, &mut rec, &view),
                0
            );
            rec.child_id
        };

        // Evolving the locked active Dreepy into Drakloak clears CantRetreat via incarnation bump!
        let mut n_evo = -1i64;
        assert_eq!(prizeline_search_begin_live_main_with_effects(search, 3, &snap, &hist, 0, &ret_eff, &mut n_evo), 0);
        let evo_opts = legal_of(n_evo);
        let evo_col = evo_opts.iter().position(|o| o.f4_type == 9 && o.in_play_area == 4).expect("evolve active legal") as i32;
        let child_evo = step_once(n_evo, evo_col, 1);
        assert!(has_retreat(&legal_of(child_evo)), "evolving locked active must clear CantRetreat");

        // Switching via Switch moves the locked Dreepy to bench (bumping/clearing incarnation) and brings up fresh bench Dreepy!
        let mut n_sw = -1i64;
        assert_eq!(prizeline_search_begin_live_main_with_effects(search, 4, &snap, &hist, 0, &ret_eff, &mut n_sw), 0);
        let sw_opts = legal_of(n_sw);
        let sw_col = sw_opts.iter().position(|o| o.f4_type == 7 && o.index == 0).expect("Switch legal") as i32;
        let sw_prompt = step_once(n_sw, sw_col, 2);
        let child_sw = step_once(sw_prompt, 0, 20);
        assert!(has_retreat(&legal_of(child_sw)), "switching out locked active must allow new active to retreat");

        // Ending turn 3 -> opponent ends turn 4 -> on turn 5 (own next turn), both ItemLock & CantRetreat have expired!
        let mut n_exp = -1i64;
        assert_eq!(prizeline_search_begin_live_main_with_effects(search, 5, &snap, &hist, 0, &both_eff, &mut n_exp), 0);
        let end_t3_col = legal_of(n_exp).iter().position(|o| o.f4_type == 14).expect("EndTurn legal on T3") as i32;
        let opp_t4 = step_once(n_exp, end_t3_col, 3);
        let end_t4_col = legal_of(opp_t4).iter().position(|o| o.f4_type == 14).expect("EndTurn legal on T4") as i32;
        let own_t5 = step_once(opp_t4, end_t4_col, 4);
        let t5_opts = legal_of(own_t5);
        assert!(has_retreat(&t5_opts), "CantRetreat must expire on next own turn");
        // Switch may have shifted hand index after draw; check any PlayTrainer (f4_type == 7) is legal again.
        assert!(t5_opts.iter().any(|o| o.f4_type == 7), "ItemLock must expire on next own turn");

        assert_eq!(prizeline_search_destroy(search), 0);
        assert_eq!(prizeline_registry_destroy(reg), 0);
    }
}
