use super::*;

fn defs(s: &MatchState, sp: &MatchSpec, pile: usize) -> Vec<u16> {
    let mut result = Vec::new();
    let mut cur = s.piles[pile].head;
    while cur != NONE_U8 {
        result.push(sp.def_id_of(CardId(cur)).0);
        cur = s.cards[cur as usize].next;
    }
    result
}

fn zones(s: &MatchState, sp: &MatchSpec) -> Vec<Vec<u16>> {
    [
        deck_pile(A),
        prize_pile(A),
        hand_pile(A),
        reveal_pile(A),
        shuffle_buf_pile(A),
    ]
    .into_iter()
    .map(|p| defs(s, sp, p))
    .collect()
}

fn pair(sp: &MatchSpec, counter: u64) -> MatchState {
    let mut s = ready_main_state(sp, 3);
    for d in [5, 6, 3] {
        let card = take_from_deck(&mut s, sp, A, d);
        s.push_pile_front(
            deck_pile(A),
            card,
            Zone::Deck,
            if d == 3 { REVEAL_PUBLIC } else { 0 },
        );
        if d != 3 {
            s.cards[card.0 as usize].flags = 1 | crate::state::BOTTOM_GROUP_PUBLIC;
        }
    }
    s.replace_prizes_from_deck(A);
    s.header.rng_counter = counter;
    s.shuffle_pile(deck_pile(A), Zone::Deck, RngDomain::DeckShuffle);
    s.verify_invariants().unwrap();
    s
}

fn redeal(depth: usize, shuffled: bool, counter: u64, viewer: Seat) {
    let sp = expansion_spec(vec![]);
    let mut s = pair(&sp, counter);
    for _ in 1..depth {
        s.replace_prizes_from_deck(A);
        s.verify_invariants().unwrap();
    }
    if shuffled {
        s.shuffle_pile(deck_pile(A), Zone::Deck, RngDomain::DeckShuffle);
    }
    let root_view = s.player_view(&sp, viewer);
    let deck_len = s.piles[deck_pile(A)].len as usize;
    let mut positions = vec![0; deck_len];
    for nonce in 0..4096 {
        let w = s.clone_with_permuted_hidden(&sp, viewer, nonce);
        w.verify_invariants().unwrap();
        assert_eq!(
            w.player_view(&sp, viewer),
            root_view,
            "depth={depth} shuffled={shuffled} counter={counter} nonce={nonce} viewer={viewer:?}"
        );
        let deck = defs(&w, &sp, deck_pile(A));
        let prizes = defs(&w, &sp, prize_pile(A));
        let pos = deck.iter().position(|&d| d == 3);
        assert!(
            pos.is_some(),
            "known original prize 3 missing: depth={depth} shuffled={shuffled} counter={counter} nonce={nonce} viewer={viewer:?} deck={deck:?} prizes={prizes:?}"
        );
        let pos = pos.unwrap();
        positions[pos] += 1;
        if !shuffled {
            let start = deck_len - 2 * (depth - 1);
            assert!(
                (start..start + 2).contains(&pos),
                "old prize 3 must occupy offsets {start},{}: depth={depth} counter={counter} nonce={nonce} viewer={viewer:?} deck={deck:?}",
                start + 1
            );
        }
    }
    if shuffled {
        let p = 1.0 / deck_len as f64;
        let mean = 4096.0 * p;
        let limit = 6.0 * (mean * (1.0 - p)).sqrt();
        assert!(
            positions.iter().all(|&n| (n as f64 - mean).abs() <= limit),
            "depth={depth} counter={counter} viewer={viewer:?} counts={positions:?}"
        );
    }
}

fn redeals(d: usize, shuffled: bool) {
    for counter in [0, 1, 2, 3, 4, 5, 6, 7] {
        for viewer in [V, A] {
            redeal(d, shuffled, counter, viewer);
        }
    }
}
#[test]
fn second_deal() {
    redeals(2, false);
}
#[test]
fn third_deal() {
    redeals(3, false);
}
#[test]
fn fourth_deal() {
    redeals(4, false);
}
#[test]
fn second_shuffle() {
    redeals(2, true);
}
#[test]
fn third_shuffle() {
    redeals(3, true);
}
#[test]
fn fourth_shuffle() {
    redeals(4, true);
}

fn hand_case(n: u8, settled: bool, partial: bool) {
    let sp = expansion_spec(vec![
        Instr::Draw {
            seat: RelSeat::Actor,
            count: n,
        },
        Instr::ShuffleHandToBottomDeck {
            seat: RelSeat::Actor,
        },
    ]);
    let mut roots = audit14_pair(&sp, partial, false);
    for s in &mut roots {
        run_main_program(s, &sp);
        if settled {
            s.apply_chance(&sp, 0).unwrap();
        }
        s.verify_invariants().unwrap();
    }
    assert_eq!(
        roots[0].player_view(&sp, V),
        roots[1].player_view(&sp, V),
        "n={n},partial={partial},settled={settled}"
    );
    for nonce in 0..64 {
        let samples = roots.each_ref().map(|s| {
            let w = s.clone_with_permuted_hidden(&sp, V, nonce);
            w.verify_invariants().unwrap();
            assert_eq!(
                w.player_view(&sp, V),
                s.player_view(&sp, V),
                "sample changed view n={n},partial={partial},settled={settled},nonce={nonce}"
            );
            zones(&w, &sp)
        });
        assert_eq!(
            samples[0], samples[1],
            "n={n},partial={partial},settled={settled},nonce={nonce}"
        );
    }
}
#[test]
fn hand_pending() {
    for n in [1, 2, 3, 10] {
        for p in [false, true] {
            hand_case(n, false, p);
        }
    }
}
#[test]
fn hand_settled() {
    for n in [1, 2, 3, 10] {
        for p in [false, true] {
            hand_case(n, true, p);
        }
    }
}

#[test]
fn private_filtered_hand_picks_rejected_at_admission() {
    for op in [
        Instr::TopDeckPick {
            look: 5,
            min: 0,
            max: 3,
            filter: CardFilter::AnyCreature,
            rest_dest: TopDeckRest::Bottom,
            reveal_public: false,
            dest: PickDest::ActorHand,
        },
        Instr::BottomDeckPick {
            look: 5,
            min: 0,
            max: 3,
            filter: CardFilter::Tool,
            rest_dest: TopDeckRest::Bottom,
            reveal_public: false,
        },
        Instr::PickFromZone {
            zone_owner: RelSeat::Actor,
            src: PickZone::Deck,
            filter: CardFilter::BasicEnergy,
            min: 0,
            max: 1,
            distinct_elements: false,
            dest: PickDest::ActorHand,
            reveal_public: false,
        },
    ] {
        assert!(try_expansion_spec(vec![op]).is_err());
    }
}

#[test]
fn pair_search() {
    let sp = expansion_spec(vec![
        Instr::Draw {
            seat: RelSeat::Actor,
            count: 1,
        },
        audit14_pick(PickZone::Hand, PickDest::ActorTopDeckOrdered),
        Instr::SearchDeckPairToHand {
            first: CardFilter::Any,
            second: CardFilter::Any,
        },
    ]);
    for partial in [true, false] {
        for d in [1, 2, 4, 5] {
            let mut s = audit14_world(&sp, partial, false, d);
            run_main_program(&mut s, &sp);
            choose(&mut s, &sp, d);
            choose(&mut s, &sp, d);
            let view = s.player_view(&sp, A);
            assert_eq!(view.own_selected_search_card, Some(CardDefId(d)));
            assert_eq!(view.own_deck_known_top, [CardDefId(d)]);
            for nonce in 0..128 {
                let w = s.clone_with_permuted_hidden(&sp, A, nonce);
                w.verify_invariants().unwrap();
                assert_eq!(
                    view,
                    w.player_view(&sp, A),
                    "d={d} partial={partial} nonce={nonce}"
                );
            }
        }
    }
}

#[test]
fn singleton() {
    let sp = expansion_spec(vec![Instr::Draw {
        seat: RelSeat::Actor,
        count: 10,
    }]);
    for partial in [false, true] {
        let mut roots = audit14_pair(&sp, partial, true);
        for s in &mut roots {
            run_main_program(s, &sp);
            s.shuffle_pile(deck_pile(A), Zone::Deck, RngDomain::DeckShuffle);
        }
        audit14_equal(&sp, &roots);
        for nonce in 0..128 {
            let samples = roots.each_ref().map(|s| {
                let w = s.clone_with_permuted_hidden(&sp, V, nonce);
                w.verify_invariants().unwrap();
                assert_eq!(s.player_view(&sp, V), w.player_view(&sp, V));
                zones(&w, &sp)
            });
            assert_eq!(samples[0], samples[1], "partial={partial} nonce={nonce}");
        }
    }
}

fn redeal_equal(d: usize, shuf: bool) {
    let sp = expansion_spec(vec![]);
    let mut roots = [0, 4].map(|counter| pair(&sp, counter));
    for viewer in [A, V] {
        assert_eq!(
            roots[0].player_view(&sp, viewer),
            roots[1].player_view(&sp, viewer)
        );
    }
    for s in &mut roots {
        for _ in 1..d {
            s.replace_prizes_from_deck(A);
        }
        if shuf {
            s.shuffle_pile(deck_pile(A), Zone::Deck, RngDomain::DeckShuffle);
        }
        s.verify_invariants().unwrap();
    }
    for viewer in [V, A] {
        let a = roots[0].player_view(&sp, viewer);
        let b = roots[1].player_view(&sp, viewer);
        assert_eq!(a, b, "redeal depth={d} shuffle={shuf} viewer={viewer:?}");
        for nonce in 0..16 {
            let z = roots
                .each_ref()
                .map(|s| zones(&s.clone_with_permuted_hidden(&sp, viewer, nonce), &sp));
            assert_eq!(
                z[0], z[1],
                "depth={d} shuffle={shuf} viewer={viewer:?} nonce={nonce}"
            );
        }
    }
}
#[test]
fn equivalence_redeal2() {
    redeal_equal(2, false);
}
#[test]
fn equivalence_redeal3() {
    redeal_equal(3, false);
}
#[test]
fn equivalence_redeal4() {
    redeal_equal(4, false);
}
#[test]
fn equivalence_reshuffle2() {
    redeal_equal(2, true);
}
#[test]
fn equivalence_reshuffle3() {
    redeal_equal(3, true);
}
#[test]
fn equivalence_reshuffle4() {
    redeal_equal(4, true);
}

#[test]
fn hand_bottom_owner_support() {
    for count in [1, 2, 3, 4] {
        let sp = expansion_spec(vec![
            Instr::Draw {
                seat: RelSeat::Actor,
                count,
            },
            Instr::ShuffleHandToBottomDeck {
                seat: RelSeat::Actor,
            },
        ]);
        for partial in [false, true] {
            for d in [5, 4] {
                let mut s = audit14_world(&sp, partial, false, d);
                run_main_program(&mut s, &sp);
                let mut hand = defs(&s, &sp, shuffle_buf_pile(A));
                hand.sort_unstable();
                s.apply_chance(&sp, 0).unwrap();
                let check = |w: &MatchState, nonce| {
                    let deck = defs(w, &sp, deck_pile(A));
                    let mut suffix = deck[deck.len() - hand.len()..].to_vec();
                    suffix.sort_unstable();
                    assert_eq!(
                        suffix, hand,
                        "count={count} partial={partial} d={d} nonce={nonce} deck={deck:?}"
                    );
                };
                check(&s, 999);
                for nonce in 0..64 {
                    let w = s.clone_with_permuted_hidden(&sp, A, nonce);
                    w.verify_invariants().unwrap();
                    check(&w, nonce);
                }
            }
        }
    }
}

#[test]
fn r17_w1_shuffle_after_split_redeal_has_zero_leak() {
    let reveal_cond = Condition::HasZoneMatching {
        seat: RelSeat::Actor,
        zone: PickZone::Hand,
        filter: CardFilter::BasicEnergy,
        min: 1,
    };
    let proto = expansion_spec(vec![]);
    let sp = MatchSpec::with_programs(
        proto.format,
        proto.card_defs.clone(),
        vec![CompiledProgram::from_instrs(
            vec![reveal_cond],
            vec![
                Instr::PickFromZone {
                    zone_owner: RelSeat::Actor,
                    src: PickZone::Hand,
                    filter: CardFilter::BasicEnergy,
                    min: 1,
                    max: 1,
                    distinct_elements: false,
                    dest: PickDest::RevealInHand,
                    reveal_public: true,
                },
                Instr::ShuffleHandToBottomDeck { seat: RelSeat::Actor },
                Instr::Draw { seat: RelSeat::Actor, count: 8 },
                Instr::ReplacePrizesFromDeck,
                Instr::ShuffleDeck { seat: RelSeat::Actor },
                Instr::Halt,
            ],
        )],
        &proto.card_to_def[..usize::from(proto.format.deck_size_per_seat)],
        &proto.card_to_def[..usize::from(proto.format.deck_size_per_seat)],
    )
    .unwrap();
    let mut root = ready_main_state(&sp, 3);
    for d in [2, 5] {
        move_def_deck_to_hand(&mut root, &sp, A, CardDefId(d));
    }
    run_main_program(&mut root, &sp);
    root.apply_action(&sp, Action::ChooseCardDef { def_id: CardDefId(2) }).unwrap();
    let mut prior = None;
    for counter in [0, 1] {
        let mut s = root.snapshot();
        s.header.rng_counter = counter;
        assert_eq!(s.header.chance_kind, ChanceKind::ShuffleHandToBottom as u8);
        s.apply_chance(&sp, 0).unwrap();
        s.verify_invariants().unwrap();
        assert_eq!(s.header.chance_kind, ChanceKind::ShufflePrizesToBottom as u8);
        s.apply_chance(&sp, 0).unwrap();
        s.verify_invariants().unwrap();
        assert_eq!(s.header.chance_kind, ChanceKind::ShuffleDeck as u8);
        let before = s.player_view(&sp, V);
        s.apply_chance(&sp, 0).unwrap();
        s.verify_invariants().unwrap();
        let after = s.player_view(&sp, V);
        if let Some((first_before, first_after)) = &prior {
            assert_eq!(&before, first_before);
            assert_eq!(&after, first_after);
        } else {
            prior = Some((before, after));
        }
    }
}

#[test]
fn r17_w2_w3_unpreconditioned_mandatory_hand_reads_rejected_at_admission() {
    assert!(try_expansion_spec(vec![Instr::GuessHiddenStat]).is_err());
    let mandatory_reveal = Instr::PickFromZone {
        zone_owner: RelSeat::Actor,
        src: PickZone::Hand,
        filter: CardFilter::BasicEnergy,
        min: 1,
        max: 1,
        distinct_elements: false,
        dest: PickDest::RevealInHand,
        reveal_public: true,
    };
    assert!(try_expansion_spec(vec![mandatory_reveal]).is_err());
    // Double GuessHiddenStat or double mandatory RevealInHand also rejected even with precondition.
    let proto = expansion_spec(vec![]);
    let deck = &proto.card_to_def[..usize::from(proto.format.deck_size_per_seat)];
    assert!(MatchSpec::with_programs(
        proto.format,
        proto.card_defs.clone(),
        vec![CompiledProgram::from_instrs(
            vec![Condition::HasZoneMatching {
                seat: RelSeat::Actor,
                zone: PickZone::Hand,
                filter: CardFilter::AnyCreature,
                min: 1,
            }],
            vec![Instr::GuessHiddenStat, Instr::GuessHiddenStat, Instr::Halt],
        )],
        deck,
        deck,
    ).is_err());
    assert!(MatchSpec::with_programs(
        proto.format,
        proto.card_defs.clone(),
        vec![CompiledProgram::from_instrs(
            vec![Condition::HasZoneMatching {
                seat: RelSeat::Actor,
                zone: PickZone::Hand,
                filter: CardFilter::BasicEnergy,
                min: 1,
            }],
            vec![mandatory_reveal, mandatory_reveal, Instr::Halt],
        )],
        deck,
        deck,
    ).is_err());
}

#[test]
fn r17_w4_guess_couples_equal_public_hand_multisets() {
    let proto = expansion_spec(vec![]);
    let mut catalog = proto.card_defs.clone();
    catalog[1].species_id = catalog[0].species_id;
    let deck = &proto.card_to_def[..usize::from(proto.format.deck_size_per_seat)];
    let sp = MatchSpec::with_programs(
        proto.format,
        catalog,
        vec![
            CompiledProgram::from_instrs(
                vec![Condition::HasZoneMatching {
                    seat: RelSeat::Actor,
                    zone: PickZone::Hand,
                    filter: CardFilter::AnyCreature,
                    min: 2,
                }],
                vec![
                    Instr::PickFromZone {
                        zone_owner: RelSeat::Actor,
                        src: PickZone::Hand,
                        filter: CardFilter::AnyCreature,
                        min: 2,
                        max: 2,
                        distinct_elements: false,
                        dest: PickDest::RevealInHand,
                        reveal_public: true,
                    },
                    Instr::Halt,
                ],
            ),
            CompiledProgram::from_instrs(
                vec![Condition::HasZoneMatching {
                    seat: RelSeat::Actor,
                    zone: PickZone::Hand,
                    filter: CardFilter::AnyCreature,
                    min: 1,
                }],
                vec![
                    Instr::GuessHiddenStat,
                    Instr::DrawPerLastCount { per_card: 1 },
                    Instr::Halt,
                ],
            ),
        ],
        deck,
        deck,
    )
    .unwrap();
    let roots = [[0, 1], [1, 0]].map(|order| {
        let mut s = ready_main_state(&sp, 3);
        for d in order {
            move_def_deck_to_hand(&mut s, &sp, A, CardDefId(d));
        }
        run_main_program(&mut s, &sp);
        for d in [0, 1] {
            s.apply_action(&sp, Action::ChooseCardDef { def_id: CardDefId(d) }).unwrap();
        }
        s.start_vm_program(
            &sp,
            ProgramId(1),
            A,
            NONE_U8,
            NONE_U8,
            0,
            NONE_U8,
            crate::vm::VmContext::Main,
        );
        s.apply_action(&sp, Action::ChooseCardDef { def_id: CardDefId(0) }).unwrap();
        s.verify_invariants().unwrap();
        s
    });
    let observed = roots[0].player_view(&sp, V);
    assert_eq!(observed, roots[1].player_view(&sp, V));
    assert_eq!(observed.announced_species, Some(11));
    assert_eq!(observed.opp_revealed_hand, [CardDefId(0), CardDefId(1)]);
    for nonce in 0..32 {
        let revealed = roots.each_ref().map(|s| {
            let mut w = s.clone_with_permuted_hidden(&sp, V, nonce);
            w.verify_invariants().unwrap();
            assert_eq!(w.player_view(&sp, V), observed);
            w.apply_action(&sp, Action::GuessHp { hp: 200 }).unwrap();
            w.verify_invariants().unwrap();
            let view = w.player_view(&sp, V);
            (view.opp_hand_len, view.public_events)
        });
        assert_eq!(revealed[0], revealed[1], "nonce={nonce}");
    }
}

#[test]
fn r17_w2_w3_pc0_hand_precondition_preserved_under_opponent_sampling() {
    let proto = expansion_spec(vec![]);
    let mut catalog = proto.card_defs.clone();
    catalog[3].trainer_kind = Some(TrainerKind::Item);
    catalog[3].trainer_program = Some(ProgramId(0));
    let deck = &proto.card_to_def[..usize::from(proto.format.deck_size_per_seat)];
    for (prog, filter) in [
        (
            CompiledProgram::from_instrs(
                vec![Condition::HasZoneMatching {
                    seat: RelSeat::Actor,
                    zone: PickZone::Hand,
                    filter: CardFilter::AnyCreature,
                    min: 1,
                }],
                vec![Instr::GuessHiddenStat, Instr::Halt],
            ),
            CardFilter::AnyCreature,
        ),
        (
            CompiledProgram::from_instrs(
                vec![Condition::HasZoneMatching {
                    seat: RelSeat::Actor,
                    zone: PickZone::Hand,
                    filter: CardFilter::AnyCreature,
                    min: 1,
                }],
                vec![
                    Instr::PickFromZone {
                        zone_owner: RelSeat::Actor,
                        src: PickZone::Hand,
                        filter: CardFilter::AnyCreature,
                        min: 1,
                        max: 1,
                        distinct_elements: false,
                        dest: PickDest::RevealInHand,
                        reveal_public: true,
                    },
                    Instr::Halt,
                ],
            ),
            CardFilter::AnyCreature,
        ),
    ] {
        let sp = MatchSpec::with_programs(proto.format, catalog.clone(), vec![prog], deck, deck)
            .unwrap();
        let mut s = ready_main_state(&sp, 7);
        // Strip A's hand down to 1 trainer (def 3) + 1 creature (def 0) + 1 non-creature (def 2)
        // so opponent sampling would frequently swap out all creatures without conditioning.
        while let Some(c) = s.pop_pile_front(hand_pile(A)) {
            s.push_pile_back(deck_pile(A), c, Zone::Deck, 0);
        }
        move_def_deck_to_hand(&mut s, &sp, A, CardDefId(3));
        move_def_deck_to_hand(&mut s, &sp, A, CardDefId(0));
        move_def_deck_to_hand(&mut s, &sp, A, CardDefId(2));
        s.verify_invariants().unwrap();
        s.apply_action(&sp, Action::PlayTrainer { def_id: CardDefId(3) })
            .unwrap();
        assert_eq!(s.phase(), Phase::AwaitPrompt);
        assert_eq!(s.chooser(), A);
        let expected_view = s.player_view(&sp, V);
        for seed in 0..64u64 {
            let w = s.clone_with_permuted_hidden(&sp, V, seed);
            w.verify_invariants().unwrap();
            assert_eq!(w.player_view(&sp, V), expected_view);
            let legal = w.legal_actions(&sp);
            assert!(
                !legal.as_slice().contains(&Action::Done)
                    && legal.as_slice().iter().any(|a| matches!(a, Action::ChooseCardDef { def_id } if sp.def(*def_id).matches_in(&sp, filter, None))),
                "seed={seed} sampled empty matching hand -> legal={legal:?}"
            );
        }
    }
    // Programs that run another instruction before GuessHiddenStat / mandatory RevealInHand are rejected.
    assert!(
        MatchSpec::with_programs(
            proto.format,
            proto.card_defs.clone(),
            vec![CompiledProgram::from_instrs(
                vec![Condition::HasZoneMatching {
                    seat: RelSeat::Actor,
                    zone: PickZone::Hand,
                    filter: CardFilter::AnyCreature,
                    min: 1,
                }],
                vec![
                    Instr::Draw {
                        seat: RelSeat::Actor,
                        count: 1,
                    },
                    Instr::GuessHiddenStat,
                    Instr::Halt,
                ],
            )],
            deck,
            deck,
        )
        .is_err()
    );
}

#[test]
fn r17_v2_f1_f2_f3_constructive_hand_precondition_sampling() {
    // F1: GuessHiddenStat stage 2 preserves the item's HasZoneMatching(Hand, AnyCreature, 2) precondition.
    {
        let proto = expansion_spec(vec![]);
        let mut catalog = proto.card_defs.clone();
        catalog[3].trainer_kind = Some(TrainerKind::Item);
        catalog[3].trainer_program = Some(ProgramId(0));
        let deck = &proto.card_to_def[..usize::from(proto.format.deck_size_per_seat)];
        let sp = MatchSpec::with_programs(
            proto.format,
            catalog,
            vec![CompiledProgram::from_instrs(
                vec![Condition::HasZoneMatching {
                    seat: RelSeat::Actor,
                    zone: PickZone::Hand,
                    filter: CardFilter::AnyCreature,
                    min: 2,
                }],
                vec![Instr::GuessHiddenStat, Instr::Halt],
            )],
            deck,
            deck,
        )
        .unwrap();
        let mut s = ready_main_state(&sp, 3);
        while let Some(c) = s.pop_pile_front(hand_pile(A)) {
            s.push_pile_back(deck_pile(A), c, Zone::Deck, 0);
        }
        move_def_deck_to_hand(&mut s, &sp, A, CardDefId(3));
        move_def_deck_to_hand(&mut s, &sp, A, CardDefId(0));
        move_def_deck_to_hand(&mut s, &sp, A, CardDefId(1));
        move_def_deck_to_hand(&mut s, &sp, A, CardDefId(2));
        s.apply_action(&sp, Action::PlayTrainer { def_id: CardDefId(3) })
            .unwrap();
        s.apply_action(&sp, Action::ChooseCardDef { def_id: CardDefId(0) })
            .unwrap();
        assert_eq!(s.chooser(), V);
        let expected_view = s.player_view(&sp, V);
        for nonce in 0..64u64 {
            let w = s.clone_with_permuted_hidden(&sp, V, nonce);
            w.verify_invariants().unwrap();
            assert_eq!(w.player_view(&sp, V), expected_view);
            let mut creatures = 0usize;
            let mut cur = w.piles[hand_pile(A)].head;
            while cur != NONE_U8 {
                if sp.def_of(CardId(cur)).supertype == crate::Supertype::Creature {
                    creatures += 1;
                }
                cur = w.cards[cur as usize].next;
            }
            assert!(creatures >= 2, "nonce={nonce} dropped below 2 creatures: {creatures}");
        }
    }

    // F2: Optional VmConfirmTrigger preserves HasZoneMatching(Hand, AnyCreature, 1) across sampling.
    {
        let proto = expansion_spec(vec![]);
        let mut catalog = proto.card_defs.clone();
        catalog[0].trigger = Some(crate::bytecode::TriggerDef {
            kind: crate::TriggerKind::OnBenchFromHand,
            optional: true,
            named_group_bit: None,
            program: ProgramId(0),
        });
        let deck = &proto.card_to_def[..usize::from(proto.format.deck_size_per_seat)];
        let sp = MatchSpec::with_programs(
            proto.format,
            catalog,
            vec![CompiledProgram::from_instrs(
                vec![Condition::HasZoneMatching {
                    seat: RelSeat::Actor,
                    zone: PickZone::Hand,
                    filter: CardFilter::AnyCreature,
                    min: 1,
                }],
                vec![Instr::GuessHiddenStat, Instr::Halt],
            )],
            deck,
            deck,
        )
        .unwrap();
        let mut s = ready_main_state(&sp, 5);
        while let Some(c) = s.pop_pile_front(hand_pile(A)) {
            s.push_pile_back(deck_pile(A), c, Zone::Deck, 0);
        }
        move_def_deck_to_hand(&mut s, &sp, A, CardDefId(0));
        move_def_deck_to_hand(&mut s, &sp, A, CardDefId(1));
        move_def_deck_to_hand(&mut s, &sp, A, CardDefId(2));
        move_def_deck_to_hand(&mut s, &sp, A, CardDefId(4));
        s.apply_action(&sp, Action::PlayBasicToBench { def_id: CardDefId(0) })
            .unwrap();
        assert_eq!(s.prompt_kind(), PromptKind::VmConfirmTrigger);
        let expected_view = s.player_view(&sp, V);
        for nonce in 0..64u64 {
            let mut w = s.clone_with_permuted_hidden(&sp, V, nonce);
            w.verify_invariants().unwrap();
            assert_eq!(w.player_view(&sp, V), expected_view);
            w.apply_action(&sp, Action::ChooseCount { count: 1 }).unwrap();
            let legal = w.legal_actions(&sp);
            assert!(
                !legal.as_slice().contains(&Action::Done)
                    && legal.as_slice().iter().any(|a| matches!(a, Action::ChooseCardDef { .. })),
                "nonce={nonce} fell back to Done after accepting trigger: {legal:?}"
            );
        }
    }

    // F3: High-minimum guard (29 of 58 concealed cards, 1 / C(58,29) ~ 3e-17) samples in O(N).
    {
        let mut format = crate::spec::FormatConfig::STANDARD_2026_02;
        format.opening_hand_size = 30;
        let mut item = trainer_card(2, 13, TrainerKind::Item, None);
        item.trainer_program = Some(ProgramId(0));
        let catalog = vec![
            base_creature(0, 11, Stage::Basic, Element::Fire, 100),
            CardDef::basic_energy(CardDefId(1), 12, Element::Fire),
            item,
        ];
        // P0 deck: 30 creatures (0), 29 energies (1), 1 item (2); P1 deck: 60 creatures.
        let mut p0_deck = [CardDefId(1); 60];
        for slot in p0_deck.iter_mut().take(30) {
            *slot = CardDefId(0);
        }
        p0_deck[30] = CardDefId(2);
        let p1_deck = [CardDefId(0); 60];
        let sp = MatchSpec::with_programs(
            format,
            catalog,
            vec![CompiledProgram::from_instrs(
                vec![Condition::HasZoneMatching {
                    seat: RelSeat::Actor,
                    zone: PickZone::Hand,
                    filter: CardFilter::AnyCreature,
                    min: 29,
                }],
                vec![Instr::GuessHiddenStat, Instr::Halt],
            )],
            &p0_deck,
            &p1_deck,
        )
        .unwrap();
        let mut s = ready_main_state(&sp, 11);
        while let Some(c) = s.pop_pile_front(hand_pile(A)) {
            s.push_pile_back(deck_pile(A), c, Zone::Deck, 0);
        }
        // Put 1 item + all 29 remaining creatures in P0's hand (other 29 energies split across deck+prizes).
        move_def_deck_to_hand(&mut s, &sp, A, CardDefId(2));
        for _ in 0..29 {
            let mut found = None;
            let mut cur = s.piles[deck_pile(A)].head;
            while cur != NONE_U8 {
                if sp.def_id_of(CardId(cur)) == CardDefId(0) {
                    found = Some((deck_pile(A), CardId(cur)));
                    break;
                }
                cur = s.cards[cur as usize].next;
            }
            if found.is_none() {
                let mut cur = s.piles[prize_pile(A)].head;
                while cur != NONE_U8 {
                    if sp.def_id_of(CardId(cur)) == CardDefId(0) {
                        found = Some((prize_pile(A), CardId(cur)));
                        break;
                    }
                    cur = s.cards[cur as usize].next;
                }
            }
            let (pile, cid) = found.expect("remaining creature");
            s.remove_from_pile(pile, cid);
            s.push_pile_back(hand_pile(A), cid, Zone::Hand, REVEAL_P0);
        }
        // Top up prize pile back to 6 from deck so invariants hold.
        while s.piles[prize_pile(A)].len < 6 {
            let c = s.pop_pile_front(deck_pile(A)).unwrap();
            s.push_pile_back(prize_pile(A), c, Zone::Prizes, 0);
        }
        s.verify_invariants().unwrap();
        s.apply_action(&sp, Action::PlayTrainer { def_id: CardDefId(2) })
            .unwrap();
        assert_eq!(s.phase(), Phase::AwaitPrompt);
        let expected_view = s.player_view(&sp, V);
        for nonce in 0..16u64 {
            let w = s.clone_with_permuted_hidden(&sp, V, nonce);
            w.verify_invariants().unwrap();
            assert_eq!(w.player_view(&sp, V), expected_view);
            let mut creatures = 0usize;
            let mut cur = w.piles[hand_pile(A)].head;
            while cur != NONE_U8 {
                if sp.def_of(CardId(cur)).supertype == crate::Supertype::Creature {
                    creatures += 1;
                }
                cur = w.cards[cur as usize].next;
            }
            assert_eq!(creatures, 29, "nonce={nonce}");
        }
        // Also verify stage 2 (announced species) with min=29 completes instantly in O(N).
        s.apply_action(&sp, Action::ChooseCardDef { def_id: CardDefId(0) })
            .unwrap();
        assert_eq!(s.chooser(), V);
        let stage2_view = s.player_view(&sp, V);
        for nonce in 0..16u64 {
            let w = s.clone_with_permuted_hidden(&sp, V, nonce);
            w.verify_invariants().unwrap();
            assert_eq!(w.player_view(&sp, V), stage2_view);
        }
    }
}

#[test]
fn r17_property_fuzz_hand_preconditions_and_held_attach() {
    let proto = expansion_spec(vec![]);
    let deck = &proto.card_to_def[..usize::from(proto.format.deck_size_per_seat)];

    // 1. Filtered Actor Hand HasZoneMatching is rejected inside any_preconditions.
    {
        let mut p = CompiledProgram::from_instrs(
            vec![Condition::HasZoneMatching {
                seat: RelSeat::Actor,
                zone: PickZone::Hand,
                filter: CardFilter::AnyCreature,
                min: 1,
            }],
            vec![Instr::GuessHiddenStat, Instr::Halt],
        );
        p.any_preconditions.push(Condition::HasZoneMatching {
            seat: RelSeat::Actor,
            zone: PickZone::Hand,
            filter: CardFilter::BasicEnergy,
            min: 1,
        });
        assert!(MatchSpec::with_programs(proto.format, proto.card_defs.clone(), vec![p], deck, deck).is_err());
    }

    // 2. Private AttachToChosenActorSlots from Hand with min=2 (held_pos active at stage 2)
    //    preserves both the held Energy eligibility AND >= 1 remaining Energy in hand across
    //    randomized seeds and starred non-prize configurations.
    {
        let mut catalog = proto.card_defs.clone();
        catalog[3].trainer_kind = Some(TrainerKind::Item);
        catalog[3].trainer_program = Some(ProgramId(0));
        let sp = MatchSpec::with_programs(
            proto.format,
            catalog,
            vec![CompiledProgram::from_instrs(
                vec![Condition::HasZoneMatching {
                    seat: RelSeat::Actor,
                    zone: PickZone::Hand,
                    filter: CardFilter::BasicEnergy,
                    min: 2,
                }],
                vec![
                    Instr::PickFromZone {
                        zone_owner: RelSeat::Actor,
                        src: PickZone::Hand,
                        filter: CardFilter::BasicEnergy,
                        min: 2,
                        max: 2,
                        distinct_elements: false,
                        dest: PickDest::AttachToChosenActorSlots,
                        reveal_public: false,
                    },
                    Instr::Halt,
                ],
            )],
            deck,
            deck,
        )
        .unwrap();
        for deal_seed in 0..8u64 {
            let mut s = ready_main_state(&sp, (deal_seed as u16) + 3);
            while let Some(c) = s.pop_pile_front(hand_pile(A)) {
                s.push_pile_back(deck_pile(A), c, Zone::Deck, 0);
            }
            move_def_deck_to_hand(&mut s, &sp, A, CardDefId(3));
            // Ensure 2 Basic Energy (def 2) + 2 non-energy cards in hand.
            for def in [2, 2, 0, 1] {
                let mut found = None;
                for pile in [deck_pile(A), prize_pile(A)] {
                    let mut cur = s.piles[pile].head;
                    while cur != NONE_U8 {
                        if sp.def_id_of(CardId(cur)) == CardDefId(def) {
                            found = Some((pile, CardId(cur)));
                            break;
                        }
                        cur = s.cards[cur as usize].next;
                    }
                    if found.is_some() { break; }
                }
                if let Some((pile, cid)) = found {
                    s.remove_from_pile(pile, cid);
                    s.push_pile_back(hand_pile(A), cid, Zone::Hand, REVEAL_P0);
                }
            }
            while s.piles[prize_pile(A)].len < sp.format.prizes_per_seat {
                let c = s.pop_pile_front(deck_pile(A)).unwrap();
                s.push_pile_back(prize_pile(A), c, Zone::Prizes, 0);
            }
            // Star one deck card on odd seeds to exercise starred + held_pos + hand_need simultaneously.
            if deal_seed % 2 == 1 && s.piles[deck_pile(A)].head != NONE_U8 {
                let head = s.piles[deck_pile(A)].head as usize;
                s.cards[head].reveal_mask |= crate::state::REVEAL_KNOWN_NOT_PRIZE;
            }
            s.verify_invariants().unwrap();
            s.apply_action(&sp, Action::PlayTrainer { def_id: CardDefId(3) }).unwrap();
            s.apply_action(&sp, Action::ChooseCardDef { def_id: CardDefId(2) }).unwrap();
            assert_eq!(s.prompt_kind(), PromptKind::VmChooseSlot);
            let expected_view = s.player_view(&sp, V);
            for nonce in 0..32u64 {
                let mut w = s.clone_with_permuted_hidden(&sp, V, nonce);
                w.verify_invariants().unwrap();
                assert_eq!(w.player_view(&sp, V), expected_view);
                let held = CardId(w.piles[reveal_pile(A)].head);
                assert!(sp.def_of(held).matches_in(&sp, CardFilter::BasicEnergy, None));
                // Complete slot choice and verify a second BasicEnergy is still in hand!
                w.apply_action(&sp, Action::ChooseSlot { slot: 0 }).unwrap();
                let legal = w.legal_actions(&sp);
                assert!(
                    !legal.as_slice().contains(&Action::Done)
                        && legal.as_slice().contains(&Action::ChooseCardDef { def_id: CardDefId(2) }),
                    "deal={deal_seed} nonce={nonce} lost remaining hand Energy: {legal:?}"
                );
            }
        }
    }
}
