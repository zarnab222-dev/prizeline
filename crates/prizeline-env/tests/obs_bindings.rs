//! Targeted observation bindings on settled synthetic worlds: effective HP and
//! wildcard energy in F2, stadium-ability / selected-host / yes-no F4 rows,
//! engine-sourced remaining damage counters, and F1a/F1b count accounting.

mod common;

use common::{Game, card};
use prizeline_core::{
    AbilityDef, Action, AttackEffect, CardDefId, CardFilter, CompiledProgram, Condition, Instr,
    MAX_BOARD_SLOTS, MAX_CARDS, MatchSpec, MatchState, PassiveEffect, Phase, PickDest, PickZone,
    ProgramId, PromptKind, RelSeat, Seat, SettledBoardSlot, SettledMainSnapshot, SimpleEffect,
    StepOutcome, TriggerDef, TriggerKind,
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
    // The native row names no context card. The served mask names the effect
    // source as both card and effect and hides this entity prompt's context.
    assert_eq!(cell(&p, &o, S::SelectContextCard, sel), 0.0);
    assert_eq!(valid(&p, &o, S::SelectContextCard, sel), 0.0);
    assert_eq!(valid(&p, &o, S::SelectContext, sel), 1.0);
    let p = packer(&pool, ObsMode::ServedLiveMasked(LiveMaskConfig::default()));
    let o = encode(&p, &spec, &st, &ext);
    for field in [S::SelectContextCard, S::SelectEffectExtId] {
        assert_eq!(cell(&p, &o, field, sel), f64::from(card(FX_BASIC_DRAWER).1), "{field:?}");
        assert_eq!(valid(&p, &o, field, sel), 1.0, "{field:?}");
    }
    assert_eq!(cell(&p, &o, S::SelectContext, sel), 0.0);
    assert_eq!(valid(&p, &o, S::SelectContext, sel), 0.0);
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
                revealed_hand_seen += usize::from(opp_hand_rows > 0);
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
