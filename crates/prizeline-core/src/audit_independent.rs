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
        assert!(
            !(prizes.contains(&5) && prizes.contains(&6)),
            "both group members prized at {depth} {counter} {nonce}"
        );
        let pos = pos.unwrap();
        positions[pos] += 1;
        if !shuffled {
            let start = deck_len - 2 * (depth - 1);
            assert!(
                (start..start + 2).contains(&pos)
                    && deck[start..start + 2].iter().any(|&d| d == 5 || d == 6),
                "old prizes must occupy offsets {start},{}: depth={depth} counter={counter} nonce={nonce} viewer={viewer:?} deck={deck:?}",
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
