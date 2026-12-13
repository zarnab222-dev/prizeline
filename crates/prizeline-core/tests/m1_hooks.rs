//! M1 core hooks: `visible_card_refs`, CTDE bags, `sample_chance_with_nonce`, and
//! `from_settled_main_snapshot` on a tiny synthetic (IP-free) card set.

use prizeline_core::{
    AttackDef, AttackEffect, CardDef, CardDefId, ChanceSpec, Element, EnergyCost, FormatConfig,
    MAX_BOARD_SLOTS, MAX_CARDS, MatchSpec, MatchState, PassiveEffect, Phase, RngDomain, Seat,
    SettledBoardSlot, SettledEffect, SettledMainSnapshot, SimpleEffect, Stage, StepError,
    StepOutcome, Supertype, TrainerKind, VisibleCardRef, keyed_u64,
};

const CREATURE: CardDefId = CardDefId(0);
const ENERGY: CardDefId = CardDefId(1);
const ITEM: CardDefId = CardDefId(2);

const FORMAT: FormatConfig = FormatConfig {
    deck_size_per_seat: 20,
    opening_hand_size: 5,
    prizes_per_seat: 2,
    bench_limit: 3,
    turn_limit: 40,
    ..FormatConfig::STANDARD_2026_02
};

fn defs() -> Vec<CardDef> {
    let creature = CardDef {
        hand_bench_condition: None,
        setup_place_active: false,
        enter_only_via_effect: false,
        evolution_alias: None,
        allow_turn_one_first_supporter: false,
        is_combined_stadium: false,
        id: CREATURE,
        species_id: 0,
        supertype: Supertype::Creature,
        stage: Some(Stage::Basic),
        evolves_from_species: None,
        trainer_kind: None,
        energy_kind: None,
        element: Element::Fire,
        hp: 60,
        weakness: None,
        resistance: None,
        retreat_cost: 1,
        prize_value: 1,
        has_rule_box: false,
        is_tera: false,
        is_ace_spec: false,
        trait_mask: 0,
        energy_provides: Element::Colorless,
        energy_amount: 0,
        energy_provision: prizeline_core::spec::EnergyProvision::Standard,
        attacks: [
            Some(AttackDef {
                usable_turn_one_going_first: false,
                cost: EnergyCost::colorless(1),
                base_damage: 20,
                effect: AttackEffect::CoinFlipBonusDamage { bonus_damage: 20 },
                program: None,
            }),
            None,
        ],
        ability: None,
        stadium_ability: None,
        trainer_effect: None,
        trainer_program: None,
        trigger: None,
        passive_when: None,
        second_passive: None,
        passive: PassiveEffect::None,
    };
    let item = CardDef {
        hand_bench_condition: None,
        id: ITEM,
        species_id: 2,
        supertype: Supertype::Trainer,
        stage: None,
        trainer_kind: Some(TrainerKind::Item),
        hp: 0,
        retreat_cost: 0,
        prize_value: 0,
        element: Element::Colorless,
        attacks: [None, None],
        trainer_effect: Some(SimpleEffect::Draw { count: 1 }),
        ..creature
    };
    vec![creature, CardDef::basic_energy(ENERGY, 1, Element::Fire), item]
}

fn deck() -> Vec<CardDefId> {
    [(CREATURE, 8), (ENERGY, 8), (ITEM, 4)]
        .iter()
        .flat_map(|&(d, n)| core::iter::repeat_n(d, n))
        .collect()
}

fn spec() -> MatchSpec {
    MatchSpec::new(FORMAT, defs(), &deck(), &deck()).unwrap()
}

/// Two printings per definition, alternating by physical card id.
fn ext_ids() -> [i32; MAX_CARDS] {
    let s = spec();
    let mut ext = [0; MAX_CARDS];
    for (c, e) in ext.iter_mut().enumerate().take(s.card_count as usize) {
        *e = 100 * i32::from(s.card_to_def[c].0) + (c % 2) as i32;
    }
    ext
}

fn settle(st: &mut MatchState, spec: &MatchSpec, mut out: StepOutcome) -> StepOutcome {
    while let StepOutcome::Chance { .. } = out {
        out = st.sample_chance(spec).unwrap().1;
    }
    out
}

/// Random self-play, calling `f` at every decision.
fn play(seed: u64, mut f: impl FnMut(&MatchState, u64)) {
    let spec = spec();
    let mut st = MatchState::new_initial(&spec, seed, 1, Seat::from_u8((seed & 1) as u8));
    let out = st.advance(&spec);
    let mut out = settle(&mut st, &spec, out);
    let mut k = 0u64;
    while let StepOutcome::Decision { .. } = out {
        k += 1;
        f(&st, k);
        let legal = st.legal_actions(&spec);
        let i = (keyed_u64(seed, k, RngDomain::DrawChoice, 1) % legal.len() as u64) as usize;
        out = st.apply_action(&spec, legal.as_slice()[i]).unwrap();
        out = settle(&mut st, &spec, out);
        assert!(k < 5_000);
    }
}

#[test]
fn visible_card_refs_noninterfering_sorted_and_consistent_with_player_view() {
    let spec = spec();
    let ext = ext_ids();
    let mut checks = 0;
    for seed in 0..10 {
        play(seed, |st, k| {
            for viewer in [Seat::P0, Seat::P1] {
                let a = st.visible_card_refs(&spec, viewer, &ext);
                let perm = st.clone_with_permuted_hidden(&spec, viewer, seed * 977 + k);
                assert_eq!(a, perm.visible_card_refs(&spec, viewer, &ext));
                let pv = st.player_view(&spec, viewer);
                let defs = |v: &[VisibleCardRef]| v.iter().map(|r| r.def_id).collect::<Vec<_>>();
                for zone in [&a.own_hand, &a.own_discard, &a.opp_discard, &a.own_revealed] {
                    assert!(zone.windows(2).all(|w| w[0] <= w[1]));
                    assert!(zone.iter().all(|r| r.ext_id / 100 == i32::from(r.def_id.0)));
                }
                assert_eq!(defs(&a.own_hand), pv.own_hand);
                assert_eq!(defs(&a.own_discard), pv.own_discard);
                assert_eq!(defs(&a.opp_discard), pv.opp_discard);
                assert_eq!(defs(&a.own_lost), pv.own_lost);
                assert_eq!(defs(&a.own_revealed), pv.own_revealed);
                assert_eq!(defs(&a.opp_revealed_hand), pv.opp_revealed_hand);
                assert_eq!(
                    (a.own_deck_len, a.own_prizes_len, a.opp_hand_len, a.opp_deck_len, a.opp_prizes_len),
                    (pv.own_deck_len, pv.own_prizes_len, pv.opp_hand_len, pv.opp_deck_len, pv.opp_prizes_len)
                );
                for (r, b) in a.board.iter().zip(&pv.board) {
                    assert_eq!(r.is_some(), b.is_some());
                    if let (Some(r), Some(b)) = (r, b) {
                        assert_eq!(r.root.map(|x| x.def_id), b.root_def);
                        assert_eq!(defs(&r.attached_energy), b.attached_energy);
                        assert_eq!(r.damage, b.damage);
                    }
                }
                checks += 1;
            }
        });
    }
    assert!(checks > 200, "{checks}");
}

#[cfg(feature = "ctde-privileged")]
#[test]
fn ctde_bags_are_sorted_privileged_and_detected_by_the_permutation_harness() {
    let spec = spec();
    let (mut caught, mut checks) = (0, 0);
    for seed in 0..10 {
        play(seed, |st, k| {
            let viewer = st.chooser();
            let bags = |s: &MatchState| {
                let mut h = [CardDefId(0); 20];
                let mut p = [CardDefId(0); 2];
                let (nh, np) = s.ctde_privileged_bags_sorted(&spec, viewer, &mut h, &mut p);
                (h[..nh].to_vec(), p[..np].to_vec())
            };
            let (h, p) = bags(st);
            let pv = st.player_view(&spec, viewer);
            assert_eq!(h.len(), pv.opp_hand_len as usize);
            assert_eq!(p.len(), pv.own_prizes_len as usize);
            assert!(h.windows(2).all(|w| w[0] <= w[1]) && p.windows(2).all(|w| w[0] <= w[1]));
            // Canary: the bags depend on hidden information, so a viewer-keyed
            // permutation must (sometimes) change them while the view stays fixed.
            let perm = st.clone_with_permuted_hidden(&spec, viewer, seed * 31 + k);
            assert_eq!(perm.player_view(&spec, viewer), pv);
            checks += 1;
            if bags(&perm) != (h, p) {
                caught += 1;
            }
        });
    }
    assert!(caught * 10 > checks, "canary caught {caught}/{checks}");
}

fn card(def: CardDefId) -> (CardDefId, i32) {
    (def, 100 * i32::from(def.0))
}

/// Settled turn-3 world: both seats have an active creature with one energy, P0
/// also a benched creature; `run_seed` varies freely.
fn with_settled<R>(run_seed: u64, f: impl FnOnce(&MatchSpec, SettledMainSnapshot<'_>) -> R) -> R {
    let spec = spec();
    let e = [card(ENERGY)];
    let mut slots = [SettledBoardSlot::default(); MAX_BOARD_SLOTS];
    for s in [0usize, 9] {
        slots[s] = SettledBoardSlot {
            root: Some(card(CREATURE)),
            attached_energy: &e,
            turn_entered: 1 + (s / 9) as u16,
            ..SettledBoardSlot::default()
        };
    }
    slots[1] = SettledBoardSlot {
        root: Some(card(CREATURE)),
        turn_entered: 1,
        ..SettledBoardSlot::default()
    };
    let hand0 = [card(ENERGY), card(ITEM), card(CREATURE)];
    let hand1 = [card(ITEM), card(ENERGY), card(ENERGY), card(CREATURE)];
    let prizes = [card(CREATURE), card(ENERGY)];
    // Remaining: P0 used 4C+2E+1I+... compute deck as the multiset complement.
    let complement = |used: &[(CardDefId, i32)]| {
        let mut rest: Vec<(CardDefId, i32)> = deck().into_iter().map(card).collect();
        for u in used {
            let i = rest.iter().position(|r| r.0 == u.0).unwrap();
            rest.remove(i);
        }
        rest
    };
    let used0 = [card(CREATURE), card(ENERGY), card(CREATURE)]
        .into_iter()
        .chain(hand0)
        .chain(prizes)
        .collect::<Vec<_>>();
    let used1 = [card(CREATURE), card(ENERGY)]
        .into_iter()
        .chain(hand1)
        .chain(prizes)
        .collect::<Vec<_>>();
    let deck0 = complement(&used0);
    let deck1 = complement(&used1);
    let snap = SettledMainSnapshot {
        run_seed,
        episode_id: 0,
        turn: 3,
        first_seat: Seat::P0,
        active_seat: Seat::P0,
        flags: [0, 0],
        bench_limit: [3, 3],
        ability_group_used: [0, 0],
        effects: &[],
        stadium: None,
        stadium_partner: None,
        second_attack_only: false,
        board_slots: &slots,
        hand: [&hand0, &hand1],
        discard: [&[], &[]],
        lost: [&[], &[]],
        deck: [&deck0, &deck1],
        prizes: [&prizes, &prizes],
    };
    f(&spec, snap)
}

#[test]
fn sample_chance_with_nonce_is_a_pure_function_of_nonce_and_position() {
    let attack = prizeline_core::Action::Attack { attack_idx: 0 };
    let at_coin = |seed: u64| {
        with_settled(seed, |spec, snap| {
            let (mut st, _) = MatchState::from_settled_main_snapshot(spec, &snap).unwrap();
            assert_eq!(
                st.sample_chance_with_nonce(spec, 1),
                Err(StepError::NotAtChance),
                "decision node"
            );
            let out = st.apply_action(spec, attack).unwrap();
            assert!(matches!(out, StepOutcome::Chance { spec: ChanceSpec::FairCoin, outcomes: 2 }));
            (spec.clone(), st)
        })
    };
    let (spec, a) = at_coin(1);
    let (_, b) = at_coin(0xFFFF_0000);
    assert_ne!(a.canonical_hash(&spec, true), b.canonical_hash(&spec, true), "run seeds differ");
    let mut seen = [0; 2];
    for nonce in 0..64u64 {
        let (mut x, mut y, mut z) = (a.snapshot(), b.snapshot(), a.snapshot());
        let rx = x.sample_chance_with_nonce(&spec, nonce).unwrap();
        let ry = y.sample_chance_with_nonce(&spec, nonce).unwrap();
        let rz = z.sample_chance_with_nonce(&spec, nonce).unwrap();
        assert_eq!(rx.0, ry.0, "outcome must not depend on run_seed");
        assert_eq!(rx, rz, "same nonce, same state, same outcome");
        assert_eq!(x.canonical_hash(&spec, true), z.canonical_hash(&spec, true));
        assert_eq!(x.canonical_hash(&spec, false), y.canonical_hash(&spec, false));
        seen[rx.0 as usize] += 1;
        // The episode stream is restored and advanced by the consumed draws:
        // the next episode-RNG draw differs from a fresh `sample_chance` on `a`.
        let mut w = a.snapshot();
        w.sample_chance(&spec).unwrap();
        assert_eq!(
            w.canonical_hash(&spec, true) == x.canonical_hash(&spec, true),
            w.canonical_hash(&spec, false) == x.canonical_hash(&spec, false),
            "nonce sampling must leave the episode RNG position identical to plain sampling"
        );
    }
    assert!(seen[0] > 10 && seen[1] > 10, "{seen:?}");
}

#[test]
fn settled_replacement_history_is_versioned_scoped_and_expires() {
    with_settled(7, |_, snap| {
        // Use the fixture's third definition for the displaced creature.
        let displaced = ITEM;
        let mut cards = defs();
        cards[usize::from(displaced.0)] = CardDef {
            id: displaced,
            species_id: displaced.0,
            ability: Some(prizeline_core::AbilityDef::new(SimpleEffect::Draw { count: 1 })),
            ..cards[usize::from(CREATURE.0)]
        };
        let legacy = MatchSpec::new(FORMAT, cards, &deck(), &deck()).unwrap();
        let prior = SettledEffect {
            kind: prizeline_core::EffectKind::AbilityHistory,
            subject_seat: Seat::P0,
            subject_slot: Some(0),
            expiry_turn: snap.turn + 1,
            expiry_phase: Phase::TurnStartDraw,
            param: displaced.0,
            extra: 1,
            flags: 0,
            source_slot: None,
        };
        let load = |spec: &MatchSpec, effects: &[SettledEffect]| {
            MatchState::from_settled_main_snapshot(spec, &SettledMainSnapshot { effects, ..snap })
        };
        assert!(load(&legacy, &[prior]).is_err());
        let v2 = prizeline_core::SimulationVersion::V2.configure(legacy);
        let (mut st, _) = load(&v2, &[prior]).unwrap();
        assert_eq!(st.active_effects_view(), [prior]);
        st.apply_action(&v2, prizeline_core::Action::EndTurn).unwrap();
        assert!(st.active_effects_view().is_empty());
        assert!(load(&v2, &[prior; 2]).is_err());
        for bad in [
            SettledEffect { subject_slot: None, ..prior },
            SettledEffect {
                subject_seat: Seat::P1,
                subject_slot: Some(prizeline_core::active_slot(Seat::P1) as u8),
                ..prior
            },
            SettledEffect { param: CREATURE.0, ..prior },
            SettledEffect { param: ENERGY.0, ..prior },
            SettledEffect { extra: 0, ..prior },
            SettledEffect { extra: 4, ..prior },
            SettledEffect { flags: 1, ..prior },
            SettledEffect { source_slot: Some(1), ..prior },
            SettledEffect { expiry_turn: snap.turn + 2, ..prior },
        ] {
            assert!(load(&v2, &[bad]).is_err(), "{bad:?}");
        }
    });
}

#[test]
fn from_settled_round_trip_and_rejections() {
    with_settled(7, |spec, snap| {
        let (st, ext) = MatchState::from_settled_main_snapshot(spec, &snap).unwrap();
        assert_eq!(st.phase(), Phase::Main);
        assert_eq!(st.chooser(), Seat::P0);
        assert_eq!(st.bench_limit(Seat::P0), 3);
        assert!(st.active_effects_view().is_empty());
        let refs = st.visible_card_refs(spec, Seat::P0, &ext);
        let mut hand: Vec<VisibleCardRef> = snap.hand[0]
            .iter()
            .map(|&(d, e)| VisibleCardRef { def_id: d, ext_id: e })
            .collect();
        hand.sort();
        assert_eq!(refs.own_hand, hand);
        assert_eq!(refs.own_deck_len as usize, snap.deck[0].len());

        let effect = SettledEffect {
            kind: prizeline_core::EffectKind::ItemLock,
            subject_seat: Seat::P1,
            subject_slot: Some(9),
            expiry_turn: 4,
            expiry_phase: Phase::TurnStartDraw,
            param: 0,
            extra: 0,
            flags: 0,
            source_slot: None,
        };
        let one = [effect];
        let ok = SettledMainSnapshot { effects: &one, ..snap };
        let (st, _) = MatchState::from_settled_main_snapshot(spec, &ok).unwrap();
        assert_eq!(st.active_effects_view(), vec![effect]);

        let reject = |s: SettledMainSnapshot<'_>, why: &str| {
            assert!(MatchState::from_settled_main_snapshot(spec, &s).is_err(), "{why}");
        };
        let many = [effect; 33];
        reject(SettledMainSnapshot { effects: &many, ..snap }, "too many effects");
        reject(SettledMainSnapshot { turn: 0, ..snap }, "turn 0");
        reject(SettledMainSnapshot { turn: 4, ..snap }, "turn parity");
        reject(SettledMainSnapshot { bench_limit: [9, 3], ..snap }, "bench limit");
        let bad_effect = [SettledEffect { subject_slot: Some(5), ..effect }];
        reject(SettledMainSnapshot { effects: &bad_effect, ..snap }, "effect on empty slot");
        reject(SettledMainSnapshot { prizes: [&snap.prizes[0][1..], snap.prizes[1]], ..snap }, "multiset");
        let mut slots = *snap.board_slots;
        slots[9].root = None;
        slots[9].attached_energy = &[];
        reject(SettledMainSnapshot { board_slots: &slots, ..snap }, "missing active");
        let mut slots = *snap.board_slots;
        slots[0].damage = 60;
        reject(SettledMainSnapshot { board_slots: &slots, ..snap }, "damage >= hp");
        let wrong_stadium = Some((ITEM, 200, Seat::P0));
        reject(SettledMainSnapshot { stadium: wrong_stadium, ..snap }, "stadium kind");
    });
}

// --- Settled reconstruction against effective HP and definition-id bounds. ---

const HP_TOOL: CardDefId = CardDefId(3);
const STAGE2: CardDefId = CardDefId(4);
const HP_STADIUM: CardDefId = CardDefId(5);

/// `defs()` plus a +30 max-HP Tool, a 100-HP Stage 2 creature, and a Stadium
/// lowering Stage 2 max HP by 30 (generic synthetic archetypes).
fn hp_spec() -> MatchSpec {
    let mut d = defs();
    let base = d[CREATURE.0 as usize];
    let item = d[ITEM.0 as usize];
    d.push(CardDef {
        hand_bench_condition: None,
        id: HP_TOOL,
        species_id: 3,
        trainer_kind: Some(TrainerKind::Tool),
        trainer_effect: None,
        passive_when: None,
        second_passive: None,
        passive: PassiveEffect::MaxHpBonus { amount: 30 },
        ..item
    });
    d.push(CardDef { id: STAGE2, species_id: 4, stage: Some(Stage::Stage2), hp: 100, ..base });
    d.push(CardDef {
        hand_bench_condition: None,
        id: HP_STADIUM,
        species_id: 5,
        trainer_kind: Some(TrainerKind::Stadium),
        trainer_effect: None,
        passive_when: None,
        second_passive: None,
        passive: PassiveEffect::Stage2HpModifierStadium { delta: -30 },
        ..item
    });
    let deck: Vec<CardDefId> = [(CREATURE, 8), (STAGE2, 2), (ENERGY, 6), (HP_TOOL, 2), (HP_STADIUM, 2)]
        .iter()
        .flat_map(|&(d, n)| core::iter::repeat_n(d, n))
        .collect();
    MatchSpec::new(FORMAT, d, &deck, &deck).unwrap()
}

/// Settled world: P0 Active `CREATURE` carrying the HP Tool with `dmg0`; P1 Active
/// `STAGE2` with `dmg1`; optional HP Stadium owned by P1.
fn hp_settled(dmg0: u16, dmg1: u16, stadium: bool) -> Result<(), prizeline_core::InvariantError> {
    let spec = hp_spec();
    let tool = [card(HP_TOOL)];
    let mut slots = [SettledBoardSlot::default(); MAX_BOARD_SLOTS];
    slots[0] = SettledBoardSlot {
        root: Some(card(CREATURE)),
        attached_tools: &tool,
        damage: dmg0,
        turn_entered: 1,
        ..SettledBoardSlot::default()
    };
    slots[9] = SettledBoardSlot {
        root: Some(card(STAGE2)),
        damage: dmg1,
        turn_entered: 2,
        ..SettledBoardSlot::default()
    };
    let deck_of = |seat: usize| {
        let mut rest: Vec<(CardDefId, i32)> =
            (0..20).map(|i| card(spec.card_to_def[seat * 20 + i])).collect();
        let mut used = vec![if seat == 0 { CREATURE } else { STAGE2 }];
        if seat == 0 {
            used.push(HP_TOOL);
        }
        if seat == 1 && stadium {
            used.push(HP_STADIUM);
        }
        for u in used {
            let i = rest.iter().position(|r| r.0 == u).unwrap();
            rest.remove(i);
        }
        rest
    };
    let (d0, d1) = (deck_of(0), deck_of(1));
    let (p0, p1) = (&d0[..2], &d1[..2]);
    let snap = SettledMainSnapshot {
        run_seed: 3,
        episode_id: 0,
        turn: 3,
        first_seat: Seat::P0,
        active_seat: Seat::P0,
        flags: [0, 0],
        bench_limit: [3, 3],
        ability_group_used: [0, 0],
        effects: &[],
        stadium: stadium.then(|| (HP_STADIUM, 100 * i32::from(HP_STADIUM.0), Seat::P1)),
        stadium_partner: None,
        second_attack_only: false,
        board_slots: &slots,
        hand: [&[], &[]],
        discard: [&[], &[]],
        lost: [&[], &[]],
        deck: [&d0[2..], &d1[2..]],
        prizes: [p0, p1],
    };
    MatchState::from_settled_main_snapshot(&spec, &snap).map(|(st, _)| {
        assert_eq!(st.effective_hp(&spec, 0), 90);
        assert_eq!(st.effective_hp(&spec, 9), if stadium { 70 } else { 100 });
    })
}

#[test]
fn settled_boosted_creature_survives_on_effective_hp() {
    // 70 damage >= printed 60 HP, but < 90 effective HP with the Tool attached.
    hp_settled(70, 0, false).expect("boosted creature is alive");
    assert!(hp_settled(90, 0, false).is_err(), "damage reaching effective HP is a knockout");
}

#[test]
fn settled_stadium_reduced_hp_knockout_is_rejected() {
    // 80 damage < printed 100 HP, but >= 70 effective HP under the Stadium.
    hp_settled(0, 80, false).expect("alive without the Stadium");
    assert!(hp_settled(0, 80, true).is_err(), "knocked out under the HP-lowering Stadium");
    hp_settled(0, 60, true).expect("alive under the Stadium below 70 damage");
}

#[test]
fn settled_out_of_range_card_def_id_errors_without_panicking() {
    with_settled(5, |spec, snap| {
        let bogus = CardDefId(spec.card_defs.len() as u16 + 7);
        let reject = |s: SettledMainSnapshot<'_>, why: &str| {
            let r = std::panic::catch_unwind(core::panic::AssertUnwindSafe(|| {
                MatchState::from_settled_main_snapshot(spec, &s).is_err()
            }));
            assert_eq!(r.ok(), Some(true), "{why}: must return Err, never panic");
        };
        let mut slots = *snap.board_slots;
        slots[0].root = Some((bogus, 1));
        reject(SettledMainSnapshot { board_slots: &slots, ..snap }, "root");
        let evo = [(bogus, 1)];
        let mut slots = *snap.board_slots;
        slots[1].under_evolutions = &evo;
        reject(SettledMainSnapshot { board_slots: &slots, ..snap }, "evolution");
        let mut slots = *snap.board_slots;
        slots[9].attached_tools = &evo;
        reject(SettledMainSnapshot { board_slots: &slots, ..snap }, "tool");
        reject(SettledMainSnapshot { stadium: Some((bogus, 1, Seat::P0)), ..snap }, "stadium");
        let mut deck0 = snap.deck[0].to_vec();
        deck0[0] = (bogus, 1);
        reject(SettledMainSnapshot { deck: [&deck0, snap.deck[1]], ..snap }, "deck pile");
    });
}

/// Two roots with identical P0 information that differ only in the traversal
/// order of P0-concealed cards (opponent hand order, own deck order) must sample
/// identical worlds at a fixed nonce.
#[test]
fn permuted_hidden_sampling_is_canonical_over_concealed_order() {
    with_settled(11, |spec, snap| {
        let mut hand1 = snap.hand[1].to_vec();
        let (i, j) = (0, hand1.iter().position(|c| c.0 != hand1[0].0).unwrap());
        hand1.swap(i, j);
        let mut deck0 = snap.deck[0].to_vec();
        let k = deck0.iter().position(|c| c.0 != deck0[0].0).unwrap();
        deck0.swap(0, k);
        let swapped = SettledMainSnapshot { hand: [snap.hand[0], &hand1], deck: [&deck0, snap.deck[1]], ..snap };
        let (a, ext) = MatchState::from_settled_main_snapshot(spec, &snap).unwrap();
        let (b, _) = MatchState::from_settled_main_snapshot(spec, &swapped).unwrap();
        assert_eq!(a.player_view(spec, Seat::P0), b.player_view(spec, Seat::P0));
        assert_eq!(a.visible_card_refs(spec, Seat::P0, &ext), b.visible_card_refs(spec, Seat::P0, &ext));
        assert_ne!(a.canonical_hash(spec, false), b.canonical_hash(spec, false), "roots differ in hidden order");
        for nonce in 0..32u64 {
            let wa = a.clone_with_permuted_hidden(spec, Seat::P0, nonce);
            let wb = b.clone_with_permuted_hidden(spec, Seat::P0, nonce);
            wa.verify_invariants().unwrap();
            wb.verify_invariants().unwrap();
            assert_eq!(wa.canonical_hash(spec, true), wb.canonical_hash(spec, true), "nonce {nonce}");
            for seat in [Seat::P0, Seat::P1] {
                assert_eq!(wa.player_view(spec, seat), wb.player_view(spec, seat), "nonce {nonce}");
            }
        }
    });
}
