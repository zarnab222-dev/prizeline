use super::*;
const A: Seat = Seat::P0;
const V: Seat = Seat::P1;
fn choose(s: &mut MatchState, spec: &MatchSpec, d: u16) {
    s.apply_action(
        spec,
        Action::ChooseCardDef {
            def_id: CardDefId(d),
        },
    )
    .unwrap();
}
// The same public unordered group straddles prize 1 and deck 0 in both worlds.
fn cross(spec: &MatchSpec, swap: bool, partial: bool) -> MatchState {
    let mut s = ready_main_state(spec, 3);
    let cards = [3, 2, 5].map(|d| take_from_deck(&mut s, spec, A, d));
    let order = if swap { [0, 2, 1] } else { [0, 1, 2] };
    for i in order.into_iter().rev() {
        s.push_pile_front(
            deck_pile(A),
            cards[i],
            Zone::Deck,
            if i == 0 { REVEAL_PUBLIC } else { 0 },
        );
        if i != 0 {
            s.cards[cards[i].0 as usize].flags = 1 | if !partial {
                crate::state::BOTTOM_GROUP_PUBLIC
            } else if i == 1 {
                crate::state::BOTTOM_GROUP_MEMBER_PUBLIC
            } else {
                0
            };
        }
    }
    s.replace_prizes_from_deck(A);
    s.verify_invariants().unwrap();
    s
}
#[test]
fn draw() {
    let sp = expansion_spec(vec![Instr::Draw {
        seat: RelSeat::Actor,
        count: 1,
    }]);
    let [mut a, mut b] = [false, true].map(|x| cross(&sp, x, false));
    assert_eq!(a.player_view(&sp, V), b.player_view(&sp, V));
    for s in [&mut a, &mut b] {
        run_main_program(s, &sp);
        s.verify_invariants().unwrap();
    }
    assert_eq!(
        a.player_view(&sp, V).opp_revealed_hand,
        b.player_view(&sp, V).opp_revealed_hand
    );
}
#[test]
fn pick() {
    let sp = expansion_spec(vec![Instr::TopDeckPick {
        look: 1,
        min: 1,
        max: 1,
        filter: CardFilter::Any,
        rest_dest: TopDeckRest::Bottom,
        reveal_public: false,
        dest: PickDest::ActorHand,
    }]);
    let [mut a, mut b] = [false, true].map(|x| cross(&sp, x, true));
    assert_eq!(a.player_view(&sp, V), b.player_view(&sp, V));
    for s in [&mut a, &mut b] {
        run_main_program(s, &sp);
        let id = sp.def_id_of(CardId(s.piles[reveal_pile(A)].head));
        choose(s, &sp, id.0);
        s.verify_invariants().unwrap();
    }
    assert_eq!(
        a.player_view(&sp, V).opp_revealed_hand,
        b.player_view(&sp, V).opp_revealed_hand
    );
}
#[test]
fn partial_decline() {
    let sp = expansion_spec(vec![Instr::BottomDeckPick {
        look: 2,
        min: 0,
        max: 1,
        filter: CardFilter::Any,
        rest_dest: TopDeckRest::Bottom,
        reveal_public: false,
    }]);
    let build = |swap| {
        let mut s = ready_main_state(&sp, 3);
        let cs = [5, 6].map(|d| take_from_deck(&mut s, &sp, A, d));
        for i in if swap { [0, 1] } else { [1, 0] } {
            s.push_pile_back(deck_pile(A), cs[i], Zone::Deck, 0);
            s.cards[cs[i].0 as usize].flags = 1 | if i == 0 {
                crate::state::BOTTOM_GROUP_MEMBER_PUBLIC
            } else {
                0
            };
        }
        s
    };
    let [mut a, mut b] = [false, true].map(build);
    assert_eq!(a.player_view(&sp, V), b.player_view(&sp, V));
    for s in [&mut a, &mut b] {
        run_main_program(s, &sp);
        s.apply_action(&sp, Action::Done).unwrap();
        s.verify_invariants().unwrap();
    }
    assert_eq!(
        a.player_view(&sp, V).opp_deck_known_bottom_groups,
        b.player_view(&sp, V).opp_deck_known_bottom_groups
    );
}
#[test]
fn attach_star() {
    let sp = expansion_spec(vec![Instr::AttachToDistinctTargets {
        src: PickZone::Deck,
        card_filter: CardFilter::BasicEnergy,
        board_filter: BoardFilter::Any,
        min_targets: 1,
        max_targets: 1,
        counters_on_attached: 0,
        poison_if_active: false,
        heal_amount: 0,
    }]);
    let make = |swap| {
        let mut s = ready_main_state(&sp, 3);
        let cs = [2, 2].map(|d| take_from_deck(&mut s, &sp, A, d));
        for i in if swap { [0, 1] } else { [1, 0] } {
            s.push_pile_front(
                deck_pile(A),
                cs[i],
                Zone::Deck,
                if i == 0 {
                    crate::state::REVEAL_KNOWN_NOT_PRIZE
                } else {
                    0
                },
            );
        }
        s
    };
    let [mut a, mut b] = [false, true].map(make);
    assert_eq!(a.player_view(&sp, V), b.player_view(&sp, V));
    for s in [&mut a, &mut b] {
        run_main_program(s, &sp);
        s.apply_action(&sp, Action::ChooseSlot { slot: 0 }).unwrap();
        choose(s, &sp, 2);
        s.apply_chance(&sp, 0).unwrap();
        s.verify_invariants().unwrap();
    }
    assert_eq!(a.player_view(&sp, V), b.player_view(&sp, V));
    for seed in 0..128 {
        let hits = [&a, &b].map(|s| {
            let w = s.clone_with_permuted_hidden(&sp, V, seed);
            w.find_first_in_pile_by_def(&sp, prize_pile(A), CardDefId(2))
                .is_some()
        });
        assert_eq!(hits[0], hits[1], "seed {seed}");
    }
}
#[test]
fn owner_duplicate() {
    let sp = expansion_spec(vec![Instr::DiscardTopDeck {
        seat: RelSeat::Actor,
        count: 1,
    }]);
    let build = |swap| {
        let mut s = ready_main_state(&sp, 3);
        let cs = [2, 2].map(|d| take_from_deck(&mut s, &sp, A, d));
        for i in if swap { [0, 1] } else { [1, 0] } {
            s.push_pile_front(
                deck_pile(A),
                cs[i],
                Zone::Deck,
                if i == 0 {
                    0
                } else {
                    crate::state::REVEAL_OWNER_GROUP_UNKNOWN
                },
            );
            s.cards[cs[i].0 as usize].flags = 1;
        }
        let top = take_from_deck(&mut s, &sp, A, 3);
        s.push_pile_front(deck_pile(A), top, Zone::Deck, REVEAL_PUBLIC);
        s.replace_prizes_from_deck(A);
        s
    };
    let [mut a, mut b] = [false, true].map(build);
    assert_eq!(a.player_view(&sp, A), b.player_view(&sp, A));
    for s in [&mut a, &mut b] {
        run_main_program(s, &sp);
        s.verify_invariants().unwrap();
    }
    assert_eq!(
        a.player_view(&sp, A).known_prize_groups,
        b.player_view(&sp, A).known_prize_groups
    );
}

fn partial_state(sp: &MatchSpec, d: u16, h: u16) -> MatchState {
    let mut s = ready_main_state(sp, 23);
    let hidden = take_from_deck(&mut s, sp, A, h);
    s.push_pile_front(deck_pile(A), hidden, Zone::Deck, 0);
    let known = take_from_deck(&mut s, sp, A, d);
    s.push_pile_front(deck_pile(A), known, Zone::Deck, REVEAL_PUBLIC);
    s
}
fn private_top(filter: CardFilter) -> Instr {
    Instr::TopDeckPick {
        look: 2,
        min: 1,
        max: 2,
        filter,
        rest_dest: TopDeckRest::Discard,
        reveal_public: false,
        dest: PickDest::ActorHand,
    }
}
#[test]
fn partial_filter() {
    assert!(try_expansion_spec(vec![private_top(CardFilter::AnyCreature)]).is_err());
}
#[test]
fn partial_star() {
    let sp = expansion_spec(vec![private_top(CardFilter::Any)]);
    let mut s = partial_state(&sp, 5, 6);
    let star = s
        .find_first_in_pile_by_def(&sp, deck_pile(A), CardDefId(4))
        .unwrap();
    s.cards[star.0 as usize].reveal_mask |= crate::state::REVEAL_KNOWN_NOT_PRIZE;
    run_main_program(&mut s, &sp);
    choose(&mut s, &sp, 5);
    s.verify_invariants().unwrap();
    for seed in 0..128 {
        let w = s.clone_with_permuted_hidden(&sp, V, seed);
        assert_ne!(
            w.cards[star.0 as usize].zone,
            Zone::Prizes as u8,
            "seed {seed}"
        );
    }
}
#[test]
fn deck_pick_bottom() {
    let sp = expansion_spec(vec![Instr::PickFromZone {
        zone_owner: RelSeat::Actor,
        src: PickZone::Deck,
        filter: CardFilter::Any,
        min: 1,
        max: 1,
        dest: PickDest::ActorDeck,
        reveal_public: false,
        distinct_elements: false,
    }]);
    let mut s = ready_main_state(&sp, 23);
    run_main_program(&mut s, &sp);
    choose(&mut s, &sp, 5);
    s.verify_invariants().unwrap();
    for seed in 0..32 {
        let w = s.clone_with_permuted_hidden(&sp, A, seed);
        let tail = sp.def_id_of(CardId(w.piles[deck_pile(A)].tail));
        assert_eq!(tail, CardDefId(5), "seed {seed}");
    }
}
#[test]
fn hand_down() {
    let sp = expansion_spec(vec![Instr::DiscardHandDownTo {
        seat: RelSeat::Actor,
        target_size: 1,
    }]);
    let build = |swap| {
        let mut s = ready_main_state(&sp, 3);
        let cs = [2, 2].map(|d| take_from_deck(&mut s, &sp, A, d));
        for i in if swap { [0, 1] } else { [1, 0] } {
            s.push_pile_back(
                hand_pile(A),
                cs[i],
                Zone::Hand,
                REVEAL_P0 | if i == 0 { reveal_bit_for(V) } else { 0 },
            );
        }
        s
    };
    let [mut a, mut b] = [false, true].map(build);
    assert_eq!(a.player_view(&sp, V), b.player_view(&sp, V));
    for s in [&mut a, &mut b] {
        run_main_program(s, &sp);
        choose(s, &sp, 2);
        s.verify_invariants().unwrap();
    }
    assert_eq!(
        a.player_view(&sp, V).opp_revealed_hand,
        b.player_view(&sp, V).opp_revealed_hand
    );
}
#[test]
fn pair_hold_existence() {
    let sp = expansion_spec(vec![Instr::SearchDeckPairToHand {
        first: CardFilter::Stadium,
        second: CardFilter::AnyEnergy,
    }]);
    let mut a = ready_main_state(&sp, 3);
    run_main_program(&mut a, &sp);
    let mut b = a.snapshot();
    a.apply_action(&sp, Action::Done).unwrap();
    choose(&mut b, &sp, 3);
    assert_eq!(a.player_view(&sp, V), b.player_view(&sp, V));
    let [wa, wb] = [a, b].map(|s| {
        let mut w = s.clone_with_permuted_hidden(&sp, V, 0);
        w.apply_action(&sp, Action::Done).unwrap();
        w.verify_invariants().unwrap();
        w
    });
    assert_eq!(
        wa.player_view(&sp, V).opp_revealed_hand,
        wb.player_view(&sp, V).opp_revealed_hand
    );
}
#[test]
fn pair_star() {
    let sp = expansion_spec(vec![Instr::SearchDeckPairToHand {
        first: CardFilter::BasicEnergy,
        second: CardFilter::AnyCreature,
    }]);
    let build = |swap| {
        let mut s = ready_main_state(&sp, 3);
        let cs = [2, 2].map(|d| take_from_deck(&mut s, &sp, A, d));
        let [h, d] = if swap { [0, 1] } else { [1, 0] };
        s.push_pile_back(
            hand_pile(A),
            cs[h],
            Zone::Hand,
            REVEAL_P0
                | if h == 0 {
                    crate::state::REVEAL_KNOWN_NOT_PRIZE
                } else {
                    0
                },
        );
        s.push_pile_back(
            deck_pile(A),
            cs[d],
            Zone::Deck,
            if d == 0 {
                crate::state::REVEAL_KNOWN_NOT_PRIZE
            } else {
                0
            },
        );
        s
    };
    let [mut a, mut b] = [false, true].map(build);
    assert_eq!(a.player_view(&sp, V), b.player_view(&sp, V));
    for s in [&mut a, &mut b] {
        run_main_program(s, &sp);
        choose(s, &sp, 2);
        s.apply_action(&sp, Action::Done).unwrap();
        s.apply_chance(&sp, 0).unwrap();
        s.verify_invariants().unwrap();
    }
    assert_eq!(a.player_view(&sp, V), b.player_view(&sp, V));
    for seed in 0..128 {
        let hits = [&a, &b].map(|s| {
            let w = s.clone_with_permuted_hidden(&sp, V, seed);
            w.find_first_in_pile_by_def(&sp, prize_pile(A), CardDefId(2))
                .is_some()
        });
        assert_eq!(hits[0], hits[1], "seed {seed}");
    }
}
#[test]
fn declined_search() {
    let sp = expansion_spec(vec![Instr::PickFromZone {
        zone_owner: RelSeat::Actor,
        src: PickZone::Deck,
        filter: CardFilter::Any,
        min: 0,
        max: 1,
        dest: PickDest::ActorHand,
        reveal_public: false,
        distinct_elements: false,
    }]);
    let mut s = cross(&sp, false, false);
    let before = s.player_view(&sp, V).known_prize_groups;
    run_main_program(&mut s, &sp);
    s.apply_action(&sp, Action::Done).unwrap();
    s.verify_invariants().unwrap();
    assert_eq!(s.player_view(&sp, V).known_prize_groups, before);
}


mod audit14 {
    use super::*;

    mod independent {
        include!("audit_independent.rs");
    }

    mod audit15 {
        use super::*;

        fn v15_bottom_hand(settle: bool) {
            let sp = expansion_spec(vec![
                Instr::Draw {
                    seat: RelSeat::Actor,
                    count: 1,
                },
                Instr::ShuffleHandToBottomDeck {
                    seat: RelSeat::Actor,
                },
            ]);
            let mut worlds = audit14_pair(&sp, false, false);
            for s in &mut worlds {
                run_main_program(s, &sp);
                assert_eq!(s.phase(), Phase::AwaitChance);
                if settle {
                    s.apply_chance(&sp, 0).unwrap();
                }
                s.verify_invariants().unwrap();
            }
            let views = worlds.map(|s| s.player_view(&sp, V));
            assert_eq!(views[0], views[1]);
        }
        #[test]
        fn v15_hand_shuffle_pending() {
            v15_bottom_hand(false);
        }
        #[test]
        fn v15_hand_shuffle_settled() {
            v15_bottom_hand(true);
        }

        fn v15_filter(bottom: bool) {
            let filter = CardFilter::AnyCreature;
            let op = if bottom {
                Instr::BottomDeckPick {
                    look: 4,
                    min: 0,
                    max: 2,
                    filter,
                    rest_dest: TopDeckRest::Bottom,
                    reveal_public: false,
                }
            } else {
                Instr::TopDeckPick {
                    look: 4,
                    min: 0,
                    max: 2,
                    filter,
                    rest_dest: TopDeckRest::Bottom,
                    reveal_public: false,
                    dest: PickDest::ActorHand,
                }
            };
            assert!(try_expansion_spec(vec![op]).is_err());
        }
        #[test]
        fn v15_filtered_top_pick() {
            v15_filter(false);
        }
        #[test]
        fn v15_filtered_bottom_pick() {
            v15_filter(true);
        }

        #[test]
        fn v15_owner_known_top() {
            let sp = expansion_spec(vec![
                Instr::Draw {
                    seat: RelSeat::Actor,
                    count: 1,
                },
                audit14_pick(PickZone::Hand, PickDest::ActorTopDeckOrdered),
            ]);
            let mut s = audit14_world(&sp, false, false, 4);
            run_main_program(&mut s, &sp);
            choose(&mut s, &sp, 4);
            s.verify_invariants().unwrap();
            assert_eq!(s.player_view(&sp, A).own_deck_known_top, [CardDefId(4)]);
            let w = s.clone_with_permuted_hidden(&sp, A, 0);
            w.verify_invariants().unwrap();
            assert_eq!(w.player_view(&sp, A).own_deck_known_top, [CardDefId(4)]);
        }

        #[test]
        fn v15_pair_search_with_known_top() {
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
            let mut s = audit14_world(&sp, false, false, 4);
            run_main_program(&mut s, &sp);
            choose(&mut s, &sp, 4);
            choose(&mut s, &sp, 4);
            assert!(s.deck_multiset_known(A));
            let view = s.player_view(&sp, A);
            assert_eq!(view.own_deck_known_top, [CardDefId(4)]);
            assert_eq!(view.own_selected_search_card, Some(CardDefId(4)));
            let sample = s.clone_with_permuted_hidden(&sp, A, 0);
            assert_eq!(
                view.own_deck_known_top,
                sample.player_view(&sp, A).own_deck_known_top
            );
        }

        fn v15_unique_pair_redeals(redeals: usize, shuffle_after: bool) {
            let sp = expansion_spec(vec![]);
            let mut s = ready_main_state(&sp, 3);
            for d in [5, 6, 3] {
                let card = take_from_deck(&mut s, &sp, A, d);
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
            s.shuffle_pile(deck_pile(A), Zone::Deck, RngDomain::DeckShuffle);
            for _ in 0..redeals {
                s.replace_prizes_from_deck(A);
            }
            if shuffle_after {
                s.shuffle_pile(deck_pile(A), Zone::Deck, RngDomain::DeckShuffle);
            }
            s.verify_invariants().unwrap();
            for viewer in [V, A] {
                let base = s.player_view(&sp, viewer);
                for seed in 0..64 {
                    let w = s.clone_with_permuted_hidden(&sp, viewer, seed);
                    w.verify_invariants().unwrap();
                    assert_eq!(w.player_view(&sp, viewer), base);
                }
            }
        }
        #[test]
        fn v15_second_deal_shuffled_pair() {
            v15_unique_pair_redeals(1, true);
        }
        #[test]
        fn v15_third_deal_pair() {
            v15_unique_pair_redeals(2, false);
        }

        #[test]
        fn v15_one_card_shuffle_two_roots() {
            let sp = expansion_spec(vec![Instr::Draw {
                seat: RelSeat::Actor,
                count: 10,
            }]);
            let mut roots = audit14_pair(&sp, false, true);
            for s in &mut roots {
                run_main_program(s, &sp);
                assert_eq!(s.piles[deck_pile(A)].len, 1);
            }
            audit14_equal(&sp, &roots);
            let draw = |s: &MatchState, seed| {
                let w = s.clone_with_permuted_hidden(&sp, V, seed);
                sp.def_id_of(CardId(w.piles[deck_pile(A)].head))
            };
            for nonce in 0..32 {
                assert_eq!(
                    draw(&roots[0], nonce),
                    draw(&roots[1], nonce),
                    "pre-shuffle nonce {nonce}"
                );
            }
            for s in &mut roots {
                s.shuffle_pile(deck_pile(A), Zone::Deck, RngDomain::DeckShuffle);
            }
            audit14_equal(&sp, &roots);
            for nonce in 0..32 {
                assert_eq!(
                    draw(&roots[0], nonce),
                    draw(&roots[1], nonce),
                    "post-shuffle nonce {nonce}"
                );
            }
        }
    }

    fn audit14_world(sp: &MatchSpec, partial: bool, bottom: bool, d: u16) -> MatchState {
        (0..512)
            .find_map(|counter| {
                let mut s = cross(sp, false, partial);
                s.header.rng_counter = counter;
                s.shuffle_pile(deck_pile(A), Zone::Deck, RngDomain::DeckShuffle);
                let deck = s.piles[deck_pile(A)];
                let id = CardId(if bottom { deck.tail } else { deck.head });
                (sp.def_id_of(id).0 == d).then_some(s)
            })
            .unwrap()
    }

    fn audit14_pick(src: PickZone, dest: PickDest) -> Instr {
        Instr::PickFromZone {
            zone_owner: RelSeat::Actor,
            src,
            min: 1,
            max: 1,
            filter: CardFilter::Any,
            dest,
            reveal_public: false,
            distinct_elements: false,
        }
    }

    fn audit14_look(bottom: bool, rest_dest: TopDeckRest) -> Instr {
        if bottom {
            Instr::BottomDeckPick {
                look: 1,
                min: 0,
                max: 1,
                filter: CardFilter::Any,
                rest_dest,
                reveal_public: false,
            }
        } else {
            Instr::TopDeckPick {
                look: 1,
                min: 0,
                max: 1,
                filter: CardFilter::Any,
                rest_dest,
                reveal_public: false,
                dest: PickDest::ActorHand,
            }
        }
    }

    fn audit14_pair(sp: &MatchSpec, partial: bool, bottom: bool) -> [MatchState; 2] {
        let roots = [5, 4].map(|d| audit14_world(sp, partial, bottom, d));
        assert_eq!(roots[0].player_view(sp, V), roots[1].player_view(sp, V));
        roots
    }

    fn audit14_equal(sp: &MatchSpec, states: &[MatchState; 2]) {
        for s in states {
            s.verify_invariants().unwrap();
        }
        let [a, b] = states.each_ref().map(|s| s.player_view(sp, V));
        assert_eq!(a, b);
    }

    fn audit14_support(partial: bool, bottom: bool, look: bool) {
        let op = if look {
            audit14_look(bottom, TopDeckRest::Bottom)
        } else {
            Instr::Draw {
                seat: RelSeat::Actor,
                count: 1,
            }
        };
        let sp = expansion_spec(vec![op]);
        let mut states = audit14_pair(&sp, partial, bottom);
        for s in &mut states {
            run_main_program(s, &sp);
        }
        audit14_equal(&sp, &states);
        let pile = if look { reveal_pile(A) } else { hand_pile(A) };
        for (i, s) in states.iter().enumerate() {
            let mut seen = std::collections::BTreeSet::new();
            for seed in 0..256 {
                let w = s.clone_with_permuted_hidden(&sp, V, seed);
                w.verify_invariants().unwrap();
                seen.insert(sp.def_id_of(CardId(w.piles[pile].head)).0);
            }
            assert!(
                seen.contains(&4) && seen.contains(&5),
                "world {i}: {seen:?}"
            );
        }
    }
    #[test]
    fn audit14_draw_support() {
        audit14_support(false, false, false);
    }
    #[test]
    fn audit14_top_support() {
        audit14_support(false, false, true);
    }
    #[test]
    fn audit14_bottom_support() {
        audit14_support(false, true, true);
    }
    #[test]
    fn audit14_partial_draw_support() {
        audit14_support(true, false, false);
    }
    #[test]
    fn audit14_partial_look_support() {
        audit14_support(true, true, true);
    }

    #[test]
    fn audit14_split_view() {
        let sp = expansion_spec(vec![Instr::TopDeckSplit { look: 1 }]);
        let mut states = audit14_pair(&sp, false, false);
        for s in &mut states {
            run_main_program(s, &sp);
        }
        audit14_equal(&sp, &states);
    }
    fn audit14_return(dest: PickDest, shuffle: bool) {
        let mut ops = vec![
            Instr::Draw {
                seat: RelSeat::Actor,
                count: 1,
            },
            audit14_pick(PickZone::Hand, dest),
        ];
        if shuffle {
            ops.push(Instr::ShuffleDeck {
                seat: RelSeat::Actor,
            });
        }
        let sp = expansion_spec(ops);
        let mut states = audit14_pair(&sp, false, false);
        for (i, s) in states.iter_mut().enumerate() {
            run_main_program(s, &sp);
            choose(s, &sp, [5, 4][i]);
            if shuffle {
                s.apply_chance(&sp, 0).unwrap();
            }
        }
        audit14_equal(&sp, &states);
    }
    #[test]
    fn audit14_return_top() {
        audit14_return(PickDest::ActorTopDeckOrdered, false);
    }
    #[test]
    fn audit14_return_bottom() {
        audit14_return(PickDest::ActorDeck, false);
    }
    #[test]
    fn audit14_return_shuffle() {
        audit14_return(PickDest::ActorDeck, true);
    }

    fn audit14_finish_look(bottom: bool, rest: TopDeckRest, accept: bool) {
        let sp = expansion_spec(vec![audit14_look(bottom, rest)]);
        let mut states = audit14_pair(&sp, false, bottom);
        for (i, s) in states.iter_mut().enumerate() {
            run_main_program(s, &sp);
            if accept {
                choose(s, &sp, [5, 4][i]);
            } else {
                s.apply_action(&sp, Action::Done).unwrap();
            }
            if s.phase() == Phase::AwaitChance {
                s.apply_chance(&sp, 0).unwrap();
            }
        }
        audit14_equal(&sp, &states);
    }
    #[test]
    fn audit14_top_accept() {
        audit14_finish_look(false, TopDeckRest::Bottom, true);
    }
    #[test]
    fn audit14_bottom_decline() {
        audit14_finish_look(true, TopDeckRest::Bottom, false);
    }
    #[test]
    fn audit14_top_reshuffle() {
        audit14_finish_look(false, TopDeckRest::ShuffleIntoDeck, false);
    }
    #[test]
    fn audit14_bottom_shuffle_to_bottom() {
        audit14_finish_look(true, TopDeckRest::ShuffleToBottom, false);
    }

    #[test]
    fn audit14_sole_hand_public() {
        let sp = expansion_spec(vec![
            Instr::Draw {
                seat: RelSeat::Actor,
                count: 1,
            },
            audit14_pick(PickZone::Hand, PickDest::ActorDiscard),
        ]);
        let mut s = audit14_world(&sp, false, false, 5);
        run_main_program(&mut s, &sp);
        choose(&mut s, &sp, 5);
        assert_eq!(sp.def_id_of(CardId(s.piles[discard_pile(A)].tail)).0, 5);
        s.verify_invariants().unwrap();
        assert_opp_noninterference(&s, &sp, V);
    }
    #[test]
    fn audit14_sole_reveal_public() {
        let sp = expansion_spec(vec![audit14_look(false, TopDeckRest::Discard)]);
        let mut s = audit14_world(&sp, false, false, 5);
        run_main_program(&mut s, &sp);
        s.apply_action(&sp, Action::Done).unwrap();
        assert_eq!(sp.def_id_of(CardId(s.piles[discard_pile(A)].tail)).0, 5);
        s.verify_invariants().unwrap();
        assert_opp_noninterference(&s, &sp, V);
    }
    fn audit14_search(partial: bool) {
        let sp = expansion_spec(vec![audit14_pick(PickZone::Deck, PickDest::ActorHand)]);
        let base = audit14_world(&sp, partial, false, 5);
        let mut states = [base.snapshot(), base];
        for (i, s) in states.iter_mut().enumerate() {
            run_main_program(s, &sp);
            choose(s, &sp, [5, 4][i]);
            if s.phase() == Phase::AwaitChance {
                s.apply_chance(&sp, 0).unwrap();
            }
        }
        audit14_equal(&sp, &states);
    }
    #[test]
    fn audit14_full_search() {
        audit14_search(false);
    }
    #[test]
    fn audit14_partial_search() {
        audit14_search(true);
    }
    fn audit14_redeal(partial: bool) {
        let sp = expansion_spec(vec![]);
        let states = audit14_landing(&sp, partial);
        audit14_equal(&sp, &states);
        let states = states.map(|mut s| {
            s.replace_prizes_from_deck(A);
            s
        });
        audit14_equal(&sp, &states);
        for (i, s) in states.iter().enumerate() {
            for seed in 0..128 {
                let w = s.clone_with_permuted_hidden(&sp, V, seed);
                w.verify_invariants().unwrap();
                assert_eq!(
                    s.player_view(&sp, V),
                    w.player_view(&sp, V),
                    "world {i}, seed {seed}"
                );
                let tail = w.piles[deck_pile(A)].tail;
                let bot = [tail, w.cards[tail as usize].prev].map(|id| sp.def_id_of(CardId(id)).0);
                assert!(bot.contains(&3), "world {i}, seed {seed}: {bot:?}");
            }
        }
    }
    #[test]
    fn audit14_full_redeal() {
        audit14_redeal(false);
    }
    #[test]
    fn audit14_partial_redeal() {
        audit14_redeal(true);
    }

    fn audit14_deal_after_draw(partial: bool) {
        let sp = expansion_spec(vec![Instr::Draw {
            seat: RelSeat::Actor,
            count: 1,
        }]);
        let mut states = audit14_pair(&sp, partial, false);
        for s in &mut states {
            run_main_program(s, &sp);
            s.replace_prizes_from_deck(A);
        }
        audit14_equal(&sp, &states);
        for s in &states {
            for seed in 0..128 {
                let w = s.clone_with_permuted_hidden(&sp, V, seed);
                assert_eq!(w.player_view(&sp, V), s.player_view(&sp, V), "seed {seed}");
            }
        }
    }
    #[test]
    fn audit14_partial_draw_redeal() {
        audit14_deal_after_draw(true);
    }
    #[test]
    fn audit14_full_draw_redeal() {
        audit14_deal_after_draw(false);
    }
    #[test]
    fn audit14_play_tool() {
        let sp = expansion_spec(vec![Instr::Draw {
            seat: RelSeat::Actor,
            count: 1,
        }]);
        let mut s = audit14_world(&sp, false, false, 5);
        run_main_program(&mut s, &sp);
        s.apply_action(
            &sp,
            Action::AttachTool {
                def_id: CardDefId(5),
                slot: 0,
            },
        )
        .unwrap();
        s.verify_invariants().unwrap();
        assert_opp_noninterference(&s, &sp, V);
    }
    #[test]
    fn audit14_temporary_hand() {
        let sp = expansion_spec(vec![Instr::Draw {
            seat: RelSeat::Actor,
            count: 1,
        }]);
        for partial in [false, true] {
            for d in [4, 5] {
                let mut s = audit14_world(&sp, partial, false, d);
                run_main_program(&mut s, &sp);
                let original = s.player_view(&sp, V);
                let hand = s.piles[hand_pile(A)].head as usize;
                assert_eq!(s.cards[hand].reveal_mask & REVEAL_TEMPORARY, 0);
                s.set_opp_hand_public_reveal(V, true);
                assert_eq!(s.player_view(&sp, V).opp_revealed_hand, [CardDefId(d)]);
                for seed in 0..8 {
                    let w = s.clone_with_permuted_hidden(&sp, V, seed);
                    assert_eq!(
                        w.player_view(&sp, V),
                        s.player_view(&sp, V),
                        "open {d}, seed {seed}"
                    );
                }
                s.set_opp_hand_public_reveal(V, false);
                assert_eq!(s.player_view(&sp, V), original);
            }
        }
    }

    fn audit14_after_second_shuffle(partial: bool) {
        let sp = expansion_spec(vec![]);
        let mut states = audit14_landing(&sp, partial);
        audit14_equal(&sp, &states);
        for s in &mut states {
            s.replace_prizes_from_deck(A);
        }
        audit14_equal(&sp, &states);
        for s in &mut states {
            s.shuffle_pile(deck_pile(A), Zone::Deck, RngDomain::DeckShuffle);
        }
        audit14_equal(&sp, &states);
        for s in &states {
            for seed in 0..128 {
                let w = s.clone_with_permuted_hidden(&sp, V, seed);
                // The original public prize in slot 0 (unique 3) was put on the
                // bottom in the second deal. Its subsequent deck shuffle cannot prize it.
                assert!(
                    w.find_first_in_pile_by_def(&sp, prize_pile(A), CardDefId(3))
                        .is_none(),
                    "seed {seed} returned old prize 3 to the prizes"
                );
            }
        }
    }
    #[test]
    fn audit14_after_second_shuffle_full() {
        audit14_after_second_shuffle(false);
    }
    #[test]
    fn audit14_after_second_shuffle_partial() {
        audit14_after_second_shuffle(true);
    }

    fn audit14_invariance(partial: bool, bottom: bool, look: bool, d: u16) {
        let op = if look {
            audit14_look(bottom, TopDeckRest::Bottom)
        } else {
            Instr::Draw {
                seat: RelSeat::Actor,
                count: 1,
            }
        };
        let sp = expansion_spec(vec![op]);
        let mut s = audit14_world(&sp, partial, bottom, d);
        run_main_program(&mut s, &sp);
        for seed in 0..128 {
            let w = s.clone_with_permuted_hidden(&sp, V, seed);
            assert_eq!(
                s.player_view(&sp, V),
                w.player_view(&sp, V),
                "seed {seed}, private card {d}"
            );
        }
    }
    #[test]
    fn audit14_partial_draw_invariance() {
        audit14_invariance(true, false, false, 4);
    }
    #[test]
    fn audit14_partial_top_invariance() {
        audit14_invariance(true, false, true, 4);
    }
    #[test]
    fn audit14_partial_bottom_invariance() {
        audit14_invariance(true, true, true, 4);
    }
    #[test]
    fn audit14_full_draw_invariance() {
        audit14_invariance(false, false, false, 5);
    }
    #[test]
    fn audit14_partial_search_invariance() {
        let sp = expansion_spec(vec![audit14_pick(PickZone::Deck, PickDest::ActorHand)]);
        let mut s = audit14_world(&sp, true, false, 5);
        run_main_program(&mut s, &sp);
        for seed in 0..128 {
            let w = s.clone_with_permuted_hidden(&sp, V, seed);
            assert_eq!(
                s.player_view(&sp, V),
                w.player_view(&sp, V),
                "search prompt, seed {seed}"
            );
        }
        choose(&mut s, &sp, 4);
        if s.phase() == Phase::AwaitChance {
            s.apply_chance(&sp, 0).unwrap();
        }
        for seed in 0..128 {
            let w = s.clone_with_permuted_hidden(&sp, V, seed);
            assert_eq!(
                s.player_view(&sp, V),
                w.player_view(&sp, V),
                "search settled, seed {seed}"
            );
        }
    }

    #[test]
    fn audit14_redeal_owner() {
        let sp = expansion_spec(vec![]);
        for partial in [false, true] {
            let mut states = [5, 4].map(|d| audit14_world(&sp, partial, false, d));
            assert_eq!(states[0].player_view(&sp, A), states[1].player_view(&sp, A));
            for s in &mut states {
                s.replace_prizes_from_deck(A);
            }
            assert_eq!(states[0].player_view(&sp, A), states[1].player_view(&sp, A));
            for s in &states {
                for seed in 0..128 {
                    let w = s.clone_with_permuted_hidden(&sp, A, seed);
                    assert_eq!(
                        s.player_view(&sp, A),
                        w.player_view(&sp, A),
                        "partial {partial}, seed {seed}"
                    );
                }
            }
        }
    }
    #[test]
    fn audit14_partial_before_draw() {
        let sp = expansion_spec(vec![]);
        let s = audit14_world(&sp, true, false, 4);
        let w = s.clone_with_permuted_hidden(&sp, V, 0);
        assert_eq!(s.player_view(&sp, V), w.player_view(&sp, V));
    }

    #[test]
    fn audit14_prior_prize_unreachable() {
        let sp = expansion_spec(vec![]);
        for counter in 0..8 {
            let mut s = cross(&sp, false, false);
            s.header.rng_counter = counter;
            s.shuffle_pile(deck_pile(A), Zone::Deck, RngDomain::DeckShuffle);
            s.replace_prizes_from_deck(A);
            s.shuffle_pile(deck_pile(A), Zone::Deck, RngDomain::DeckShuffle);
            for seed in 0..128 {
                let w = s.clone_with_permuted_hidden(&sp, V, seed);
                assert!(
                    w.find_first_in_pile_by_def(&sp, prize_pile(A), CardDefId(3))
                        .is_none(),
                    "shuffle counter {counter}, seed {seed}: resampler moved the unique old prize 3 into prizes"
                );
            }
        }
    }
    fn audit14_landing(sp: &MatchSpec, partial: bool) -> [MatchState; 2] {
        [true, false].map(|into_prizes| {
            (0..512)
                .find_map(|counter| {
                    let mut s = cross(sp, false, partial);
                    s.header.rng_counter = counter;
                    s.shuffle_pile(deck_pile(A), Zone::Deck, RngDomain::DeckShuffle);
                    let first = s.piles[deck_pile(A)].head;
                    let second = s.cards[first as usize].next;
                    let hits = [first, second]
                        .iter()
                        .any(|&id| sp.def_id_of(CardId(id)).0 == 5);
                    (hits == into_prizes).then_some(s)
                })
                .unwrap()
        })
    }
}

#[test]
fn v12_pair_stage_one() {
    let sp = expansion_spec(vec![Instr::SearchDeckPairToHand {
        first: CardFilter::Any,
        second: CardFilter::Any,
    }]);
    let mut s = ready_main_state(&sp, 3);
    run_main_program(&mut s, &sp);
    assert!(s.player_view(&sp, A).own_selected_search_card.is_none());
    for seed in 0..16 {
        let w = s.clone_with_permuted_hidden(&sp, V, seed);
        assert!(
            w.player_view(&sp, A).own_selected_search_card.is_none(),
            "stage 1 seed {seed} selected {:?}",
            w.player_view(&sp, A).own_selected_search_card
        );
    }
}

#[test]
fn v12_partial_filter_star() {
    assert!(try_expansion_spec(vec![private_top(CardFilter::Stadium)]).is_err());
}

#[test]
fn v12_private_draw_owner_duplicate() {
    let sp = expansion_spec(vec![Instr::Draw {
        seat: RelSeat::Actor,
        count: 1,
    }]);
    let mut states = [false, true].map(|swap| {
        let mut s = ready_main_state(&sp, 3);
        let cs = [2, 2].map(|d| take_from_deck(&mut s, &sp, A, d));
        for i in if swap { [0, 1] } else { [1, 0] } {
            s.push_pile_front(
                deck_pile(A),
                cs[i],
                Zone::Deck,
                if i == 0 {
                    0
                } else {
                    crate::state::REVEAL_OWNER_GROUP_UNKNOWN
                },
            );
            s.cards[cs[i].0 as usize].flags = 1;
        }
        let top = take_from_deck(&mut s, &sp, A, 3);
        s.push_pile_front(deck_pile(A), top, Zone::Deck, REVEAL_PUBLIC);
        s.replace_prizes_from_deck(A);
        s
    });
    assert_eq!(states[0].player_view(&sp, A), states[1].player_view(&sp, A));
    for s in &mut states {
        run_main_program(s, &sp);
        s.verify_invariants().unwrap();
    }
    let obs = states.map(|s| s.player_view(&sp, A));
    assert_eq!(obs[0].own_hand, obs[1].own_hand);
    assert_eq!(obs[0].known_prize_groups, obs[1].known_prize_groups);
}

#[test]
fn v12_partial_prechoice_order() {
    let sp = expansion_spec(vec![Instr::BottomDeckPick {
        look: 2,
        min: 0,
        max: 1,
        filter: CardFilter::Any,
        rest_dest: TopDeckRest::Bottom,
        reveal_public: false,
    }]);
    let mut states = [false, true].map(|swap| {
        let mut s = ready_main_state(&sp, 3);
        let cs = [5, 6].map(|d| take_from_deck(&mut s, &sp, A, d));
        for i in if swap { [0, 1] } else { [1, 0] } {
            s.push_pile_back(deck_pile(A), cs[i], Zone::Deck, 0);
            s.cards[cs[i].0 as usize].flags = 1 | if i == 0 {
                crate::state::BOTTOM_GROUP_MEMBER_PUBLIC
            } else {
                0
            };
        }
        s
    });
    assert_eq!(states[0].player_view(&sp, V), states[1].player_view(&sp, V));
    for s in &mut states {
        run_main_program(s, &sp);
        s.verify_invariants().unwrap();
    }
    assert_eq!(states[0].player_view(&sp, V), states[1].player_view(&sp, V));
    let counts = states.map(|s| {
        (0..128)
            .filter(|&seed| {
                let w = s.clone_with_permuted_hidden(&sp, V, seed);
                sp.def_id_of(CardId(w.piles[reveal_pile(A)].head)).0 == 5
            })
            .count()
    });
    assert_eq!(counts[0], counts[1], "{counts:?}");
}

#[test]
fn v12_merge_independent_groups_on_decline() {
    let sp = expansion_spec(vec![Instr::BottomDeckPick {
        look: 3,
        min: 0,
        max: 1,
        filter: CardFilter::Any,
        rest_dest: TopDeckRest::Bottom,
        reveal_public: false,
    }]);
    let mut s = ready_main_state(&sp, 3);
    for (id, f, m) in [
        (3, 0, REVEAL_PUBLIC),
        (5, 1 | crate::state::BOTTOM_GROUP_MEMBER_PUBLIC, 0),
        (6, 1, 0),
    ] {
        let c = take_from_deck(&mut s, &sp, A, id);
        s.push_pile_back(deck_pile(A), c, Zone::Deck, m);
        s.cards[c.0 as usize].flags = f;
    }
    let before = s.player_view(&sp, V).opp_deck_known_bottom_groups;
    run_main_program(&mut s, &sp);
    s.apply_action(&sp, Action::Done).unwrap();
    let after = s.player_view(&sp, V).opp_deck_known_bottom_groups;
    assert_eq!(before, after);
}

#[test]
fn v12_owner_search_partial_mixed() {
    let sp = expansion_spec(vec![Instr::PickFromZone {
        zone_owner: RelSeat::Actor,
        src: PickZone::Deck,
        filter: CardFilter::Any,
        min: 0,
        max: 1,
        dest: PickDest::ActorHand,
        reveal_public: false,
        distinct_elements: false,
    }]);
    // Opposite assignments of named vs unnamed member of the same def; deck/prize defs unchanged.
    let mut states = [false, true].map(|swap| {
        let mut s = ready_main_state(&sp, 3);
        let cs = [2, 2].map(|d| take_from_deck(&mut s, &sp, A, d));
        for i in if swap { [0, 1] } else { [1, 0] } {
            s.push_pile_front(
                deck_pile(A),
                cs[i],
                Zone::Deck,
                if i == 0 {
                    0
                } else {
                    crate::state::REVEAL_OWNER_GROUP_UNKNOWN
                },
            );
            s.cards[cs[i].0 as usize].flags = 1;
        }
        let other = take_from_deck(&mut s, &sp, A, 3);
        s.push_pile_front(deck_pile(A), other, Zone::Deck, 0);
        s.replace_prizes_from_deck(A);
        s
    });
    assert_eq!(states[0].player_view(&sp, A), states[1].player_view(&sp, A));
    for s in &mut states {
        run_main_program(s, &sp);
        s.apply_action(&sp, Action::Done).unwrap();
        s.verify_invariants().unwrap();
        assert!(s.deck_multiset_known(A));
    }
    assert_eq!(states[0].player_view(&sp, A), states[1].player_view(&sp, A));
    let counts = states.map(|s| {
        (0..128)
            .filter(|&seed| {
                let w = s.clone_with_permuted_hidden(&sp, A, seed);
                sp.def_id_of(CardId(w.piles[prize_pile(A)].tail)).0 == 2
            })
            .count()
    });
    assert_eq!(counts[0], counts[1], "{counts:?}");
}

#[test]
fn v12_attach_mixed_duplicate() {
    let sp = expansion_spec(vec![Instr::AttachToDistinctTargets {
        src: PickZone::Deck,
        card_filter: CardFilter::BasicEnergy,
        board_filter: BoardFilter::Any,
        min_targets: 1,
        max_targets: 1,
        counters_on_attached: 0,
        poison_if_active: false,
        heal_amount: 0,
    }]);
    let mut states = [false, true].map(|swap| cross(&sp, swap, false));
    assert_eq!(states[0].player_view(&sp, V), states[1].player_view(&sp, V));
    for s in &mut states {
        run_main_program(s, &sp);
        s.apply_action(&sp, Action::ChooseSlot { slot: 0 }).unwrap();
    }
    assert_eq!(states[0].player_view(&sp, V), states[1].player_view(&sp, V));
    for s in &mut states {
        choose(s, &sp, 2);
        s.apply_chance(&sp, 0).unwrap();
        s.verify_invariants().unwrap();
    }
    assert_eq!(
        states[0].player_view(&sp, V).known_prize_groups,
        states[1].player_view(&sp, V).known_prize_groups
    );
}

#[test]
fn v12_pair_stage_two_canonical_copy() {
    let sp = expansion_spec(vec![Instr::SearchDeckPairToHand {
        first: CardFilter::BasicEnergy,
        second: CardFilter::BasicEnergy,
    }]);
    let mut s = ready_main_state(&sp, 3);
    let first = s
        .find_first_in_pile_by_def(&sp, deck_pile(A), CardDefId(2))
        .unwrap();
    s.cards[first.0 as usize].reveal_mask |= crate::state::REVEAL_KNOWN_NOT_PRIZE;
    run_main_program(&mut s, &sp);
    choose(&mut s, &sp, 2);
    for seed in 0..128 {
        let w = s.clone_with_permuted_hidden(&sp, V, seed);
        let hold = w.top_frame().unwrap().flags[1];
        if hold != NONE_U8 {
            let expected = w.deck_search_copy(&sp, A, sp.def_id_of(CardId(hold)));
            assert_eq!(
                hold, expected.0,
                "seed {seed} sampled noncanonical copy (starred target {first:?})"
            );
        }
    }
}

#[test]
fn v12_control_pair_empty_overlap() {
    for f in [
        CardFilter::Supporter,
        CardFilter::Stadium,
        CardFilter::BasicEnergy,
    ] {
        let sp = expansion_spec(vec![Instr::SearchDeckPairToHand {
            first: f,
            second: f,
        }]);
        let mut orig = ready_main_state(&sp, 3);
        run_main_program(&mut orig, &sp);
        let actions = orig.legal_actions(&sp);
        for &action in actions.as_slice() {
            let mut s = orig.snapshot();
            s.apply_action(&sp, action).unwrap();
            for seed in 0..32 {
                let w = s.clone_with_permuted_hidden(&sp, V, seed);
                assert_eq!(w.player_view(&sp, V), s.player_view(&sp, V));
                let hold = w.top_frame().unwrap().flags[1];
                let acts = w.legal_actions(&sp);
                for &a in acts.as_slice() {
                    let mut u = w.snapshot();
                    u.apply_action(&sp, a).unwrap();
                    u.apply_chance(&sp, 0).unwrap();
                    u.verify_invariants().unwrap();
                    let n = usize::from(hold != NONE_U8) + usize::from(a != Action::Done);
                    assert_eq!(u.player_view(&sp, V).opp_revealed_hand.len(), n);
                }
            }
        }
    }
}
