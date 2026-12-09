//! Targeted observation bindings on settled synthetic worlds: effective HP and
//! wildcard energy in F2, stadium-ability / selected-host / yes-no F4 rows,
//! engine-sourced remaining damage counters, and F1a/F1b count accounting.

mod common;

use common::{Game, card};
use prizeline_core::{
    AbilityDef, Action, AttackEffect, CardDef, CardDefId, CardFilter, CompiledProgram, Condition,
    Element, Instr, MAX_BOARD_SLOTS, MAX_CARDS, MatchSpec, MatchState, PassiveEffect, Phase,
    PickDest, PickZone, ProgramId, PromptKind, RelSeat, Seat, SettledBoardSlot,
    SettledMainSnapshot, SimpleEffect, StepOutcome, TriggerDef, TriggerKind,
};
use prizeline_env::fixtures::{
    FX_BASIC_DRAWER, FX_BASIC_FIRE, FX_BASIC_WATER, FX_FIRE_ENERGY, FX_ITEM_COIN_DISCARD,
    FX_STADIUM_WARD, FX_TOOL_LIGHTEN, FX_WATER_ENERGY, deck_fire, deck_water, match_decks,
    synthetic_card_pool, synthetic_vocab,
};
use prizeline_env::schema::{ArrayId, Family};
use prizeline_env::{
    ActionAdapter, AdapterState, CardPool, Cells, EncodedObs, LiveMaskConfig, MaskKey, ObsMode,
    ObsPacker, SchemaDescriptor, SemanticField as S, VocabRemap,
};

type Ref = (CardDefId, i32);

/// One settled board slot: `(slot, root, energies, tools, damage)`.
type Slot = (usize, CardDefId, Vec<CardDefId>, Vec<CardDefId>, u16);

struct Layout {
    slots: Vec<Slot>,
    stadium: Option<(CardDefId, Seat)>,
    hand0: Vec<CardDefId>,
}

/// Settled turn-3 world (P0 to act). Unused cards fill 6 prizes, a 6-card P1
/// hand, and the decks.
fn world(pool: &CardPool, layout: &Layout) -> (MatchSpec, MatchState, [i32; MAX_CARDS]) {
    let (d0, d1) = (deck_fire(), deck_water());
    let spec = pool.match_spec(&match_decks(&d0, &d1)).expect("spec");
    let mut rest = [d0, d1];
    let mut take = |seat: usize, def: CardDefId| -> Ref {
        let i = rest[seat]
            .iter()
            .position(|&d| d == def.0)
            .expect("card available");
        rest[seat].remove(i);
        card(def)
    };
    type HeldSlot = (usize, Ref, Vec<Ref>, Vec<Ref>, u16);
    let mut held: Vec<HeldSlot> = Vec::new();
    for (slot, root, energy, tools, dmg) in &layout.slots {
        let seat = usize::from(*slot >= 9);
        let r = take(seat, *root);
        let e = energy.iter().map(|&d| take(seat, d)).collect();
        let t = tools.iter().map(|&d| take(seat, d)).collect();
        held.push((*slot, r, e, t, *dmg));
    }
    let stadium = layout.stadium.map(|(d, s)| {
        let r = take(s as usize, d);
        (r.0, r.1, s)
    });
    let hand0: Vec<Ref> = layout.hand0.iter().map(|&d| take(0, d)).collect();
    let refs = |v: &[u16]| v.iter().map(|&d| card(CardDefId(d))).collect::<Vec<Ref>>();
    let (r0, r1) = (refs(&rest[0]), refs(&rest[1]));
    let (hand1, r1) = r1.split_at(6);
    let (prize0, deck0) = r0.split_at(6);
    let (prize1, deck1) = r1.split_at(6);
    let mut slots = [SettledBoardSlot::default(); MAX_BOARD_SLOTS];
    for (slot, r, e, t, dmg) in &held {
        slots[*slot] = SettledBoardSlot {
            root: Some(*r),
            attached_energy: e,
            attached_tools: t,
            damage: *dmg,
            turn_entered: 1,
            ..SettledBoardSlot::default()
        };
    }
    let snap = SettledMainSnapshot {
        run_seed: 9,
        episode_id: 0,
        turn: 3,
        first_seat: Seat::P0,
        active_seat: Seat::P0,
        flags: [0, 0],
        bench_limit: [5, 5],
        ability_group_used: [0, 0],
        effects: &[],
        stadium,
        stadium_partner: None,
        second_attack_only: false,
        board_slots: &slots,
        hand: [&hand0, hand1],
        discard: [&[], &[]],
        lost: [&[], &[]],
        deck: [deck0, deck1],
        prizes: [prize0, prize1],
    };
    let (st, ext) = MatchState::from_settled_main_snapshot(&spec, &snap).expect("settled");
    (spec, st, ext)
}

fn packer(pool: &CardPool, mode: ObsMode) -> ObsPacker {
    // Metadata from the (possibly mutated) pool, ids from the synthetic vocabulary.
    let mut vocab = VocabRemap::identity(&pool.card_defs);
    vocab.card_def_to_ext = synthetic_vocab().card_def_to_ext;
    ObsPacker::new(
        SchemaDescriptor::reference_v4(),
        vocab,
        pool.card_defs.len(),
        mode,
        ActionAdapter::NativeDirect,
    )
    .expect("packer")
}

fn encode(p: &ObsPacker, spec: &MatchSpec, st: &MatchState, ext: &[i32; MAX_CARDS]) -> EncodedObs {
    let viewer = st.chooser();
    let key = MaskKey {
        seed: 1,
        seat: viewer as u32,
        dec_idx: 2,
    };
    p.encode_as(st, spec, ext, viewer, AdapterState::Idle, key, 2)
        .0
}

fn at(o: &EncodedObs, arr: ArrayId, w: usize, row: usize, col: usize) -> f64 {
    match &o.cells[arr as usize] {
        Cells::Int(c) => f64::from(c[row * w + col]),
        Cells::Float(c) => f64::from(c[row * w + col]),
    }
}

fn cell(p: &ObsPacker, o: &EncodedObs, f: S, row: usize) -> f64 {
    let (arr, col) = p.field(f).expect("mapped");
    at(o, arr, p.widths()[arr as usize] as usize, row, col)
}

/// Validity bit of an F5 field (reference valid arrays mirror their value array).
fn valid(p: &ObsPacker, o: &EncodedObs, f: S, row: usize) -> f64 {
    let (arr, col) = p.field(f).expect("mapped");
    let varr = prizeline_env::schema::valid_array_of(arr).expect("valid companion");
    at(o, varr, p.widths()[varr as usize] as usize, row, col)
}

/// Absolute token offset of a family (`[F5, F2, F1a, F1b, F4]` order).
fn offset(o: &EncodedObs, fam: Family) -> usize {
    let order = SchemaDescriptor::reference_v4().token_family_order;
    order
        .iter()
        .take_while(|&&f| f != fam)
        .map(|&f| o.counts[f as usize] as usize)
        .sum()
}

fn settle(spec: &MatchSpec, st: &mut MatchState, mut out: StepOutcome) -> StepOutcome {
    while let StepOutcome::Chance { .. } = out {
        out = st.sample_chance(spec).expect("chance").1;
    }
    out
}

#[test]
fn f2_reports_effective_hp_and_counts_wildcard_energy() {
    let mut pool = synthetic_card_pool();
    pool.card_defs[FX_TOOL_LIGHTEN.0 as usize].passive = PassiveEffect::MaxHpBonus { amount: 30 };
    pool.card_defs[FX_WATER_ENERGY.0 as usize].energy_provision =
        prizeline_core::spec::EnergyProvision::AnyElement(1);
    let hp = pool.card_defs[FX_BASIC_FIRE.0 as usize].hp;
    let layout = Layout {
        slots: vec![
            (
                0,
                FX_BASIC_FIRE,
                vec![FX_FIRE_ENERGY, FX_WATER_ENERGY],
                vec![FX_TOOL_LIGHTEN],
                20,
            ),
            (9, FX_BASIC_WATER, vec![], vec![], 0),
        ],
        stadium: None,
        hand0: vec![],
    };
    let (spec, st, ext) = world(&pool, &layout);
    let p = packer(&pool, ObsMode::NativePlayerView);
    let o = encode(&p, &spec, &st, &ext);
    assert_eq!(
        cell(&p, &o, S::F2MaxHp, 0),
        f64::from(hp + 30),
        "effective max HP"
    );
    assert_eq!(
        cell(&p, &o, S::F2Hp, 0),
        f64::from(hp + 30 - 20),
        "remaining HP"
    );
    assert_eq!(
        cell(&p, &o, S::F2EnergyTotal, 0),
        2.0,
        "fire unit + wildcard unit"
    );
    // Per-element energy provision bits on the attached energy rows.
    let water_bits: f64 = prizeline_env::schema::ENERGY_PROVIDES_FIELDS
        .iter()
        .map(|&f| {
            (0..o.counts[Family::F1b as usize] as usize)
                .filter(|&r| cell(&p, &o, S::F1bCardId, r) == f64::from(card(FX_WATER_ENERGY).1))
                .map(|r| cell(&p, &o, f, r))
                .sum::<f64>()
        })
        .sum();
    assert_eq!(
        water_bits, 10.0,
        "any-element energy sets every element bit"
    );
}

#[test]
fn f4_stadium_ability_binds_to_the_stadium_row() {
    let mut pool = synthetic_card_pool();
    pool.card_defs[FX_STADIUM_WARD.0 as usize].stadium_ability = Some(AbilityDef {
        named_group_bit: None,
        unlimited_per_turn: false,
        requires_opp_ko_last_turn: false,
        is_self_ko: false,
        effect: SimpleEffect::Draw { count: 1 },
        program: None,
    });
    let layout = Layout {
        slots: vec![
            (0, FX_BASIC_FIRE, vec![], vec![], 0),
            (9, FX_BASIC_WATER, vec![], vec![], 0),
        ],
        stadium: Some((FX_STADIUM_WARD, Seat::P0)),
        hand0: vec![],
    };
    let (spec, st, ext) = world(&pool, &layout);
    assert!(
        st.legal_actions(&spec)
            .contains(&Action::USE_STADIUM_ABILITY)
    );
    let p = packer(&pool, ObsMode::NativePlayerView);
    let o = encode(&p, &spec, &st, &ext);
    let d = SchemaDescriptor::reference_v4();
    let n4 = o.counts[Family::F4 as usize] as usize;
    let rows: Vec<usize> = (0..n4)
        .filter(|&r| cell(&p, &o, S::F4Type, r) == f64::from(d.f4_types.ability))
        .collect();
    assert_eq!(rows.len(), 1, "one stadium ability option");
    let r = rows[0];
    assert_eq!(cell(&p, &o, S::F4Area, r), f64::from(d.area_codes.stadium));
    let src = cell(&p, &o, S::F4SrcRow, r) as usize;
    let f1b = src - offset(&o, Family::F1b);
    assert_eq!(
        cell(&p, &o, S::F1bZone, f1b),
        f64::from(d.zone_codes.stadium)
    );
    assert_eq!(
        cell(&p, &o, S::F1bCardId, f1b),
        f64::from(card(FX_STADIUM_WARD).1)
    );
}

#[test]
fn f4_opponent_energy_choice_binds_to_the_selected_host() {
    let pool = synthetic_card_pool();
    let two = || vec![FX_FIRE_ENERGY, FX_WATER_ENERGY];
    let layout = Layout {
        slots: vec![
            (0, FX_BASIC_FIRE, vec![], vec![], 0),
            (9, FX_BASIC_WATER, two(), vec![], 0),
            (10, FX_BASIC_FIRE, two(), vec![], 0),
        ],
        stadium: None,
        hand0: vec![FX_ITEM_COIN_DISCARD],
    };
    let (spec, root, ext) = world(&pool, &layout);
    let host = 10u8;
    let mut found = None;
    for nonce in 0..32u64 {
        let mut st = root.snapshot();
        let out = st
            .apply_action(
                &spec,
                Action::PlayTrainer {
                    def_id: FX_ITEM_COIN_DISCARD,
                },
            )
            .unwrap();
        assert!(matches!(out, StepOutcome::Chance { .. }));
        st.sample_chance_with_nonce(&spec, nonce).unwrap();
        if st.prompt_kind() == PromptKind::ChooseOpponentEnergyDiscard {
            st.apply_action(&spec, Action::ChooseSlot { slot: host })
                .unwrap();
            found = Some(st);
            break;
        }
    }
    let st = found.expect("heads within 32 nonces");
    assert_eq!(st.prompt_kind(), PromptKind::ChooseOpponentEnergyCard);
    assert_eq!(st.prompt_selected_host_slot(&spec), Some(host));
    let p = packer(&pool, ObsMode::NativePlayerView);
    let o = encode(&p, &spec, &st, &ext);
    let d = SchemaDescriptor::reference_v4();
    // F2 rows: P0 active, then P1 active (slot 9), then P1 bench (slot 10).
    let host_row = (offset(&o, Family::F2) + 2) as f64;
    let n4 = o.counts[Family::F4 as usize] as usize;
    let mut bound = 0;
    for r in 0..n4 {
        if cell(&p, &o, S::F4Type, r) != f64::from(d.f4_types.energy_card) {
            continue;
        }
        let f1b = cell(&p, &o, S::F4SrcRow, r) as usize - offset(&o, Family::F1b);
        assert_eq!(
            cell(&p, &o, S::F1bParentRow, f1b),
            host_row,
            "bound to another body"
        );
        bound += 1;
    }
    assert_eq!(
        bound, 2,
        "fire and water options both bound to the selected host"
    );
}

#[test]
fn host_energy_payments_bind_the_actual_attachment_and_track_remaining_units() {
    for moving in [false, true] {
        let mut pool = synthetic_card_pool();
        let payment = if moving {
            Instr::MoveHostEnergyUnitsToChosenBench { units: 2 }
        } else {
            Instr::DiscardHostEnergyByUnits { min_units: 2, element: None, to_deck: false }
        };
        let pid = ProgramId(pool.programs.len() as u16);
        pool.programs.push(CompiledProgram::from_instrs(vec![], vec![payment, Instr::Halt]));
        pool.card_defs[FX_BASIC_DRAWER.0 as usize].ability = Some(AbilityDef {
            program: Some(pid),
            ..AbilityDef::new(SimpleEffect::Draw { count: 1 })
        });
        let layout = Layout {
            slots: vec![
                (0, FX_BASIC_FIRE, vec![FX_FIRE_ENERGY], vec![], 0),
                (1, FX_BASIC_DRAWER, vec![FX_FIRE_ENERGY, FX_FIRE_ENERGY], vec![], 0),
                (2, FX_BASIC_WATER, vec![FX_FIRE_ENERGY], vec![], 0),
                (9, FX_BASIC_WATER, vec![], vec![], 0),
            ],
            stadium: None,
            hand0: vec![FX_FIRE_ENERGY],
        };
        let (spec, mut state, ext) = world(&pool, &layout);
        state.apply_action(&spec, Action::UseAbility { slot: 1 }).unwrap();
        if moving {
            state.apply_action(&spec, Action::ChooseSlot { slot: 2 }).unwrap();
        }
        let p = packer(&pool, ObsMode::NativePlayerView);
        for units in [2, 1] {
            let obs = encode(&p, &spec, &state, &ext);
            let bodies = offset(&obs, Family::F2);
            assert_eq!(obs.counts[Family::F4 as usize], 1);
            let src = cell(&p, &obs, S::F4SrcRow, 0) as usize - offset(&obs, Family::F1b);
            assert_eq!(cell(&p, &obs, S::F1bParentRow, src), (bodies + 1) as f64);
            let dst = if moving { (bodies + 2) as f64 } else { -1.0 };
            assert_eq!(cell(&p, &obs, S::F4TgtRow, 0), dst);
            assert_eq!(cell(&p, &obs, S::PromptSrcSlot, 8), (bodies + 1) as f64);
            assert_eq!(valid(&p, &obs, S::PromptDstSlot, 8), f64::from(moving));
            assert_eq!(cell(&p, &obs, S::PromptRemainingEnergyUnits, 8), f64::from(units));
            assert_eq!(valid(&p, &obs, S::PromptRemainingEnergyUnits, 8), 1.0);
            assert_eq!(cell(&p, &obs, S::PromptRemainingEnergyCards, 8), f64::from(units));
            state.apply_action(&spec, Action::ChooseCardDef { def_id: FX_FIRE_ENERGY }).unwrap();
        }
        assert_eq!(state.prompt_remaining_energy_units(&spec), None);
    }
}

#[test]
fn f4_confirm_trigger_uses_yes_no_types_and_reports_effect_source() {
    let mut pool = synthetic_card_pool();
    pool.programs.push(CompiledProgram::from_instrs(
        vec![Condition::DeckNonEmpty(RelSeat::Actor)],
        vec![
            Instr::Draw {
                seat: RelSeat::Actor,
                count: 1,
            },
            Instr::Halt,
        ],
    ));
    pool.card_defs[FX_BASIC_DRAWER.0 as usize].trigger = Some(TriggerDef {
        kind: TriggerKind::OnBenchFromHand,
        optional: true,
        named_group_bit: None,
        program: ProgramId(0),
    });
    let layout = Layout {
        slots: vec![
            (0, FX_BASIC_FIRE, vec![], vec![], 0),
            (9, FX_BASIC_WATER, vec![], vec![], 0),
        ],
        stadium: None,
        hand0: vec![FX_BASIC_DRAWER],
    };
    let (spec, mut st, ext) = world(&pool, &layout);
    let out = st
        .apply_action(
            &spec,
            Action::PlayBasicToBench {
                def_id: FX_BASIC_DRAWER,
            },
        )
        .unwrap();
    settle(&spec, &mut st, out);
    assert_eq!(st.prompt_kind(), PromptKind::VmConfirmTrigger);
    let d = SchemaDescriptor::reference_v4();
    let p = packer(&pool, ObsMode::NativePlayerView);
    let o = encode(&p, &spec, &st, &ext);
    let n4 = o.counts[Family::F4 as usize] as usize;
    let types: Vec<i32> = (0..n4).map(|r| cell(&p, &o, S::F4Type, r) as i32).collect();
    assert!(
        types.contains(&d.f4_types.yes) && types.contains(&d.f4_types.no),
        "{types:?}"
    );
    assert!(!types.contains(&d.f4_types.number), "{types:?}");
    let sel = 3; // SELECTION token row
    assert_eq!(
        cell(&p, &o, S::SelectEffectExtId, sel),
        f64::from(card(FX_BASIC_DRAWER).1)
    );
    assert_eq!(valid(&p, &o, S::SelectEffectExtId, sel), 1.0);
    // VmConfirmTrigger is a yes/no text prompt (`select_type = 9`): native keeps
    // `SelectEffectExtId` + `SelectContext` and leaves `SelectContextCard` unset.
    assert_eq!(cell(&p, &o, S::SelectType, sel), 9.0);
    assert_eq!(cell(&p, &o, S::SelectContextCard, sel), 0.0);
    assert_eq!(valid(&p, &o, S::SelectContextCard, sel), 0.0);
    assert_eq!(valid(&p, &o, S::SelectContext, sel), 1.0);
    // Under ServedLiveMasked, `text_context_masks` either keeps the (card, effect)
    // pair and hides context (`draw0 < p0`), or drops (card, effect) and keeps context.
    let pair_cfg = LiveMaskConfig {
        text_context_masks: [(1, 1), (1, 1), (0, 1)],
        ..LiveMaskConfig::default()
    };
    let p = packer(&pool, ObsMode::ServedLiveMasked(pair_cfg));
    let o = encode(&p, &spec, &st, &ext);
    for field in [S::SelectContextCard, S::SelectEffectExtId] {
        assert_eq!(cell(&p, &o, field, sel), f64::from(card(FX_BASIC_DRAWER).1), "{field:?}");
        assert_eq!(valid(&p, &o, field, sel), 1.0, "{field:?}");
    }
    assert_eq!(cell(&p, &o, S::SelectContext, sel), 0.0);
    assert_eq!(valid(&p, &o, S::SelectContext, sel), 0.0);
    let ctx_cfg = LiveMaskConfig {
        text_context_masks: [(0, 1), (1, 1), (0, 1)],
        ..LiveMaskConfig::default()
    };
    let p = packer(&pool, ObsMode::ServedLiveMasked(ctx_cfg));
    let o = encode(&p, &spec, &st, &ext);
    for field in [S::SelectContextCard, S::SelectEffectExtId] {
        assert_eq!(cell(&p, &o, field, sel), 0.0, "{field:?}");
        assert_eq!(valid(&p, &o, field, sel), 0.0, "{field:?}");
    }
    assert_eq!(valid(&p, &o, S::SelectContext, sel), 1.0);
}

#[test]
fn remaining_damage_counters_come_from_engine_prompt_state() {
    let mut pool = synthetic_card_pool();
    pool.card_defs[FX_BASIC_FIRE.0 as usize].attacks[1] = Some(prizeline_core::AttackDef {
        usable_turn_one_going_first: false,
        cost: prizeline_core::EnergyCost::colorless(0),
        base_damage: 0,
        effect: AttackEffect::DistributeBenchCounters { counters: 3 },
        program: None,
    });
    let layout = Layout {
        slots: vec![
            (0, FX_BASIC_FIRE, vec![FX_FIRE_ENERGY], vec![], 0),
            (9, FX_BASIC_WATER, vec![], vec![], 0),
            (10, FX_BASIC_FIRE, vec![], vec![], 0),
        ],
        stadium: None,
        hand0: vec![],
    };
    let (spec, mut st, ext) = world(&pool, &layout);
    let out = st
        .apply_action(&spec, Action::Attack { attack_idx: 1 })
        .unwrap();
    settle(&spec, &mut st, out);
    assert_eq!(st.prompt_kind(), PromptKind::ChooseBenchCounterTarget);
    assert_eq!(st.prompt_remaining_damage_counters(&spec), Some(3));
    let sel = 3;
    for mode in [
        ObsMode::NativePlayerView,
        ObsMode::ServedLiveMasked(LiveMaskConfig::default()),
    ] {
        let p = packer(&pool, mode);
        let o = encode(&p, &spec, &st, &ext);
        assert_eq!(cell(&p, &o, S::RemainDamageCounter, sel), 3.0, "{mode:?}");
        assert_eq!(valid(&p, &o, S::RemainDamageCounter, sel), 1.0, "{mode:?}");
    }
    // Outside an allocation prompt the field is absent (zero, invalid).
    let (spec, root, ext) = world(&pool, &layout);
    let p = packer(&pool, ObsMode::NativePlayerView);
    let o = encode(&p, &spec, &root, &ext);
    assert_eq!(root.phase(), Phase::Main);
    assert_eq!(valid(&p, &o, S::RemainDamageCounter, sel), 0.0);
}

/// Self-play property: anonymous F1a counts never double-count cards emitted as
/// F1b rows, and LOOKING rows carry the searched deck's owner.
#[test]
fn f1a_counts_exclude_emitted_cards_and_looking_rows_carry_owner() {
    let pool = synthetic_card_pool();
    let d = SchemaDescriptor::reference_v4();
    let mut revealed_hand_seen = 0usize;
    let mut known_top_seen = 0usize;
    for mode in [
        ObsMode::NativePlayerView,
        ObsMode::ServedLiveMasked(LiveMaskConfig::default()),
    ] {
        let p = packer(&pool, mode);
        for g in 0..10u64 {
            let mut game = Game::new(0xF1A + g);
            let mut steps = 0;
            while game.running() && steps < 300 {
                steps += 1;
                let viewer = game.st.chooser();
                let vis = game.st.visible_card_refs(&game.spec, viewer, &game.ext);
                let o = encode(&p, &game.spec, &game.st, &game.ext);
                // Anonymous count of a hidden bucket. The served mask drops empty
                // buckets, so rows are found by zone and owner, never by position.
                let n1a = o.counts[Family::F1a as usize] as usize;
                let named = |r: usize| cell(&p, &o, S::F1aCardId, r) != 0.0;
                let bucket = |zone: i32, owner: f64| {
                    let rows: Vec<usize> = (0..n1a)
                        .filter(|&r| {
                            !named(r)
                                && cell(&p, &o, S::F1aZone, r) == f64::from(zone)
                                && cell(&p, &o, S::F1aOwner, r) == owner
                        })
                        .collect();
                    assert!(rows.len() <= 1, "one row per hidden bucket");
                    rows.first().map_or(0, |&r| cell(&p, &o, S::F1aMultiplicity, r) as usize)
                };
                if matches!(mode, ObsMode::ServedLiveMasked(_)) {
                    for r in 0..n1a {
                        assert!(cell(&p, &o, S::F1aMultiplicity, r) > 0.0, "empty bucket emitted");
                    }
                }
                // Known deck tops follow the buckets as named deck rows, top first.
                let known: Vec<(f64, f64)> = [(&vis.own_deck_known_top, 0.0), (&vis.opp_deck_known_top, 1.0)]
                    .into_iter()
                    .flat_map(|(top, owner)| top.iter().map(move |r| (f64::from(r.ext_id), owner)))
                    .collect();
                let named_rows: Vec<usize> = (0..n1a).filter(|&r| named(r)).collect();
                assert_eq!(
                    named_rows.iter().map(|&r| (cell(&p, &o, S::F1aCardId, r), cell(&p, &o, S::F1aOwner, r))).collect::<Vec<_>>(),
                    known
                );
                for &r in &named_rows {
                    assert_eq!(cell(&p, &o, S::F1aZone, r), f64::from(d.zone_codes.deck));
                }
                if matches!(mode, ObsMode::NativePlayerView) {
                    assert_eq!(n1a, 5 + known.len(), "native keeps all five buckets plus known tops");
                    let positions: Vec<f64> = named_rows.iter().map(|&r| cell(&p, &o, S::F1aDeckPosition, r)).collect();
                    let expect: Vec<f64> = [vis.own_deck_known_top.len(), vis.opp_deck_known_top.len()]
                        .into_iter()
                        .flat_map(|n| (1..=n).map(|i| i as f64))
                        .collect();
                    assert_eq!(positions, expect, "known deck positions, top first");
                    known_top_seen += usize::from(!known.is_empty());
                }
                let anon = bucket(d.zone_codes.hand, 1.0);
                let n1b = o.counts[Family::F1b as usize] as usize;
                let opp_hand_rows = (0..n1b)
                    .filter(|&r| {
                        cell(&p, &o, S::F1bZone, r) == f64::from(d.zone_codes.hand)
                            && cell(&p, &o, S::F1bOwner, r) == 1.0
                    })
                    .count();
                assert_eq!(
                    anon + opp_hand_rows,
                    vis.opp_hand_len as usize,
                    "opp hand double-counted"
                );
                revealed_hand_seen += usize::from(!vis.opp_revealed_hand.is_empty());
                let want_owner = vis
                    .revealed_deck_owner
                    .map_or(0.0, |s| f64::from(u8::from(s != viewer)));
                for r in 0..n1b {
                    if cell(&p, &o, S::F1bZone, r) == f64::from(d.zone_codes.looking) {
                        assert_eq!(cell(&p, &o, S::F1bOwner, r), want_owner);
                    }
                }
                // Deck counts are the same in both modes, own deck searches included;
                // named known tops are excluded from the anonymous count.
                assert_eq!(
                    bucket(d.zone_codes.deck, 0.0) + vis.own_deck_known_top.len(),
                    vis.own_deck_len as usize
                );
                assert_eq!(
                    bucket(d.zone_codes.deck, 1.0) + vis.opp_deck_known_top.len(),
                    vis.opp_deck_len as usize
                );
                game.random_step();
            }
        }
    }
    assert!(
        revealed_hand_seen > 0,
        "no publicly revealed opponent hand card exercised"
    );
    assert!(known_top_seen > 0, "no known top-of-deck card exercised");
}

#[test]
fn final_r6_env_obs_distinguishes_pending_ordered_top_picks_in_both_modes() {
    let mut pool = synthetic_card_pool();
    let prog_id = ProgramId(pool.programs.len() as u16);
    pool.programs.push(CompiledProgram::from_instrs(
        vec![Condition::DeckNonEmpty(RelSeat::Actor)],
        vec![
            Instr::PickFromZone {
                zone_owner: RelSeat::Actor,
                src: PickZone::Deck,
                filter: CardFilter::Any,
                min: 0,
                max: 3,
                distinct_elements: false,
                dest: PickDest::ActorTopDeckOrdered,
                reveal_public: false,
            },
            Instr::Halt,
        ],
    ));
    pool.card_defs[FX_ITEM_COIN_DISCARD.0 as usize].trainer_effect = None;
    pool.card_defs[FX_ITEM_COIN_DISCARD.0 as usize].trainer_program = Some(prog_id);

    let layout = Layout {
        slots: vec![
            (0, FX_BASIC_FIRE, vec![], vec![], 0),
            (9, FX_BASIC_WATER, vec![], vec![], 0),
        ],
        stadium: None,
        hand0: vec![FX_ITEM_COIN_DISCARD],
    };
    let (spec, base_st, ext) = world(&pool, &layout);

    let mut opened = base_st.snapshot();
    let out = opened
        .apply_action(&spec, Action::PlayTrainer { def_id: FX_ITEM_COIN_DISCARD })
        .unwrap();
    settle(&spec, &mut opened, out);
    let avail: Vec<CardDefId> = opened
        .legal_actions(&spec)
        .as_slice()
        .iter()
        .filter_map(|a| match *a {
            Action::ChooseCardDef { def_id } => Some(def_id),
            _ => None,
        })
        .collect();
    assert!(avail.len() >= 2, "need at least two distinct card defs in deck");
    let (da, db) = (avail[0], avail[1]);

    let run = |picks: [CardDefId; 2]| {
        let mut st = opened.snapshot();
        for d in picks {
            let out = st
                .apply_action(&spec, Action::ChooseCardDef { def_id: d })
                .unwrap();
            settle(&spec, &mut st, out);
        }
        assert_eq!(st.phase(), Phase::AwaitPrompt);
        st
    };

    let st_ab = run([da, db]);
    let st_ba = run([db, da]);
    for mode in [
        ObsMode::NativePlayerView,
        ObsMode::ServedLiveMasked(LiveMaskConfig::default()),
    ] {
        let p = packer(&pool, mode);
        let oa = encode(&p, &spec, &st_ab, &ext);
        let ob = encode(&p, &spec, &st_ba, &ext);
        let ids = |o: &EncodedObs| -> Vec<f64> {
            let n = o.counts[Family::F1a as usize] as usize;
            (0..n).map(|r| cell(&p, o, S::F1aCardId, r)).collect()
        };
        assert_ne!(
            ids(&oa),
            ids(&ob),
            "actor F1a card order must distinguish [A, B] vs [B, A] in {mode:?}"
        );
    }
}

#[test]
fn guess_rows_include_intentional_miss_and_only_announce_species() {
    let mut pool = synthetic_card_pool();
    for def in &mut pool.card_defs {
        if def.supertype == prizeline_core::Supertype::Creature {
            def.hp = 100;
        }
    }
    pool.card_defs[usize::from(FX_ITEM_COIN_DISCARD.0)].trainer_program = Some(ProgramId(0));
    pool.programs.push(CompiledProgram::from_instrs(
        vec![prizeline_core::Condition::HasZoneMatching {
            seat: prizeline_core::RelSeat::Actor,
            zone: prizeline_core::PickZone::Hand,
            filter: prizeline_core::CardFilter::AnyCreature,
            min: 1,
        }],
        vec![Instr::GuessHiddenStat, Instr::Halt],
    ));
    let layout = Layout {
        slots: vec![
            (0, FX_BASIC_FIRE, vec![], vec![], 0),
            (9, FX_BASIC_WATER, vec![], vec![], 0),
        ],
        stadium: None,
        hand0: vec![FX_ITEM_COIN_DISCARD, FX_BASIC_FIRE],
    };
    let (spec, mut st, ext) = world(&pool, &layout);
    st.apply_action(
        &spec,
        Action::PlayTrainer {
            def_id: FX_ITEM_COIN_DISCARD,
        },
    )
    .unwrap();
    st.apply_action(
        &spec,
        Action::ChooseCardDef {
            def_id: FX_BASIC_FIRE,
        },
    )
    .unwrap();
    let p = packer(&pool, ObsMode::NativePlayerView);
    let obs = encode(&p, &spec, &st, &ext);
    assert_eq!(obs.counts[Family::F4 as usize], 2);
    assert_eq!([0, 1].map(|i| cell(&p, &obs, S::F4Number, i)), [0., 100.]);
    assert_eq!(
        cell(&p, &obs, S::PromptAnnouncedSpecies, 8),
        f64::from(spec.def(FX_BASIC_FIRE).species_id)
    );
    assert!(
        st.visible_card_refs(&spec, Seat::P1, &ext)
            .own_guess_card
            .is_none()
    );
    for seed in 0..8 {
        let sampled = st.clone_with_permuted_hidden(&spec, Seat::P1, seed);
        assert_eq!(obs, encode(&p, &spec, &sampled, &ext));
    }
}

#[test]
fn round1_audit_regressions_retreat_fetch_opphand_scaled_and_micro_prizes() {
    use prizeline_core::FormatConfig;
    use prizeline_env::fixtures::{FX_ITEM_SEARCH, FX_SUPPORTER_REFRESH};

    // P1 #2: ChooseRetreatEnergy with more hand rows than bodies never panics in legal_options
    // and distinguishes attached energy choices.
    {
        let mut pool = synthetic_card_pool();
        pool.card_defs[FX_BASIC_FIRE.0 as usize].retreat_cost = 1;
        let (d0, d1) = (deck_fire(), deck_water());
        let decks = match_decks(&d0, &d1);
        let (mut r0, mut r1) = (d0, d1);
        let take = |v: &mut Vec<u16>, d: CardDefId| -> Ref {
            let i = v.iter().position(|&x| x == d.0).unwrap();
            v.remove(i);
            card(d)
        };
        let a0 = take(&mut r0, FX_BASIC_FIRE);
        let e0 = [take(&mut r0, FX_FIRE_ENERGY), take(&mut r0, FX_WATER_ENERGY)];
        let b0 = take(&mut r0, FX_BASIC_DRAWER);
        let hand0 = [
            take(&mut r0, FX_BASIC_FIRE),
            take(&mut r0, FX_ITEM_SEARCH),
            take(&mut r0, FX_ITEM_COIN_DISCARD),
            take(&mut r0, FX_SUPPORTER_REFRESH),
        ];
        let a1 = take(&mut r1, FX_BASIC_WATER);
        let r0: Vec<Ref> = r0.into_iter().map(|d| card(CardDefId(d))).collect();
        let r1: Vec<Ref> = r1.into_iter().map(|d| card(CardDefId(d))).collect();
        let mut slots = [SettledBoardSlot::default(); MAX_BOARD_SLOTS];
        slots[0] = SettledBoardSlot { root: Some(a0), attached_energy: &e0, turn_entered: 1, ..Default::default() };
        slots[1] = SettledBoardSlot { root: Some(b0), turn_entered: 1, ..Default::default() };
        slots[9] = SettledBoardSlot { root: Some(a1), turn_entered: 1, ..Default::default() };
        let snap = SettledMainSnapshot {
            run_seed: 9,
            episode_id: 0,
            turn: 3,
            first_seat: Seat::P0,
            active_seat: Seat::P0,
            flags: [0, 0],
            bench_limit: [5, 5],
            ability_group_used: [0, 0],
            effects: &[],
            stadium: None,
            stadium_partner: None,
            second_attack_only: false,
            board_slots: &slots,
            hand: [&hand0, &r1[..6]],
            discard: [&[], &[]],
            lost: [&[], &[]],
            deck: [&r0[6..], &r1[12..]],
            prizes: [&r0[..6], &r1[6..12]],
        };
        let mut vocab = VocabRemap::identity(&pool.card_defs);
        vocab.card_def_to_ext = synthetic_vocab().card_def_to_ext;
        let mut sp = prizeline_env::SearchPool::new(
            pool,
            SchemaDescriptor::reference_v4(),
            vocab,
            ActionAdapter::NativeDirect,
            ObsMode::NativePlayerView,
        )
        .unwrap();
        let root = sp.begin_live_main(1, &decks, &snap).unwrap();
        let col = sp
            .get_legal_actions(root)
            .unwrap()
            .options
            .iter()
            .position(|&c| c == prizeline_env::AdapterChoice::Native(Action::Retreat { bench_slot: 1 }))
            .unwrap() as i32;
        let mut out = common::buffers(1, common::BIG_CAPS, false);
        let recs = sp.step_many(&[root], &[col], &[false], &[1], Some(&mut out.view())).unwrap();
        let opts = sp.legal_options(recs[0].child_id).unwrap();
        assert_eq!(opts.len(), 2);
        assert_ne!(opts[0].index, opts[1].index, "distinct retreat energies must have distinct indices");
    }

    // P1 #3 & #6: fetch-attach stage 2 deducts named F1a rows from own-deck bucket and gives
    // distinct legal_options indices.
    {
        let mut pool = synthetic_card_pool();
        let pid = ProgramId(pool.programs.len() as u16);
        pool.programs.push(CompiledProgram::from_instrs(
            vec![Condition::DeckNonEmpty(RelSeat::Actor)],
            vec![
                Instr::PickFromZone {
                    zone_owner: RelSeat::Actor,
                    src: PickZone::Deck,
                    filter: CardFilter::BasicEnergy,
                    min: 0,
                    max: 2,
                    distinct_elements: true,
                    dest: PickDest::SplitHandAndAttach,
                    reveal_public: true,
                },
                Instr::Halt,
            ],
        ));
        pool.card_defs[FX_ITEM_COIN_DISCARD.0 as usize].trainer_effect = None;
        pool.card_defs[FX_ITEM_COIN_DISCARD.0 as usize].trainer_program = Some(pid);
        let layout = Layout {
            slots: vec![
                (0, FX_BASIC_FIRE, vec![], vec![], 0),
                (9, FX_BASIC_WATER, vec![], vec![], 0),
            ],
            stadium: None,
            hand0: vec![FX_ITEM_COIN_DISCARD],
        };
        let (spec, mut st, ext) = world(&pool, &layout);
        // Ensure both fire and water energy exist in deck, then advance to stage 2 (pick 1st energy).
        let out = st.apply_action(&spec, Action::PlayTrainer { def_id: FX_ITEM_COIN_DISCARD }).unwrap();
        settle(&spec, &mut st, out);
        let first_e = st
            .legal_actions(&spec)
            .as_slice()
            .iter()
            .find_map(|a| match *a {
                Action::ChooseCardDef { def_id } => Some(def_id),
                _ => None,
            })
            .expect("energy option");
        let out = st.apply_action(&spec, Action::ChooseCardDef { def_id: first_e }).unwrap();
        settle(&spec, &mut st, out);
        assert_eq!(st.prompt_kind(), PromptKind::VmChooseCardDef);
        let mut desc = SchemaDescriptor::reference_v4();
        desc.overrides.energy_fetch_attach_ext_id = card(FX_ITEM_COIN_DISCARD).1;
        let mut vocab = VocabRemap::identity(&pool.card_defs);
        vocab.card_def_to_ext = synthetic_vocab().card_def_to_ext;
        let p = ObsPacker::new(desc.clone(), vocab, pool.card_defs.len(), ObsMode::NativePlayerView, ActionAdapter::NativeDirect).unwrap();
        let vis = st.visible_card_refs(&spec, Seat::P0, &ext);
        let o = encode(&p, &spec, &st, &ext);
        let n1a = o.counts[Family::F1a as usize] as usize;
        let own_deck_sum: usize = (0..n1a)
            .filter(|&r| {
                cell(&p, &o, S::F1aZone, r) == f64::from(desc.zone_codes.deck)
                    && cell(&p, &o, S::F1aOwner, r) == 0.0
            })
            .map(|r| cell(&p, &o, S::F1aMultiplicity, r) as usize)
            .sum();
        assert_eq!(own_deck_sum, usize::from(vis.own_deck_len), "stage-2 named F1a rows must not double-count deck");
        // Build a 60-card deck for P0 containing three distinct Basic Energy elements
        // (Fire, Water, Grass) so Stage 2 has >=2 distinct offered energy choices.
        let grass_energy = CardDefId(pool.card_defs.len() as u16);
        pool.card_defs.push(CardDef::basic_energy(
            grass_energy,
            grass_energy.0,
            Element::Grass,
        ));
        let mut d0 = deck_fire();
        let mut replaced = 0usize;
        for slot in &mut d0 {
            if *slot == FX_FIRE_ENERGY.0 && replaced < 4 {
                *slot = grass_energy.0;
                replaced += 1;
            }
        }
        assert_eq!(replaced, 4);
        let d1 = deck_water();
        let decks = match_decks(&d0, &d1);
        let (mut r0, mut r1) = (d0, d1);
        let take = |v: &mut Vec<u16>, d: CardDefId| -> Ref {
            let i = v.iter().position(|&x| x == d.0).unwrap();
            v.remove(i);
            card(d)
        };
        let a0 = take(&mut r0, FX_BASIC_FIRE);
        let h0 = [take(&mut r0, FX_ITEM_COIN_DISCARD)];
        let a1 = take(&mut r1, FX_BASIC_WATER);
        let r0: Vec<Ref> = r0.into_iter().map(|d| card(CardDefId(d))).collect();
        let r1: Vec<Ref> = r1.into_iter().map(|d| card(CardDefId(d))).collect();
        let mut slots = [SettledBoardSlot::default(); MAX_BOARD_SLOTS];
        slots[0] = SettledBoardSlot { root: Some(a0), turn_entered: 1, ..Default::default() };
        slots[9] = SettledBoardSlot { root: Some(a1), turn_entered: 1, ..Default::default() };
        let snap = SettledMainSnapshot {
            run_seed: 9,
            episode_id: 0,
            turn: 3,
            first_seat: Seat::P0,
            active_seat: Seat::P0,
            flags: [0, 0],
            bench_limit: [5, 5],
            ability_group_used: [0, 0],
            effects: &[],
            stadium: None,
            stadium_partner: None,
            second_attack_only: false,
            board_slots: &slots,
            hand: [&h0, &r1[..6]],
            discard: [&[], &[]],
            lost: [&[], &[]],
            deck: [&r0[6..], &r1[12..]],
            prizes: [&r0[..6], &r1[6..12]],
        };
        let mut vocab2 = VocabRemap::identity(&pool.card_defs);
        let mut ext_map = synthetic_vocab().card_def_to_ext;
        ext_map.push(card(grass_energy).1);
        vocab2.card_def_to_ext = ext_map;
        let mut sp = prizeline_env::SearchPool::new(
            pool,
            desc.clone(),
            vocab2,
            ActionAdapter::NativeDirect,
            ObsMode::NativePlayerView,
        )
        .unwrap();
        let root = sp.begin_live_main(1, &decks, &snap).unwrap();
        let play_col = sp
            .get_legal_actions(root)
            .unwrap()
            .options
            .iter()
            .position(|&c| c == prizeline_env::AdapterChoice::Native(Action::PlayTrainer { def_id: FX_ITEM_COIN_DISCARD }))
            .unwrap() as i32;
        let mut out = common::buffers(1, common::BIG_CAPS, false);
        let recs = sp.step_many(&[root], &[play_col], &[false], &[1], Some(&mut out.view())).unwrap();
        let s1 = recs[0].child_id;
        let recs2 = sp.step_many(&[s1], &[0], &[false], &[2], Some(&mut out.view())).unwrap();
        let opts = sp.legal_options(recs2[0].child_id).unwrap();
        let card_opts: Vec<_> = opts.iter().filter(|o| o.kind == desc.f4_types.card).collect();
        assert!(
            card_opts.len() >= 2,
            "expected >=2 distinct stage-2 energy choices, got {}",
            card_opts.len()
        );
        let indices: Vec<i32> = card_opts.iter().map(|o| o.index).collect();
        let mut uniq = indices.clone();
        uniq.sort();
        uniq.dedup();
        assert_eq!(indices.len(), uniq.len(), "stage-2 fetch options must have distinct indices");
    }

    // P1 #4: opponent-hand discard prompt with overlapping card in viewer's hand binds to OppHand.
    {
        let mut pool = synthetic_card_pool();
        let pid = ProgramId(pool.programs.len() as u16);
        pool.programs.push(CompiledProgram::from_instrs(
            vec![],
            vec![
                Instr::RevealOppHand { active: true },
                Instr::PickFromZone {
                    zone_owner: RelSeat::Opponent,
                    src: PickZone::Hand,
                    filter: CardFilter::Any,
                    min: 1,
                    max: 1,
                    distinct_elements: false,
                    dest: PickDest::ZoneOwnerDiscard,
                    reveal_public: true,
                },
                Instr::RevealOppHand { active: false },
                Instr::Halt,
            ],
        ));
        pool.card_defs[FX_ITEM_COIN_DISCARD.0 as usize].trainer_effect = None;
        pool.card_defs[FX_ITEM_COIN_DISCARD.0 as usize].trainer_program = Some(pid);
        let layout = Layout {
            slots: vec![
                (0, FX_BASIC_FIRE, vec![], vec![], 0),
                (9, FX_BASIC_WATER, vec![], vec![], 0),
            ],
            stadium: None,
            hand0: vec![FX_ITEM_COIN_DISCARD, FX_BASIC_WATER, FX_WATER_ENERGY],
        };
        let (spec, mut st, ext) = world(&pool, &layout);
        let out = st.apply_action(&spec, Action::PlayTrainer { def_id: FX_ITEM_COIN_DISCARD }).unwrap();
        settle(&spec, &mut st, out);
        assert_eq!(st.prompt_kind(), PromptKind::VmChooseCardDef);
        let p = packer(&pool, ObsMode::NativePlayerView);
        let o = encode(&p, &spec, &st, &ext);
        let f1b_off = offset(&o, Family::F1b);
        let n4 = o.counts[Family::F4 as usize] as usize;
        assert!(n4 > 0);
        for r in 0..n4 {
            let src = cell(&p, &o, S::F4SrcRow, r) as usize - f1b_off;
            assert_eq!(cell(&p, &o, S::F1bOwner, src), 1.0, "opp-hand pick must bind to opponent row, not own hand");
        }
    }

    // P1 #5: scaled RemainDamageCounter is not truncated or double-scaled in ServedLiveMasked.
    {
        let mut pool = synthetic_card_pool();
        pool.card_defs[FX_BASIC_FIRE.0 as usize].attacks[1] = Some(prizeline_core::AttackDef {
            usable_turn_one_going_first: false,
            cost: prizeline_core::EnergyCost::colorless(0),
            base_damage: 0,
            effect: AttackEffect::DistributeBenchCounters { counters: 3 },
            program: None,
        });
        let layout = Layout {
            slots: vec![
                (0, FX_BASIC_FIRE, vec![FX_FIRE_ENERGY], vec![], 0),
                (9, FX_BASIC_WATER, vec![], vec![], 0),
                (10, FX_BASIC_FIRE, vec![], vec![], 0),
            ],
            stadium: None,
            hand0: vec![],
        };
        let (spec, mut st, ext) = world(&pool, &layout);
        let out = st.apply_action(&spec, Action::Attack { attack_idx: 1 }).unwrap();
        settle(&spec, &mut st, out);
        let mut desc = SchemaDescriptor::reference_v4();
        desc.field_slots
            .iter_mut()
            .find(|s| s.semantic_field == S::RemainDamageCounter)
            .unwrap()
            .scale = 0.5;
        let mut vocab = VocabRemap::identity(&pool.card_defs);
        vocab.card_def_to_ext = synthetic_vocab().card_def_to_ext;
        let p_nat = ObsPacker::new(desc.clone(), vocab.clone(), pool.card_defs.len(), ObsMode::NativePlayerView, ActionAdapter::NativeDirect).unwrap();
        let cfg = LiveMaskConfig {
            mask_flags: 0,
            snapshot_belief: false,
            selection_context: false,
            damage_budget: false,
            unknown_opponent_rate: (0, 1),
            ..LiveMaskConfig::default()
        };
        let p_msk = ObsPacker::new(desc, vocab, pool.card_defs.len(), ObsMode::ServedLiveMasked(cfg), ActionAdapter::NativeDirect).unwrap();
        let on = encode(&p_nat, &spec, &st, &ext);
        let om = encode(&p_msk, &spec, &st, &ext);
        assert_eq!(cell(&p_nat, &on, S::RemainDamageCounter, 3), 1.5);
        assert_eq!(cell(&p_msk, &om, S::RemainDamageCounter, 3), 1.5);
    }

    // P1 #7: 2-prize format starts with 0 prizes taken for both seats.
    {
        let mut pool = synthetic_card_pool();
        pool.format = FormatConfig {
            prizes_per_seat: 2,
            ..FormatConfig::STANDARD_2026_02
        };
        let (d0, d1) = (deck_fire(), deck_water());
        let spec = pool.match_spec(&match_decks(&d0, &d1)).unwrap();
        let r0: Vec<Ref> = d0.iter().map(|&d| card(CardDefId(d))).collect();
        let r1: Vec<Ref> = d1.iter().map(|&d| card(CardDefId(d))).collect();
        let mut slots = [SettledBoardSlot::default(); MAX_BOARD_SLOTS];
        slots[0] = SettledBoardSlot { root: Some(r0[0]), turn_entered: 1, ..Default::default() };
        slots[9] = SettledBoardSlot { root: Some(r1[0]), turn_entered: 1, ..Default::default() };
        let snap = SettledMainSnapshot {
            run_seed: 1,
            episode_id: 0,
            turn: 1,
            first_seat: Seat::P0,
            active_seat: Seat::P0,
            flags: [0, 0],
            bench_limit: [5, 5],
            ability_group_used: [0, 0],
            effects: &[],
            stadium: None,
            stadium_partner: None,
            second_attack_only: false,
            board_slots: &slots,
            hand: [&r0[1..7], &r1[1..7]],
            discard: [&[], &[]],
            lost: [&[], &[]],
            deck: [&r0[9..], &r1[9..]],
            prizes: [&r0[7..9], &r1[7..9]],
        };
        let (st, ext) = MatchState::from_settled_main_snapshot(&spec, &snap).unwrap();
        let p = packer(&pool, ObsMode::NativePlayerView);
        let o = encode(&p, &spec, &st, &ext);
        assert_eq!(cell(&p, &o, S::OwnPrizesTaken, 1), 0.0);
        assert_eq!(cell(&p, &o, S::OppPrizesTaken, 1), 0.0);
    }
}

#[test]
fn hammers_parity_pick_zone_flat_hammer_move_damage_switch_and_confirm() {
    let d = SchemaDescriptor::reference_v4();

    // 1. PickFromZone(Discard) binds strictly to OwnDiscard even with a duplicate in OwnHand.
    {
        let mut pool = synthetic_card_pool();
        let pid = ProgramId(pool.programs.len() as u16);
        pool.programs.push(CompiledProgram::from_instrs(
            vec![],
            vec![Instr::PickFromZone {
                zone_owner: RelSeat::Actor,
                src: PickZone::Discard,
                filter: CardFilter::BasicEnergy,
                min: 1,
                max: 1,
                distinct_elements: false,
                dest: PickDest::ActorHand,
                reveal_public: true,
            }, Instr::Halt],
        ));
        pool.card_defs[FX_ITEM_COIN_DISCARD.0 as usize].trainer_effect = None;
        pool.card_defs[FX_ITEM_COIN_DISCARD.0 as usize].trainer_program = Some(pid);
        let (d0, d1) = (deck_fire(), deck_water());
        let spec = pool.match_spec(&match_decks(&d0, &d1)).unwrap();
        let mut rest0 = d0;
        let mut rest1 = d1;
        let take = |v: &mut Vec<u16>, def: CardDefId| -> Ref {
            let i = v.iter().position(|&x| x == def.0).unwrap();
            v.remove(i);
            card(def)
        };
        let a0 = take(&mut rest0, FX_BASIC_FIRE);
        let h0 = [
            take(&mut rest0, FX_ITEM_COIN_DISCARD),
            take(&mut rest0, FX_FIRE_ENERGY),
        ];
        let disc0 = [take(&mut rest0, FX_FIRE_ENERGY)];
        let a1 = take(&mut rest1, FX_BASIC_WATER);
        let r0: Vec<Ref> = rest0.into_iter().map(|x| card(CardDefId(x))).collect();
        let r1: Vec<Ref> = rest1.into_iter().map(|x| card(CardDefId(x))).collect();
        let mut slots = [SettledBoardSlot::default(); MAX_BOARD_SLOTS];
        slots[0] = SettledBoardSlot { root: Some(a0), turn_entered: 1, ..Default::default() };
        slots[9] = SettledBoardSlot { root: Some(a1), turn_entered: 1, ..Default::default() };
        let snap = SettledMainSnapshot {
            run_seed: 1,
            episode_id: 0,
            turn: 3,
            first_seat: Seat::P0,
            active_seat: Seat::P0,
            flags: [0, 0],
            bench_limit: [5, 5],
            ability_group_used: [0, 0],
            effects: &[],
            stadium: None,
            stadium_partner: None,
            second_attack_only: false,
            board_slots: &slots,
            hand: [&h0, &r1[..6]],
            discard: [&disc0, &[]],
            lost: [&[], &[]],
            deck: [&r0[6..], &r1[12..]],
            prizes: [&r0[..6], &r1[6..12]],
        };
        let (mut st, ext) = MatchState::from_settled_main_snapshot(&spec, &snap).unwrap();
        let out = st
            .apply_action(&spec, Action::PlayTrainer { def_id: FX_ITEM_COIN_DISCARD })
            .unwrap();
        settle(&spec, &mut st, out);
        assert_eq!(st.prompt_kind(), PromptKind::VmChooseCardDef);
        let p = packer(&pool, ObsMode::NativePlayerView);
        let o = encode(&p, &spec, &st, &ext);
        assert_eq!(cell(&p, &o, S::F4Area, 0), f64::from(d.area_codes.trash));
        let src_abs = cell(&p, &o, S::F4SrcRow, 0) as usize;
        let f1b_start = (o.counts[0] + o.counts[1] + o.counts[2]) as usize;
        let f1b_row = src_abs - f1b_start;
        assert_eq!(cell(&p, &o, S::F1bZone, f1b_row), f64::from(d.zone_codes.discard));
    }

    // 2. DittoCompat flattens Instr::DiscardOppEnergy into 1-step OPT_ENERGY across all opp hosts.
    {
        let mut pool = synthetic_card_pool();
        let pid = ProgramId(pool.programs.len() as u16);
        pool.programs.push(CompiledProgram::from_instrs(
            vec![],
            vec![Instr::DiscardOppEnergy { special_only: false }, Instr::Halt],
        ));
        pool.card_defs[FX_ITEM_COIN_DISCARD.0 as usize].trainer_effect = None;
        pool.card_defs[FX_ITEM_COIN_DISCARD.0 as usize].trainer_program = Some(pid);
        let (spec, mut st, ext) = world(
            &pool,
            &Layout {
                slots: vec![
                    (0, FX_BASIC_FIRE, vec![], vec![], 0),
                    (9, FX_BASIC_WATER, vec![FX_FIRE_ENERGY, FX_WATER_ENERGY], vec![], 0),
                    (10, FX_BASIC_FIRE, vec![FX_FIRE_ENERGY], vec![], 0),
                ],
                stadium: None,
                hand0: vec![FX_ITEM_COIN_DISCARD],
            },
        );
        let out = st
            .apply_action(&spec, Action::PlayTrainer { def_id: FX_ITEM_COIN_DISCARD })
            .unwrap();
        settle(&spec, &mut st, out);
        let mut vocab = VocabRemap::identity(&pool.card_defs);
        vocab.card_def_to_ext = synthetic_vocab().card_def_to_ext;
        let p = ObsPacker::new(
            d.clone(),
            vocab,
            pool.card_defs.len(),
            ObsMode::NativePlayerView,
            ActionAdapter::DittoCompat,
        )
        .unwrap();
        let (o, map) = p.encode_as(&st, &spec, &ext, Seat::P0, AdapterState::Idle, MaskKey::default(), 0);
        assert!(map.opp_energy_flat_prompt);
        assert_eq!(map.options.len(), 3, "expected 2 energies on active + 1 on bench");
        assert_eq!(cell(&p, &o, S::SelectType, 3), 4.0);
        for r in 0..3 {
            assert_eq!(cell(&p, &o, S::F4Type, r), f64::from(d.f4_types.energy));
            assert_eq!(cell(&p, &o, S::F4Count, r), 1.0);
        }
        // Applying a 2-energy-host option atomically removes that exact energy and returns to Main.
        let mut ast = AdapterState::Idle;
        let choice = map
            .options
            .iter()
            .copied()
            .find(|c| {
                matches!(
                    c,
                    prizeline_env::AdapterChoice::DiscardOppHostEnergy {
                        slot: 9,
                        def_id
                    } if *def_id == FX_WATER_ENERGY
                )
            })
            .unwrap();
        let out = ActionAdapter::DittoCompat.apply(&mut ast, &mut st, &spec, choice).unwrap();
        settle(&spec, &mut st, out);
        assert_eq!(st.phase(), Phase::Main);
        let vis = st.visible_card_refs(&spec, Seat::P0, &ext);
        let active_e: Vec<_> = vis.board[9]
            .as_ref()
            .unwrap()
            .attached_energy
            .iter()
            .map(|r| r.def_id)
            .collect();
        assert_eq!(active_e, vec![FX_FIRE_ENERGY]);
    }

    // 3. MoveDamageCounters emits context 16 on stage 2 (opp target) and 40 on stage 3 (count).
    {
        let mut pool = synthetic_card_pool();
        let pid = ProgramId(pool.programs.len() as u16);
        pool.programs.push(CompiledProgram::from_instrs(
            vec![],
            vec![Instr::MoveDamageCounters { max_counters: 3 }, Instr::Halt],
        ));
        pool.card_defs[FX_ITEM_COIN_DISCARD.0 as usize].trainer_effect = None;
        pool.card_defs[FX_ITEM_COIN_DISCARD.0 as usize].trainer_program = Some(pid);
        let (spec, mut st, ext) = world(
            &pool,
            &Layout {
                slots: vec![
                    (0, FX_BASIC_FIRE, vec![], vec![], 30),
                    (9, FX_BASIC_WATER, vec![], vec![], 0),
                ],
                stadium: None,
                hand0: vec![FX_ITEM_COIN_DISCARD],
            },
        );
        let out = st
            .apply_action(&spec, Action::PlayTrainer { def_id: FX_ITEM_COIN_DISCARD })
            .unwrap();
        settle(&spec, &mut st, out);
        let p = packer(&pool, ObsMode::NativePlayerView);
        let o1 = encode(&p, &spec, &st, &ext);
        assert_ne!(cell(&p, &o1, S::SelectContext, 3), f64::from(d.selection_contexts.damage_counter.1));
        let out = st.apply_action(&spec, Action::ChooseSlot { slot: 0 }).unwrap();
        settle(&spec, &mut st, out);
        let o2 = encode(&p, &spec, &st, &ext);
        assert_eq!(cell(&p, &o2, S::SelectContext, 3), f64::from(d.selection_contexts.damage_counter.1));
        let out = st.apply_action(&spec, Action::ChooseSlot { slot: 9 }).unwrap();
        settle(&spec, &mut st, out);
        assert_eq!(st.prompt_kind(), PromptKind::VmChooseCount);
        let o3 = encode(&p, &spec, &st, &ext);
        assert_eq!(cell(&p, &o3, S::SelectType, 3), 8.0);
        assert_eq!(cell(&p, &o3, S::SelectContext, 3), 40.0);
    }

    // 4. Instr::SwitchActive emits context=switch (3) pre-mask -> promotion (4) + effect=0 masked.
    {
        let mut pool = synthetic_card_pool();
        let pid = ProgramId(pool.programs.len() as u16);
        pool.programs.push(CompiledProgram::from_instrs(
            vec![],
            vec![Instr::SwitchActive { seat: RelSeat::Opponent }, Instr::Halt],
        ));
        pool.card_defs[FX_ITEM_COIN_DISCARD.0 as usize].trainer_effect = None;
        pool.card_defs[FX_ITEM_COIN_DISCARD.0 as usize].trainer_program = Some(pid);
        let (spec, mut st, ext) = world(
            &pool,
            &Layout {
                slots: vec![
                    (0, FX_BASIC_FIRE, vec![], vec![], 0),
                    (9, FX_BASIC_WATER, vec![], vec![], 0),
                    (10, FX_BASIC_FIRE, vec![], vec![], 0),
                ],
                stadium: None,
                hand0: vec![FX_ITEM_COIN_DISCARD],
            },
        );
        let out = st
            .apply_action(&spec, Action::PlayTrainer { def_id: FX_ITEM_COIN_DISCARD })
            .unwrap();
        settle(&spec, &mut st, out);
        let p_nat = packer(&pool, ObsMode::NativePlayerView);
        let on = encode(&p_nat, &spec, &st, &ext);
        assert_eq!(cell(&p_nat, &on, S::SelectContext, 3), f64::from(d.selection_contexts.switch));
        let p_msk = packer(&pool, ObsMode::ServedLiveMasked(LiveMaskConfig::default()));
        let om = encode(&p_msk, &spec, &st, &ext);
        assert_eq!(cell(&p_msk, &om, S::SelectContext, 3), f64::from(d.selection_contexts.promotion));
        assert_eq!(cell(&p_msk, &om, S::SelectContextCard, 3), f64::from(card(FX_ITEM_COIN_DISCARD).1));
        assert_eq!(cell(&p_msk, &om, S::SelectEffectExtId, 3), 0.0);
    }

    // 5. VmConfirmTrigger uses context 43 (trigger confirmation, not go-first 41).
    assert_eq!(d.prompt_codes[PromptKind::VmConfirmTrigger as usize].context, 43);
}

#[test]
fn f3_emits_only_extra_attacks_with_ordinal_ge_2_and_unmapped_attack_id_is_zero() {
    let mut pool = synthetic_card_pool();
    // Give FX_BASIC_FIRE `CanUseOwnBenchAttacks` so bench allies contribute depth >= 1
    // (ordinal >= 2) extra attacks while base attacks remain on F2 only.
    pool.card_defs[FX_BASIC_FIRE.0 as usize].passive = PassiveEffect::CanUseOwnBenchAttacks;
    let bench_atk = prizeline_core::AttackDef {
        cost: prizeline_core::EnergyCost::colorless(1),
        base_damage: 30,
        effect: AttackEffect::None,
        program: None,
        usable_turn_one_going_first: false,
    };
    pool.card_defs[FX_BASIC_DRAWER.0 as usize].attacks = [Some(bench_atk), None];

    let mut vocab = synthetic_vocab();
    // Map only FX_BASIC_DRAWER's ext_id in `attack_by_ext`, intentionally leaving
    // FX_BASIC_FIRE / FX_BASIC_WATER unmapped to verify P0-B returns 0 (never collides).
    vocab.attack_by_ext = vec![(card(FX_BASIC_DRAWER).1, [9001, 0])];
    let desc = SchemaDescriptor::reference_v4();
    let p_nat = ObsPacker::new(
        desc.clone(),
        vocab.clone(),
        pool.card_defs.len(),
        ObsMode::NativePlayerView,
        ActionAdapter::NativeDirect,
    )
    .unwrap();
    let p_msk = ObsPacker::new(
        desc,
        vocab,
        pool.card_defs.len(),
        ObsMode::ServedLiveMasked(LiveMaskConfig::default()),
        ActionAdapter::NativeDirect,
    )
    .unwrap();

    // 1. Plain active creatures with no bench / extra attack sources emit 0 F3 rows,
    //    and unmapped creatures in an external attack_by_ext table get attack_id = 0.
    let (spec0, st0, ext0) = world(
        &pool,
        &Layout {
            slots: vec![
                (0, FX_BASIC_FIRE, vec![], vec![], 0),
                (9, FX_BASIC_WATER, vec![], vec![], 0),
            ],
            stadium: None,
            hand0: vec![],
        },
    );
    let o0_nat = encode(&p_nat, &spec0, &st0, &ext0);
    let o0_msk = encode(&p_msk, &spec0, &st0, &ext0);
    assert_eq!(o0_nat.counts[Family::F3 as usize], 0);
    assert_eq!(o0_msk.counts[Family::F3 as usize], 0);
    assert_eq!(cell(&p_nat, &o0_nat, S::F2AttackId0, 0), 0.0);
    assert_eq!(cell(&p_msk, &o0_msk, S::F2AttackId0, 0), 0.0);

    // 2. Adding a benched ally (depth == 1) emits exactly 1 F3 row for the active's copied
    //    attack with ordinal == 2 and mapped attack_id == 9001 (zero ordinal 0/1 rows).
    let (spec1, st1, ext1) = world(
        &pool,
        &Layout {
            slots: vec![
                (0, FX_BASIC_FIRE, vec![FX_FIRE_ENERGY], vec![], 0),
                (1, FX_BASIC_DRAWER, vec![], vec![], 0),
                (9, FX_BASIC_WATER, vec![], vec![], 0),
            ],
            stadium: None,
            hand0: vec![],
        },
    );
    for (p, o, want_cost_met) in [
        (&p_nat, encode(&p_nat, &spec1, &st1, &ext1), 1.0),
        (&p_msk, encode(&p_msk, &spec1, &st1, &ext1), 0.0),
    ] {
        assert_eq!(o.counts[Family::F3 as usize], 1);
        assert_eq!(cell(p, &o, S::F3AttackOrdinal, 0), 2.0);
        assert_eq!(cell(p, &o, S::F3AttackId, 0), 9001.0);
        assert_eq!(cell(p, &o, S::F3CostMet, 0), want_cost_met);
    }
}
