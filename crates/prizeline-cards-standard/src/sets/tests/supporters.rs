//! Supporter behavior.

use crate::test_harness::*;

#[test]
fn tarragon_requires_a_match_and_recovers_one_to_four_in_any_mix() {
    let mut pos = Position::vs(pmon("POR 42", &[]), mon("Latias ex", &[]));
    pos.run_seed = 4;
    pos.hand[0] = cards(&["Tarragon"]);
    pos.discard[0] = cards(&["Darkness Energy"]);
    assert!(!pos.game().legal(play("Tarragon")));
    let fight = card("Fighting Energy");
    let choices = [printed("POR 43"), fight, printed("POR 42"), fight, fight];
    for n in 1..=4 {
        pos.discard[0] = choices.to_vec();
        pos.discard[0].push(card("Darkness Energy"));
        let mut g = pos.game();
        g.act(play("Tarragon"));
        assert!(!g.legal(Action::Done) && !g.legal(choose("Darkness Energy")));
        for &c in &choices[..n] {
            g.act(choose_card(c));
        }
        if n < 4 {
            g.act(Action::Done);
        }
        assert_eq!(g.hand(), sorted(choices[..n].iter().map(|c| c.0).collect()));
        assert_eq!(g.discard().len(), choices.len() + 2 - n);
        assert!(g.discard().contains(&id("Tarragon")));
    }
}

fn aarune_position() -> Position<'static> {
    let mut pos = Position::vs(mon("Dunsparce", &[]), mon("Iron Leaves ex", &[]));
    pos.deck[0] = cards(&[
        "Boss's Orders",
        "Buddy-Buddy Poffin",
        "Forest of Vitality",
        "Lillie's Determination",
        "Boss's Orders",
    ]);
    pos.hand[0] = cards(&["Aarune"]);
    pos
}

#[test]
fn aarune_takes_up_to_three_supporters_or_stadiums_in_any_mix_and_shuffles() {
    let mut g = aarune_position().game();
    g.act(play("Aarune"));
    assert_eq!(g.view().prompt_kind, PromptKind::VmChooseCardDef);
    // Items and Energy are never offered.
    assert_eq!(g.legal_actions().len(), 4);
    assert!(g.legal(Action::Done));
    let offered = [
        "Boss's Orders",
        "Forest of Vitality",
        "Lillie's Determination",
    ];
    assert_eq!(g.choices(), ids(&offered));
    for name in ["Boss's Orders", "Forest of Vitality", "Boss's Orders"] {
        g.act(choose(name));
    }
    assert_eq!(g.settle(), 1);
    assert_eq!(g.view().phase, Phase::Main);
    assert_eq!(
        sorted(g.hand()),
        ids(&["Boss's Orders", "Boss's Orders", "Forest of Vitality"])
    );
    assert_eq!(g.discard(), [id("Aarune")]);
}

#[test]
fn aarune_may_stop_early_and_requires_a_nonempty_deck() {
    let mut pos = aarune_position();
    let mut g = pos.game();
    g.act(play("Aarune"));
    g.act(choose("Lillie's Determination"));
    g.act(Action::Done);
    assert_eq!(g.settle(), 1);
    assert_eq!(g.view().phase, Phase::Main);
    assert_eq!(g.hand(), [id("Lillie's Determination")]);
    pos.deck[0].clear();
    pos.pad = Pad::Discard;
    assert!(!pos.game().legal(play("Aarune")));
}

#[test]
fn naveen_optionally_discards_then_must_draw_up_to_five() {
    let at = |hand: &[&str]| {
        let mut pos = Position::vs(mon("Passimian", &[]), mon("Passimian", &[]));
        pos.filler = card("Fighting Energy");
        pos.hand[0] = cards(&["Naveen"]);
        pos.hand[0].extend(cards(hand));
        pos
    };
    // Small hand, no discard: two kept, three drawn.
    let mut g = at(&["Grass Energy"; 2]).game();
    g.act(play("Naveen"));
    assert!(g.legal(Action::Done), "the discard is optional");
    g.act(Action::Done);
    assert_eq!(g.view().phase, Phase::Main);
    assert_eq!(g.hand().len(), 5);
    assert_eq!(g.discard(), [id("Naveen")], "only Naveen is discarded");

    // Discarding the whole hand first draws a fresh five.
    let mut g = at(&["Grass Energy"; 2]).game();
    g.act(play("Naveen"));
    while g.state.phase() == Phase::AwaitPrompt {
        let pick = g.legal_actions().into_iter().find(|&a| a != Action::Done);
        g.act(pick.unwrap_or(Action::Done));
    }
    assert_eq!(g.view().phase, Phase::Main);
    assert_eq!(g.hand(), [id("Fighting Energy"); 5]);
    assert_eq!(
        sorted(g.discard()),
        ids(&["Naveen", "Grass Energy", "Grass Energy"])
    );

    // Seven other cards: declining the optional discard still forces three single
    // discards (no `Done`), so the draw is never empty.
    let mut g = at(&["Grass Energy"; 7]).game();
    let deck_before = g.deck_len();
    g.act(play("Naveen"));
    g.act(Action::Done);
    for left in (5..=7).rev() {
        assert_eq!(g.hand().len(), left);
        assert!(
            g.state.phase() == Phase::AwaitPrompt && !g.legal(Action::Done),
            "forced at {left}"
        );
        g.act(choose("Grass Energy"));
    }
    assert_eq!(g.view().phase, Phase::Main);
    assert_eq!(
        sorted(g.hand()),
        ids(&[
            "Grass Energy",
            "Grass Energy",
            "Grass Energy",
            "Grass Energy",
            "Fighting Energy"
        ])
    );
    assert_eq!(g.deck_len(), deck_before - 1);
    assert_eq!(
        sorted(g.discard()),
        ids(&["Naveen", "Grass Energy", "Grass Energy", "Grass Energy"])
    );

    // Empty deck: no card could be drawn, so Naveen cannot be played.
    let mut pos = at(&["Grass Energy"]);
    pos.pad = Pad::Discard;
    assert!(!pos.game().legal(play("Naveen")));
}

fn charmander_vs_mega_y(hand: &[Card], deck: &[&str], turn: u16, first_seat: Seat) -> Game {
    let mut pos = Position::vs(pmon("PFL 11", &[]), pmon("ASC 22", &[]));
    let opp_filler = card("Psychic Energy");
    pos.run_seed = 7;
    pos.pad = Pad::Discard;
    pos.filler = printed("PFL 89");
    pos.opp_filler = Some(opp_filler);
    pos.prizes = [vec![pos.filler; 6], vec![opp_filler; 6]];
    pos.deck = [cards(deck), vec![opp_filler; 20]];
    pos.discard[1] = vec![printed("ASC 20")];
    pos.hand[0] = hand.to_vec();
    pos.turn = turn;
    pos.first_seat = first_seat;
    pos.game()
}

#[test]
fn carmine_is_playable_on_the_starting_players_first_turn_and_redraws_five() {
    let fb = printed("PFL 89");
    let hand = [
        card("Carmine"),
        fb,
        card("Fire Energy"),
        card("Psychic Energy"),
    ];
    let mut g = charmander_vs_mega_y(&hand, &["Fire Energy"; 7], 1, Seat::P0);
    assert!(g.legal(play("Carmine")) && !g.legal(play_card(fb)));
    g.act(play("Carmine"));
    while g.view().phase != Phase::Main {
        let next = g.legal_actions()[0];
        assert!(matches!(next, Action::ChooseCardDef { .. }), "{next:?}");
        g.act(next);
    }
    assert_eq!(g.hand(), [id("Fire Energy"); 5]);
    assert_eq!(g.deck_len(), 2);
    for discarded in hand {
        assert!(g.discard().contains(&discarded.0));
    }
    assert!(!g.legal(play("Carmine")));
    let g = charmander_vs_mega_y(&hand, &["Fire Energy"; 7], 2, Seat::P1);
    assert!(g.legal(play("Carmine")) && g.legal(play_card(fb)));

    // With only itself in hand it still draws; with an empty deck as well it does nothing.
    let mut g = charmander_vs_mega_y(&hand[..1], &["Psychic Energy"; 3], 3, Seat::P0);
    g.act(play("Carmine"));
    assert_eq!(g.hand(), [id("Psychic Energy"); 3]);
    assert!(!charmander_vs_mega_y(&hand[..1], &[], 3, Seat::P0).legal(play("Carmine")));
}

#[test]
fn explorers_guidance_keeps_two_private_choices_and_discards_the_other_four() {
    let mut pos = Position::vs(pmon("JTG 70", &[]), mon("N's Zekrom", &[]));
    pos.hand[0] = cards(&["Explorer's Guidance"]);
    pos.deck[0] = cards(&[
        "Yveltal",
        "Psychic Energy",
        "N's Zorua",
        "Darkness Energy",
        "Fire Energy",
        "Wondrous Patch",
        "N's Zekrom",
    ]);
    let mut g = pos.game();
    let before = g.deck_len();
    g.act(play("Explorer's Guidance"));
    assert_eq!(g.view().own_revealed.len(), 6);
    assert!(!g.legal(choose("N's Zekrom")));
    g.act(choose("Wondrous Patch"));
    assert!(!g.legal(Action::Done));
    g.act(choose("N's Zorua"));
    assert_eq!(sorted(g.hand()), ids(&["N's Zorua", "Wondrous Patch"]));
    let discarded = [
        "Yveltal",
        "Psychic Energy",
        "Darkness Energy",
        "Fire Energy",
        "Explorer's Guidance",
    ];
    assert_eq!(sorted(g.discard()), ids(&discarded));
    assert_eq!(g.deck_len(), before - 6);
    assert!(g.view().public_events.is_empty());
}

#[test]
fn brocks_scouting_modes_have_disjoint_targets_and_a_shared_shuffle() {
    for (mode, chosen, forbidden) in [(0, "Yveltal", "Drakloak"), (1, "Drakloak", "Yveltal")] {
        let mut pos = Position::vs(pmon("JTG 70", &[]), mon("N's Zekrom", &[]));
        pos.hand[0] = cards(&["Brock's Scouting"]);
        pos.deck[0] = cards(&["Drakloak", "Yveltal", "N's Zorua"]);
        let mut g = pos.game();
        let before = g.deck_len();
        g.act(play("Brock's Scouting"));
        g.act(count(mode));
        assert!(g.legal(Action::Done) && !g.legal(choose(forbidden)));
        g.act(choose(chosen));
        if mode == 0 {
            g.act(choose("N's Zorua"));
        }
        g.shuffle();
        assert!(g.hand().contains(&id(chosen)));
        assert!(g.revealed().contains(&id(chosen)));
        assert_eq!(g.deck_len(), before - if mode == 0 { 2 } else { 1 });
    }
}

/// Judge needs a card in either hand besides itself; with empty decks the hands only shuffle away.
#[test]
fn judge_uses_either_seats_resources_and_excludes_itself() {
    for opp_hand in [false, true] {
        let mut pos = Position::vs(mon("Munkidori", &[]), mon("Munkidori", &[]));
        pos.pad = Pad::Discard;
        pos.hand = [
            cards(&["Judge"]),
            if opp_hand {
                cards(&["Munkidori"])
            } else {
                vec![]
            },
        ];
        let mut g = pos.game();
        assert_eq!(g.legal(play("Judge")), opp_hand);
        if opp_hand {
            g.act(play("Judge"));
            g.settle();
            assert!(g.hand().is_empty());
            assert_eq!(g.view().opp_hand_len, 1);
            assert_eq!(g.discard().iter().filter(|&&d| d == id("Judge")).count(), 1);
        }
    }
}

#[test]
fn judge_shuffles_both_hands_and_both_players_draw_four() {
    let mut pos = Position::vs(mon("Munkidori", &[]), mon("Munkidori", &[]));
    pos.hand = [
        cards(&["Judge", "Munkidori", "Fire Energy"]),
        cards(&["Munkidori"; 6]),
    ];
    let mut g = pos.game();
    g.act(play("Judge"));
    assert_eq!(g.settle(), 2);
    assert_eq!((g.hand().len(), g.view().opp_hand_len), (4, 4));
}

/// Gwynn: at least one non-Rule-Box Pokemon must be discarded; draw 3 per discarded card.
#[test]
fn gwynn_draws_for_the_actual_number_of_eligible_discards() {
    let mut pos = Position::vs(mon("Munkidori", &[]), mon("Munkidori", &[]));
    pos.hand[0] = cards(&["Gwynn", "Munkidori", "Munkidori", "Fezandipiti ex"]);
    for discarded in [1, 2] {
        let mut g = pos.game();
        g.act(play("Gwynn"));
        assert!(!g.legal(Action::Done));
        assert!(!g.legal(choose("Fezandipiti ex")));
        g.act(choose("Munkidori"));
        g.act(if discarded == 1 {
            Action::Done
        } else {
            choose("Munkidori")
        });
        assert_eq!(g.hand().len(), 4 - 1 - discarded + 3 * discarded);
        assert_eq!(
            g.discard()
                .iter()
                .filter(|&&d| d == id("Munkidori"))
                .count(),
            discarded
        );
    }
}

/// Philippe attaches up to two Basic Metal Energy from the discard to one Metal Pokemon.
#[test]
fn philippe_attaches_up_to_two_discarded_basic_metal_energy_to_one_metal_creature() {
    let discard = [
        "Metal Energy",
        "Fighting Energy",
        "Metal Energy",
        "Metal Energy",
    ];
    let mut pos = Position::vs(pmon("SCR 81", &[]), mon("Genesect ex", &[]));
    pos.hand[0] = cards(&["Philippe"]);
    pos.discard[0] = cards(&discard);
    assert!(!pos.game().legal(play("Philippe")));
    pos.board[1] = pmon("TEF 113", &[]);
    pos.board[2] = mon("Mega Skarmory ex", &[]);
    pos.discard[0] = cards(&["Fighting Energy"]);
    assert!(!pos.game().legal(play("Philippe")));
    pos.discard[0] = cards(&discard);
    let mut g = pos.game();
    g.act(play("Philippe"));
    assert_eq!(g.legal_actions(), [target(1), target(2)]);
    g.act(target(2));
    assert_eq!(g.legal_actions(), [choose("Metal Energy")]);
    let mut one = g.fork();
    one.act(choose("Metal Energy"));
    one.act(Action::Done);
    assert_eq!(one.energy(2), [id("Metal Energy")]);
    g.act(choose("Metal Energy"));
    g.act(choose("Metal Energy"));
    assert_eq!(g.view().phase, Phase::Main);
    assert_eq!(g.energy(2), ids(&["Metal Energy"; 2]));
    assert!(g.energy(1).is_empty());
    assert_eq!(
        sorted(g.discard()),
        ids(&["Metal Energy", "Fighting Energy", "Philippe"])
    );
}

/// Colress's Tenacity tutors one Stadium and one Energy (either optional), reveals them and
/// shuffles.
#[test]
fn colress_tutors_one_stadium_and_one_energy_reveals_them_and_shuffles() {
    let mut pos = Position::vs(pmon("SCR 81", &[]), mon("Genesect ex", &[]));
    pos.deck[0] = cards(&["Full Metal Lab", "Riolu", "Darkness Energy", "Metal Energy"]);
    pos.hand[0] = cards(&["Colress's Tenacity"]);
    let mut g = pos.game();
    let deck = g.deck_len();
    g.act(play("Colress's Tenacity"));
    assert_eq!(g.legal_actions(), [Action::Done, choose("Full Metal Lab")]);
    assert!(g.opp_view().legal_actions.is_empty());
    let energy_prompt = |g: &Game| {
        assert!(g.legal(Action::Done));
        for e in ["Darkness Energy", "Metal Energy", "Psychic Energy"] {
            assert!(g.legal(choose(e)));
        }
        assert!(!g.legal(choose("Full Metal Lab")) && !g.legal(choose_card(printed("SCR 81"))));
    };
    let mut energy_only = g.fork();
    energy_only.act(Action::Done);
    energy_prompt(&energy_only);
    energy_only.act(choose("Metal Energy"));
    energy_only.shuffle();
    assert_eq!(energy_only.view().phase, Phase::Main);
    assert_eq!(energy_only.hand(), [id("Metal Energy")]);
    assert_eq!(energy_only.deck_len(), deck - 1);
    assert_eq!(
        energy_only.opp_view().opp_revealed_hand,
        [id("Metal Energy")]
    );
    g.act(choose("Full Metal Lab"));
    energy_prompt(&g);
    g.act(choose("Darkness Energy"));
    g.shuffle();
    assert_eq!(g.view().phase, Phase::Main);
    assert_eq!(
        sorted(g.hand()),
        ids(&["Full Metal Lab", "Darkness Energy"])
    );
    assert_eq!(g.deck_len(), deck - 2);
    assert_eq!(g.discard(), [id("Colress's Tenacity")]);
    assert_eq!(
        sorted(g.opp_view().opp_revealed_hand),
        ids(&["Full Metal Lab", "Darkness Energy"])
    );
}

/// Janine's Secret Art: choose up to two Darkness Pokemon, attach a Darkness Energy from the
/// deck to each; a fed Active is Poisoned.
#[test]
fn janines_secret_art_feeds_chosen_dark_creatures_and_poisons_a_fed_active() {
    let mut pos = Position::vs(pmon("SCR 81", &[]), mon("Marnie's Impidimp", &[]));
    pos.board[1] = pmon("TEF 113", &[]);
    pos.deck[0] = cards(&[
        "Darkness Energy",
        "Riolu",
        "Darkness Energy",
        "Darkness Energy",
    ]);
    pos.hand[0] = cards(&["Janine's Secret Art"]);
    assert!(!pos.game().legal(play("Janine's Secret Art")));
    pos.board[0] = mon("Marnie's Impidimp", &[]);
    pos.board[2] = mon("Marnie's Morgrem", &[]);
    let mut g = pos.game();
    let deck = g.deck_len();
    g.act(play("Janine's Secret Art"));
    assert_eq!(g.legal_actions(), [target(0), target(2)]);
    assert!(g.opp_view().legal_actions.is_empty());
    let poisoned = |g: &Game, s| g.conditions(s) & COND_POISONED != 0;
    let mut bench_only = g.fork();
    bench_only.act(target(2));
    assert_eq!(bench_only.legal_actions(), [Action::Done, target(0)]);
    bench_only.act(Action::Done);
    assert_eq!(
        bench_only.legal_actions(),
        [Action::Done, choose("Darkness Energy")]
    );
    bench_only.act(choose("Darkness Energy"));
    bench_only.shuffle();
    assert_eq!(bench_only.view().phase, Phase::Main);
    assert_eq!(bench_only.deck_len(), deck - 1);
    assert_eq!(bench_only.energy(2), [id("Darkness Energy")]);
    assert!(bench_only.energy(0).is_empty() && !poisoned(&bench_only, 0));
    let mut empty_handed = g.fork();
    empty_handed.act(target(0));
    empty_handed.act(Action::Done);
    empty_handed.act(Action::Done);
    empty_handed.shuffle();
    assert_eq!(empty_handed.deck_len(), deck);
    assert!(!poisoned(&empty_handed, 0));
    g.act(target(0));
    assert_eq!(g.legal_actions(), [Action::Done, target(2)]);
    g.act(target(2));
    g.act(choose("Darkness Energy"));
    g.act(choose("Darkness Energy"));
    g.shuffle();
    assert_eq!(g.view().phase, Phase::Main);
    assert_eq!(g.deck_len(), deck - 2);
    assert_eq!(
        [g.energy(0), g.energy(2)],
        [ids(&["Darkness Energy"]), ids(&["Darkness Energy"])]
    );
    assert!(g.energy(1).is_empty());
    assert!(poisoned(&g, 0) && !poisoned(&g, 2));
    assert_eq!(g.discard(), [id("Janine's Secret Art")]);
}

/// Cyrano searches up to three Rule Box Pokemon (only those offered; may decline).
#[test]
fn cyrano_searches_up_to_three_rule_box_creatures() {
    let mut pos = Position::vs(pmon("MEG 8", &[]), pmon("MEG 8", &[]));
    pos.deck[0] = vec![
        card("Latias ex"),
        printed("MEG 8"),
        card("Latias ex"),
        card("Latias ex"),
        card("Latias ex"),
    ];
    pos.hand[0] = cards(&["Cyrano", "Cyrano"]);
    let mut g = pos.game();
    let deck = g.deck_len();
    g.act(play("Cyrano"));
    assert_eq!(g.legal_actions(), [Action::Done, choose("Latias ex")]);
    for _ in 0..3 {
        g.act(choose("Latias ex"));
    }
    g.settle();
    assert_eq!(
        g.view().phase,
        Phase::Main,
        "a fourth target remained: the cap stopped the search"
    );
    assert_eq!(
        g.hand().iter().filter(|&&d| d == id("Latias ex")).count(),
        3
    );
    assert_eq!(g.deck_len(), deck - 3);
    assert!(!g.legal(play("Cyrano")), "one Supporter per turn");
}

fn canari(hand: &[&str], top: Vec<Card>) -> Game {
    let mut pos = Position::vs(mon("Azurill", &[]), pmon("JTG 70", &[]));
    pos.run_seed = 23;
    pos.hand[0] = cards(hand);
    pos.deck[0] = top;
    pos.game()
}

#[test]
fn canari_requires_and_pays_a_discard_before_fetching_lightning_creatures() {
    let top = cards(&[
        "Iron Thorns ex",
        "Tapu Koko ex",
        "Dhelmise",
        "Lightning Energy",
    ]);
    assert!(
        !canari(&["Canari"], top.clone()).legal(play("Canari")),
        "the discard cost needs another hand card"
    );
    let mut g = canari(&["Canari", "Ultra Ball"], top);
    let deck = g.deck_len();
    g.act(play("Canari"));
    assert_eq!(g.legal_actions(), [choose("Ultra Ball")]);
    g.act(choose("Ultra Ball"));
    assert!(g.legal(Action::Done));
    for wrong in ["Dhelmise", "Lightning Energy"] {
        assert!(!g.legal(choose(wrong)));
    }
    g.act(choose("Iron Thorns ex"));
    g.act(choose("Tapu Koko ex"));
    g.act(Action::Done);
    g.shuffle();
    assert_eq!(g.hand(), ids(&["Iron Thorns ex", "Tapu Koko ex"]));
    assert!(g.discard().contains(&id("Ultra Ball")) && g.discard().contains(&id("Canari")));
    assert_eq!(g.deck_len(), deck - 2);
    for name in ["Iron Thorns ex", "Tapu Koko ex"] {
        assert!(
            g.view()
                .public_events
                .contains(&prizeline_core::PublicEvent::SearchReveal {
                    seat: Seat::P0,
                    def_id: id(name)
                })
        );
    }
}

#[test]
fn canari_caps_the_search_at_four() {
    let top = cards(&["Iron Thorns ex"; 3])
        .into_iter()
        .chain(cards(&["Tapu Koko ex"; 3]))
        .collect();
    let mut g = canari(&["Canari", "Ultra Ball"], top);
    g.act(play("Canari"));
    g.act(choose("Ultra Ball"));
    for name in [
        "Iron Thorns ex",
        "Iron Thorns ex",
        "Tapu Koko ex",
        "Tapu Koko ex",
    ] {
        g.act(choose(name));
    }
    assert_eq!(g.state.phase(), Phase::AwaitChance);
    g.shuffle();
    assert_eq!(g.hand().len(), 4);
}

/// Rellor vs Dhelmise with P0's hand, deck top, and discard listed by name.
pub(super) fn rellor(hand: &[&str], top: &[&str], discard: &[&str]) -> Position<'static> {
    let mut pos = Position::vs(mon("Rellor", &[]), pmon("JTG 70", &[]));
    pos.run_seed = 17;
    pos.hand[0] = cards(hand);
    pos.deck[0] = cards(top);
    pos.discard[0] = cards(discard);
    pos
}

#[test]
fn surfer_needs_a_bench_switches_then_draws_up_to_five() {
    let top = [
        "Lucian",
        "Rellor",
        "Grass Energy",
        "Mega Signal",
        "Ultra Ball",
    ];
    let mut pos = rellor(&["Surfer", "Hassel"], &top, &[]);
    assert!(!pos.game().legal(play("Surfer")));
    pos.board[OWN_BENCH] = mon("Chien-Pao", &[]);
    pos.board[OWN_BENCH + 1] = pmon("MEG 88", &[]);
    let mut g = pos.game();
    let deck_before = g.deck_len();
    g.act(play("Surfer"));
    assert_eq!(
        g.legal_actions(),
        [target(OWN_BENCH), target(OWN_BENCH + 1)]
    );
    g.act(target(OWN_BENCH + 1));
    assert_eq!(g.view().phase, Phase::Main);
    assert_eq!(g.slot_def(0), Some(pid("MEG", "88")));
    assert_eq!(g.slot_def(OWN_BENCH + 1), Some(id("Rellor")));
    assert_eq!(
        sorted(g.hand()),
        ids(&["Hassel", "Lucian", "Rellor", "Grass Energy", "Mega Signal"])
    );
    assert_eq!(g.deck_len(), deck_before - 4);
    assert_eq!(g.discard(), [id("Surfer")]);

    pos.hand[0] = cards(&[
        "Surfer",
        "Hassel",
        "Lucian",
        "Rellor",
        "Grass Energy",
        "Mega Signal",
    ]);
    pos.deck[0].clear();
    let mut g = pos.game();
    let deck_before = g.deck_len();
    g.act(play("Surfer"));
    g.act(target(OWN_BENCH));
    assert_eq!(g.view().phase, Phase::Main);
    assert_eq!(g.slot_def(0), Some(id("Chien-Pao")));
    assert_eq!(g.hand().len(), 5);
    assert_eq!(g.deck_len(), deck_before, "a five-card hand draws nothing");
}

#[test]
fn mortys_conviction_discards_one_then_draws_per_opposing_bench_creature() {
    let hand = ["Morty's Conviction", "Hassel", "Ultra Ball"];
    let mut pos = rellor(
        &hand,
        &["Lucian", "Rellor", "Grass Energy", "Mega Signal"],
        &[],
    );
    assert!(
        !pos.game().legal(play("Morty's Conviction")),
        "empty opposing bench"
    );
    for (n, name) in ["Yveltal", "Rellor", "Chien-Pao"].into_iter().enumerate() {
        pos.board[OPP_BENCH + n] = mon(name, &[]);
    }
    pos.hand[0] = cards(&hand[..1]);
    assert!(
        !pos.game().legal(play("Morty's Conviction")),
        "nothing to discard"
    );
    pos.hand[0] = cards(&hand);
    let mut g = pos.game();
    let deck_before = g.deck_len();
    g.act(play("Morty's Conviction"));
    assert!(!g.legal(Action::Done), "the discard cost is mandatory");
    assert!(!g.legal(choose("Morty's Conviction")));
    g.act(choose("Ultra Ball"));
    assert_eq!(g.view().phase, Phase::Main);
    assert_eq!(
        sorted(g.hand()),
        ids(&["Hassel", "Lucian", "Rellor", "Grass Energy"])
    );
    assert_eq!(g.deck_len(), deck_before - 3);
    assert_eq!(
        sorted(g.discard()),
        ids(&["Morty's Conviction", "Ultra Ball"])
    );
    assert!(g.opp_view().opp_discard.contains(&id("Ultra Ball")));
}

#[test]
fn mortys_conviction_draws_one_per_bench_creature_from_one_to_eight() {
    let mut pos = rellor(
        &["Morty's Conviction", "Hassel"],
        &["Lucian", "Rellor"],
        &[],
    );
    pos.board[OPP_BENCH] = pmon("MEG 88", &[]);
    let mut g = pos.game();
    g.act(play("Morty's Conviction"));
    g.act(choose("Hassel"));
    assert_eq!(g.hand(), [id("Lucian")]);

    // An Area Zero Underdepths bench of eight draws eight.
    for n in 0..8 {
        let ogerpon = ["Teal Mask Ogerpon ex", "Cornerstone Mask Ogerpon ex"][n % 2];
        pos.board[OPP_BENCH + n] = mon(ogerpon, &[]);
    }
    pos.stadium = Some((card("Area Zero Underdepths"), Seat::P0));
    pos.bench_limit = [5, 8];
    pos.deck[0] = cards(&["Lucian"; 9]);
    let mut g = pos.game();
    g.act(play("Morty's Conviction"));
    g.act(choose("Hassel"));
    assert_eq!(g.hand(), [id("Lucian"); 8]);
}

#[test]
fn lisias_appeal_needs_a_benched_basic_and_confuses_the_new_active() {
    let mut pos = rellor(&["Lisia's Appeal"], &[], &[]);
    assert!(!pos.game().legal(play("Lisia's Appeal")));
    pos.board[OPP_BENCH] = mon("Marnie's Morgrem", &[]);
    assert!(
        !pos.game().legal(play("Lisia's Appeal")),
        "only an evolved creature is benched"
    );
    pos.board[OPP_BENCH + 1] = pmon("MEG 88", &[]);
    let mut g = pos.game();
    g.act(play("Lisia's Appeal"));
    assert_eq!(
        g.state.chooser(),
        Seat::P0,
        "the user picks the replacement"
    );
    assert_eq!(g.legal_actions(), [target(OPP_BENCH + 1)]);
    g.act(target(OPP_BENCH + 1));
    assert_eq!(g.view().phase, Phase::Main);
    assert_eq!(g.slot_def(OPP), Some(pid("MEG", "88")));
    assert_eq!(g.conditions(OPP), COND_CONFUSED);
    assert_eq!(g.slot_def(OPP_BENCH + 1), Some(pid("JTG", "70")));
    assert_eq!(g.conditions(OPP_BENCH + 1), 0);
    assert_eq!(g.discard(), [id("Lisia's Appeal")]);
}

#[test]
fn ruffian_needs_an_opposing_tool_or_special_energy() {
    let mut pos = rellor(&["Ruffian"], &[], &[]);
    pos.board[OPP] = pmon("JTG 70", &["Psychic Energy"]);
    pos.board[OPP_BENCH] = pmon("MEG 88", &[]);
    assert!(!pos.game().legal(play("Ruffian")));
}

#[test]
fn ruffian_discards_one_tool_and_one_special_energy_from_one_creature() {
    let mut pos = rellor(&["Ruffian"], &[], &[]);
    pos.board[OPP] = pmon("JTG 70", &["Prism Energy", "Psychic Energy"]).tools(&["Punk Helmet"]);
    pos.board[OPP_BENCH] = pmon("MEG 88", &["Boomerang Energy"]);
    pos.board[OPP_BENCH + 1] = mon("Rellor", &[]);
    let mut g = pos.game();
    g.act(play("Ruffian"));
    assert_eq!(g.legal_actions(), [count(0), count(1)]);
    let mut tool_side = g.fork();
    tool_side.act(count(0));
    assert_eq!(tool_side.legal_actions(), [target(OPP)]);
    tool_side.act(target(OPP));
    assert_eq!(tool_side.view().phase, Phase::Main);
    assert!(tool_side.tools(OPP).is_empty());
    assert_eq!(tool_side.energy(OPP), [id("Psychic Energy")]);
    assert_eq!(tool_side.energy(OPP_BENCH), [id("Boomerang Energy")]);
    assert_eq!(
        sorted(tool_side.opp_view().own_discard),
        ids(&["Punk Helmet", "Prism Energy"])
    );
    g.act(count(1));
    assert_eq!(g.legal_actions(), [target(OPP_BENCH)]);
    g.act(target(OPP_BENCH));
    assert!(g.energy(OPP_BENCH).is_empty());
    assert_eq!(g.tools(OPP), [id("Punk Helmet")]);
    assert_eq!(g.opp_view().own_discard, [id("Boomerang Energy")]);
}

#[test]
fn ruffian_with_only_tools_skips_the_mode_prompt_and_discards_what_is_there() {
    let mut pos = rellor(&["Ruffian"], &[], &[]);
    pos.board[OPP] = pmon("JTG 70", &[]).tools(&["Punk Helmet"]);
    pos.board[OPP_BENCH] = pmon("MEG 88", &[]).tools(&["Rescue Board"]);
    let mut g = pos.game();
    g.act(play("Ruffian"));
    assert_eq!(g.legal_actions(), [target(OPP), target(OPP_BENCH)]);
    g.act(target(OPP_BENCH));
    assert_eq!(g.view().phase, Phase::Main);
    assert!(g.tools(OPP_BENCH).is_empty());
    assert_eq!(g.tools(OPP), [id("Punk Helmet")]);
    assert_eq!(g.opp_view().own_discard, [id("Rescue Board")]);
}

#[test]
fn larrys_skill_discards_the_hand_then_takes_one_of_each_kind() {
    let top = [
        "Yveltal",
        "Lucian",
        "Grass Energy",
        "Ultra Ball",
        "Prism Energy",
    ];
    let mut g = rellor(&["Larry's Skill", "Ultra Ball", "Rellor"], &top, &[]).game();
    let deck_before = g.deck_len();
    g.act(play("Larry's Skill"));
    assert!(!g.legal(Action::Done));
    g.act(choose("Ultra Ball"));
    assert_eq!(g.legal_actions(), [choose("Rellor")]);
    g.act(choose("Rellor"));
    assert!(g.hand().is_empty());
    assert!(!g.legal(choose("Ultra Ball")));
    g.act(choose("Yveltal"));
    assert!(!g.legal(choose("Grass Energy")));
    g.act(choose("Lucian"));
    assert!(!g.legal(choose("Prism Energy")));
    g.act(choose("Grass Energy"));
    assert_eq!(g.settle(), 1);
    assert_eq!(g.view().phase, Phase::Main);
    assert_eq!(
        sorted(g.hand()),
        ids(&["Yveltal", "Lucian", "Grass Energy"])
    );
    assert_eq!(g.deck_len(), deck_before - 3);
    assert_eq!(
        sorted(g.discard()),
        ids(&["Larry's Skill", "Ultra Ball", "Rellor"])
    );
    assert_eq!(
        sorted(g.opp_view().opp_revealed_hand),
        ids(&["Yveltal", "Lucian", "Grass Energy"])
    );
}

#[test]
fn larrys_skill_may_find_nothing_but_still_shuffles() {
    let mut g = rellor(&["Larry's Skill"], &["Ultra Ball"], &[]).game();
    let deck_before = g.deck_len();
    g.act(play("Larry's Skill"));
    for _ in 0..3 {
        g.act(Action::Done);
    }
    assert_eq!(g.settle(), 1);
    assert!(g.hand().is_empty());
    assert_eq!(g.deck_len(), deck_before);
}

/// Dhelmise Active with Grass-on-Rellor and Psychic-on-Yveltal benched.
fn ns_plan_position() -> Position<'static> {
    let mut pos = Position::vs(pmon("JTG 70", &[]), pmon("JTG 70", &[]));
    pos.run_seed = 23;
    pos.hand[0] = cards(&["N's Plan"]);
    pos.board[OWN_BENCH] = mon("Rellor", &["Grass Energy"; 2]);
    pos.board[OWN_BENCH + 1] = pmon("MEG 88", &["Psychic Energy"]);
    pos
}

#[test]
fn ns_plan_needs_energy_on_the_bench() {
    let mut pos = ns_plan_position();
    pos.board[0] = pmon("JTG 70", &["Psychic Energy"]);
    pos.board[OWN_BENCH] = mon("Rellor", &[]);
    pos.board[OWN_BENCH + 1] = SettledBoardSlot::default();
    assert!(!pos.game().legal(play("N's Plan")));
}

#[test]
fn ns_plan_moves_up_to_two_energy_from_the_bench_to_the_active() {
    let pos = ns_plan_position();
    let mut g = pos.game();
    g.act(play("N's Plan"));
    assert!(!g.legal(Action::Done));
    assert!(!g.legal(target(0)));
    g.act(target(OWN_BENCH));
    g.act(choose("Grass Energy"));
    assert_eq!(g.legal_actions(), [target(0)]);
    g.act(target(0));
    assert!(g.legal(Action::Done));
    g.act(target(OWN_BENCH + 1));
    g.act(choose("Psychic Energy"));
    g.act(target(0));
    assert_eq!(
        g.view().phase,
        Phase::Main,
        "the second move ends the effect"
    );
    assert_eq!(g.energy(0), ids(&["Grass Energy", "Psychic Energy"]));
    assert_eq!(g.energy(OWN_BENCH), [id("Grass Energy")]);
    assert!(g.energy(OWN_BENCH + 1).is_empty());

    let mut g = pos.game();
    g.act(play("N's Plan"));
    g.act(target(OWN_BENCH));
    g.act(choose("Grass Energy"));
    g.act(target(0));
    g.act(Action::Done);
    assert_eq!(g.view().phase, Phase::Main);
    assert_eq!(g.energy(0), [id("Grass Energy")]);
}

/// Iron Leaves ex (Hoothoot benched) vs `opp_attacker` (Hoothoot benched), P1 down to
/// `prizes` prizes, Acerola's Mischief in hand.
fn acerola_game(opp_attacker: SettledBoardSlot<'static>, prizes: usize) -> Game {
    let mut pos = Position::vs(mon("Iron Leaves ex", &[]), opp_attacker);
    pos.run_seed = 23;
    pos.board[OWN_BENCH] = mon("Hoothoot", &[]);
    pos.board[OPP_BENCH] = mon("Hoothoot", &[]);
    pos.hand[0] = cards(&["Acerola's Mischief"]);
    pos.prizes[1].truncate(prizes);
    pos.game()
}

fn koko() -> SettledBoardSlot<'static> {
    mon("Tapu Koko ex", &["Lightning Energy"; 2])
}

/// Ends P0's turn and returns the damage P1's first attack leaves on P0's Active.
fn opp_attacks(g: &mut Game) -> u16 {
    g.act(Action::EndTurn);
    g.settle();
    assert_eq!(g.state.chooser(), Seat::P1);
    g.act_p1(ATTACK_0);
    g.settle();
    g.damage(0)
}

const KOKO_HIT: u16 = 80;

#[test]
fn acerolas_mischief_needs_the_opponent_at_two_prizes_or_fewer() {
    assert!(!acerola_game(koko(), 3).legal(play("Acerola's Mischief")));
    for prizes in [1, 2] {
        assert!(acerola_game(koko(), prizes).legal(play("Acerola's Mischief")));
    }
}

#[test]
fn acerolas_mischief_shields_the_chosen_creature_from_ex_attacks_only() {
    assert_eq!(opp_attacks(&mut acerola_game(koko(), 2)), KOKO_HIT);
    let mut g = acerola_game(koko(), 2);
    g.act(play("Acerola's Mischief"));
    assert_eq!(g.legal_actions(), [target(0), target(OWN_BENCH)]);
    g.act(target(0));
    assert_eq!(g.view().phase, Phase::Main);
    assert_eq!(opp_attacks(&mut g), 0);
    let mut g = acerola_game(pmon("SCR 115", &["Psychic Energy"; 2]), 2);
    g.act(play("Acerola's Mischief"));
    g.act(target(0));
    assert_eq!(opp_attacks(&mut g), 60, "a non-ex attacker is unaffected");
    let mut g = acerola_game(koko(), 2);
    g.act(play("Acerola's Mischief"));
    g.act(target(OWN_BENCH));
    assert_eq!(opp_attacks(&mut g), KOKO_HIT);
}

#[test]
fn acerolas_mischief_lasts_only_through_the_opponents_next_turn() {
    let mut g = acerola_game(koko(), 2);
    g.act(play("Acerola's Mischief"));
    g.act(target(0));
    assert_eq!(opp_attacks(&mut g), 0);
    assert_eq!(g.state.chooser(), Seat::P0);
    assert_eq!(opp_attacks(&mut g), KOKO_HIT);
}

#[test]
fn tyme_needs_a_creature_card_in_hand() {
    let with = |hand: &[&str]| rellor(hand, &[], &[]).game().legal(play("Tyme"));
    assert!(!with(&["Tyme", "Ultra Ball", "Psychic Energy"]));
    assert!(!with(&["Tyme", "Tyme"]));
    assert!(with(&["Tyme", "Hoothoot"]));
}

fn tyme_game() -> Game {
    let mut pos = rellor(
        &["Tyme", "Hoothoot", "Ultra Ball"],
        &["Hassel", "Rellor", "Lucian", "Ultra Ball"],
        &[],
    );
    pos.hand[0].push(printed("SCR 115"));
    pos.hand[1] = cards(&["Lucian"]);
    pos.deck[1] = cards(&["Fan Rotom", "Rellor", "Hassel", "Tyme"]);
    pos.game()
}

#[test]
fn tyme_offers_only_creatures_and_the_opponent_guesses_from_the_public_catalog() {
    let mut g = tyme_game();
    g.act(play("Tyme"));
    assert_eq!(
        sorted(g.legal_actions()),
        sorted(vec![choose("Hoothoot"), choose_def(pid("SCR", "115"))])
    );
    g.act(choose_def(pid("SCR", "115")));
    assert_eq!(g.state.chooser(), Seat::P1);
    let guesses = g.legal_actions();
    for hp in [0, 70, 100] {
        assert!(guesses.contains(&Action::GuessHp { hp }));
    }
    assert!(guesses.iter().all(|a| matches!(a, Action::GuessHp { .. })));
    assert_eq!(
        g.opp_view().announced_species,
        Some(g.spec.def(pid("SCR", "115")).species_id)
    );
}

#[test]
fn tyme_right_guess_lets_the_opponent_draw_four_and_keeps_the_creature_in_hand() {
    let mut g = tyme_game();
    let (own_deck, opp_deck) = (g.deck_len(), g.opp_view().own_deck_len);
    g.act(play("Tyme"));
    g.act(choose_def(pid("SCR", "115")));
    g.act_p1(Action::GuessHp { hp: 100 });
    assert_eq!(g.view().phase, Phase::Main);
    assert_eq!(g.deck_len(), own_deck);
    assert_eq!(
        sorted(g.hand()),
        sorted(vec![id("Hoothoot"), pid("SCR", "115"), id("Ultra Ball")])
    );
    let ov = g.opp_view();
    assert_eq!(ov.own_deck_len, opp_deck - 4);
    assert_eq!(ov.own_hand.len(), 5);
    assert!(ov.opp_revealed_hand.contains(&pid("SCR", "115")));
    assert_eq!(g.discard(), [id("Tyme")]);
}

#[test]
fn tyme_wrong_guess_lets_the_user_draw_four() {
    for wrong in [0, 70] {
        let mut g = tyme_game();
        let (own_deck, opp_deck) = (g.deck_len(), g.opp_view().own_deck_len);
        g.act(play("Tyme"));
        g.act(choose_def(pid("SCR", "115")));
        g.act_p1(Action::GuessHp { hp: wrong });
        assert_eq!(g.deck_len(), own_deck - 4);
        assert_eq!(g.hand().iter().filter(|&&d| d == pid("SCR", "115")).count(), 1);
        assert_eq!(g.hand().len(), 3 + 4);
        assert_eq!(g.opp_view().own_deck_len, opp_deck);
        assert_eq!(g.opp_view().own_hand.len(), 1);
    }
}

/// `attacker` printing (one Grass Energy) vs `defender`, optionally after playing `supporter`.
fn attack_damage(attacker: &str, defender: &str, supporter: Option<&str>) -> u16 {
    let mut pos = Position::vs(pmon(attacker, &["Grass Energy"]), mon(defender, &[]));
    pos.hand[0] = supporter
        .into_iter()
        .chain(["Ultra Ball"])
        .map(card)
        .collect();
    let mut g = pos.game();
    if let Some(name) = supporter {
        g.act(play(name));
        assert_eq!(g.view().phase, Phase::Main);
    }
    g.act(ATTACK_0);
    g.damage(OPP)
}

#[test]
fn kieran_boost_hits_only_an_opposing_active_ex_before_weakness() {
    assert_eq!(attack_damage("TEF 23", "Meowth ex", None), 30);
    assert_eq!(attack_damage("TEF 23", "Meowth ex", Some("Kieran")), 60);
    assert_eq!(attack_damage("TEF 23", "Dhelmise", Some("Kieran")), 30);
    assert_eq!(attack_damage("PBL 42", "Meowth ex", None), 40);
    assert_eq!(attack_damage("PBL 42", "Meowth ex", Some("Kieran")), 100);
}

#[test]
fn kieran_offers_both_modes_with_a_bench_and_the_switch_mode_grants_no_boost() {
    let mut pos = Position::vs(mon("Rellor", &["Grass Energy"]), mon("Meowth ex", &[]));
    pos.board[OWN_BENCH] = pmon("DRI 78", &[]);
    pos.hand[0] = cards(&["Kieran"]);
    let mut g = pos.game();
    g.act(play("Kieran"));
    let (switch, boost) = (count(0), count(1));
    assert_eq!(g.legal_actions(), [switch, boost]);
    let mut boosted = g.fork();
    g.act(switch);
    assert_eq!(g.legal_actions(), [target(OWN_BENCH)]);
    g.act(target(OWN_BENCH));
    assert_eq!(g.slot_def(0), Some(pid("DRI", "78")));
    assert_eq!(g.slot_def(OWN_BENCH), Some(id("Rellor")));
    boosted.act(boost);
    assert_eq!(boosted.view().phase, Phase::Main);
    assert_eq!(boosted.slot_def(0), Some(id("Rellor")));
    boosted.act(ATTACK_0);
    assert_eq!(boosted.damage(OPP), 60);
}

#[test]
fn black_belts_training_adds_forty_to_an_active_ex_before_weakness() {
    assert_eq!(
        attack_damage("TEF 23", "Meowth ex", Some("Black Belt's Training")),
        70
    );
    assert_eq!(
        attack_damage("TEF 23", "Dhelmise", Some("Black Belt's Training")),
        30
    );
    assert_eq!(
        attack_damage("PBL 42", "Meowth ex", Some("Black Belt's Training")),
        120
    );
}

#[test]
fn gladions_final_battle_must_be_the_last_card_in_hand() {
    assert!(
        !rellor(&["Gladion's Final Battle", "Ultra Ball"], &[], &[])
            .game()
            .legal(play("Gladion's Final Battle"))
    );
    assert!(
        rellor(&["Gladion's Final Battle"], &[], &[])
            .game()
            .legal(play("Gladion's Final Battle"))
    );
}

#[test]
fn gladions_final_battle_boosts_only_non_rule_box_attackers() {
    let hit = |attacker: SettledBoardSlot<'static>, defender: &str| {
        let mut pos = Position::vs(attacker, mon(defender, &[]));
        pos.hand[0] = cards(&["Gladion's Final Battle"]);
        let mut g = pos.game();
        g.act(play("Gladion's Final Battle"));
        assert!(g.hand().is_empty());
        g.act(ATTACK_0);
        g.damage(OPP)
    };
    assert_eq!(hit(mon("Rellor", &["Grass Energy"]), "Dhelmise"), 110);
    assert_eq!(hit(mon("Rellor", &["Grass Energy"]), "Meowth ex"), 110);
    assert_eq!(
        hit(pmon("PBL 42", &["Grass Energy"]), "Bloodmoon Ursaluna ex"),
        200
    );
    assert_eq!(hit(mon("Meowth ex", &["Grass Energy"; 3]), "Dhelmise"), 60);
}

#[test]
fn xerosics_machinations_needs_more_than_three_opposing_hand_cards() {
    for (opp_hand, legal) in [
        (&["Ultra Ball", "Hassel", "Lucian"][..], false),
        (&["Ultra Ball", "Hassel", "Lucian", "Rellor"], true),
    ] {
        let mut pos = rellor(&["Xerosic's Machinations"], &[], &[]);
        pos.hand[1] = cards(opp_hand);
        assert_eq!(pos.game().legal(play("Xerosic's Machinations")), legal);
    }
}

#[test]
fn xerosics_machinations_lets_the_opponent_discard_down_to_three() {
    let mut pos = rellor(&["Xerosic's Machinations", "Ultra Ball"], &[], &[]);
    pos.hand[1] = vec![
        card("Ultra Ball"),
        card("Hassel"),
        card("Lucian"),
        card("Rellor"),
        printed("JTG 70"),
    ];
    let mut g = pos.game();
    g.act(play("Xerosic's Machinations"));
    assert!(!g.legal(Action::Done));
    g.act_p1(choose("Hassel"));
    g.act_p1(choose_def(pid("JTG", "70")));
    assert_eq!(g.state.chooser(), Seat::P0);
    assert_eq!(g.view().phase, Phase::Main);
    let opp = g.opp_view();
    assert_eq!(
        sorted(opp.own_hand),
        ids(&["Ultra Ball", "Lucian", "Rellor"])
    );
    assert_eq!(sorted(opp.own_discard), sorted(vec![id("Hassel"), pid("JTG", "70")]));
    assert_eq!(g.hand(), [id("Ultra Ball")]);
}

#[test]
fn clemonts_quick_wit_needs_a_damaged_friendly_lightning_creature() {
    for (own, own_bench, opp) in [
        (
            mon("Rellor", &[]).dmg(40),
            pmon("DRI 78", &[]),
            pmon("JTG 70", &[]),
        ),
        (
            pmon("DRI 78", &[]),
            mon("Rellor", &[]),
            mon("Tapu Koko ex", &[]).dmg(50),
        ),
    ] {
        let mut pos = Position::vs(own, opp);
        pos.board[OWN_BENCH] = own_bench;
        pos.hand[0] = cards(&["Clemont's Quick Wit"]);
        assert!(!pos.game().legal(play("Clemont's Quick Wit")));
    }
}

#[test]
fn clemonts_quick_wit_heals_sixty_from_each_friendly_lightning_creature() {
    let mut pos = Position::vs(
        pmon("DRI 78", &[]).dmg(80),
        mon("Tapu Koko ex", &[]).dmg(50),
    );
    pos.board[OWN_BENCH] = mon("Zekrom", &[]).dmg(30);
    pos.board[OWN_BENCH + 1] = mon("Rellor", &[]).dmg(40);
    pos.board[OWN_BENCH + 2] = mon("Iono's Wattrel", &[]);
    pos.hand[0] = cards(&["Clemont's Quick Wit"]);
    let mut g = pos.game();
    g.act(play("Clemont's Quick Wit"));
    assert_eq!(g.view().phase, Phase::Main);
    let damage = [0, OWN_BENCH, OWN_BENCH + 1, OWN_BENCH + 2, OPP].map(|s| g.damage(s));
    assert_eq!(damage, [20, 0, 40, 0, 50]);
}

#[test]
fn azs_tranquility_needs_a_bench() {
    let mut pos = Position::vs(mon("Meowth ex", &[]), pmon("JTG 70", &[]));
    pos.hand[0] = cards(&["AZ's Tranquility"]);
    assert!(!pos.game().legal(play("AZ's Tranquility")));
}

fn az_after(active: SettledBoardSlot<'static>, chosen: usize) -> Game {
    let mut pos = Position::vs(active, pmon("JTG 70", &[]));
    pos.run_seed = 23;
    pos.board[OWN_BENCH] = pmon("DRI 78", &[]).dmg(30);
    pos.board[OWN_BENCH + 1] = mon("Latias ex", &[]).dmg(90);
    pos.hand[0] = cards(&["AZ's Tranquility"]);
    let mut g = pos.game();
    g.act(play("AZ's Tranquility"));
    assert_eq!(
        g.legal_actions(),
        [target(OWN_BENCH), target(OWN_BENCH + 1)]
    );
    g.act(target(chosen));
    assert_eq!(g.view().phase, Phase::Main);
    g
}

#[test]
fn azs_tranquility_heals_eighty_from_an_ex_it_moved_to_the_bench() {
    let g = az_after(mon("Meowth ex", &[]).dmg(120), OWN_BENCH);
    assert_eq!(g.slot_def(0), Some(pid("DRI", "78")));
    assert_eq!(g.slot_def(OWN_BENCH), Some(id("Meowth ex")));
    assert_eq!(
        (g.damage(OWN_BENCH), g.damage(0), g.damage(OWN_BENCH + 1)),
        (40, 30, 90)
    );
    let g = az_after(mon("Meowth ex", &[]).dmg(50), OWN_BENCH + 1);
    assert_eq!(g.slot_def(0), Some(id("Latias ex")));
    assert_eq!((g.damage(0), g.damage(OWN_BENCH + 1)), (90, 0));
}

#[test]
fn azs_tranquility_heals_nothing_when_the_outgoing_creature_is_not_ex() {
    let g = az_after(mon("Rellor", &[]).dmg(40), OWN_BENCH + 1);
    assert_eq!(g.slot_def(OWN_BENCH + 1), Some(id("Rellor")));
    assert_eq!((g.damage(OWN_BENCH + 1), g.damage(0)), (40, 90));
}

#[test]
fn hassel_requires_a_knock_out_last_turn_and_keeps_up_to_three_of_eight() {
    use prizeline_core::state::SEAT_FLAG_KO_DURING_OPP_LAST_TURN as KO;
    let top = [
        "Lucian",
        "Rellor",
        "Pokémon Catcher",
        "Mega Signal",
        "Grass Energy",
        "Hassel",
        "Ultra Ball",
        "Brilliant Blender",
        "Miracle Headset",
    ];
    let mut pos = rellor(&["Hassel"], &top, &[]);
    assert!(!pos.game().legal(play("Hassel")));
    pos.flags = [0, KO];
    assert!(
        !pos.game().legal(play("Hassel")),
        "only the user's own knock out counts"
    );
    pos.flags = [KO, 0];
    let mut g = pos.game();
    let deck_before = g.deck_len();
    g.act(play("Hassel"));
    assert_eq!(g.view().own_revealed.len(), 8);
    assert!(
        !g.legal(Action::Done),
        "unrestricted top-8 pick requires at least 1"
    );
    assert!(
        !g.legal(choose("Miracle Headset")),
        "the ninth card is unseen"
    );
    let kept = ["Brilliant Blender", "Rellor", "Ultra Ball"];
    for name in kept {
        g.act(choose(name));
    }
    g.resolve(&[]);
    assert_eq!(g.view().phase, Phase::Main);
    assert_eq!(sorted(g.hand()), ids(&kept));
    assert_eq!(g.deck_len(), deck_before - 3);
    assert!(g.view().public_events.is_empty());
    assert_eq!(g.opp_view().opp_hand_len, 3);
}

#[test]
fn lucian_bottoms_both_hands_and_draws_by_each_coin() {
    let mut pos = rellor(&["Lucian", "Hassel", "Rellor"], &[], &[]);
    pos.hand[1] = cards(&["Grass Energy", "Pokémon Catcher", "Hassel", "Rellor"]);
    let mut g = pos.game();
    let (own_deck, opp_deck) = (g.deck_len(), g.view().opp_deck_len);
    g.act(play("Lucian"));
    g.resolve(&[HEADS, TAILS]);
    let v = g.view();
    assert_eq!(v.phase, Phase::Main);
    assert_eq!((v.own_hand.len(), v.opp_hand_len), (6, 3));
    assert_eq!(v.own_deck_len, own_deck + 2 - 6);
    assert_eq!(v.opp_deck_len, opp_deck + 4 - 3);
    assert_eq!(v.own_discard, [id("Lucian")]);
    let mut pos = rellor(&["Lucian"], &[], &[]);
    pos.hand[1] = cards(&["Grass Energy"]);
    let mut g = pos.game();
    g.act(play("Lucian"));
    g.resolve(&[TAILS, HEADS]);
    assert_eq!((g.hand().len(), g.view().opp_hand_len), (3, 6));
    assert!(
        !rellor(&["Lucian"], &[], &[]).game().legal(play("Lucian")),
        "both hands empty"
    );
}

#[test]
fn ciphermaniac_stacks_two_chosen_cards_on_top_in_pick_order_without_leaking() {
    let mut pos = Position::vs(mon("Piplup", &[]), mon("Piplup", &[]));
    pos.pad = Pad::Discard;
    pos.hand[0] = vec![printed("TEF 145")];
    pos.deck = [
        cards(&["Abra", "Switch", "Metal Energy", "Piplup", "Rare Candy"]),
        vec![pos.filler; 5],
    ];
    let mut g = pos.game();
    g.act(play_card(printed("TEF 145")));
    assert!(!g.legal(Action::Done), "two cards are mandatory");
    g.act(choose("Rare Candy"));
    assert!(!g.legal(Action::Done));
    g.act(choose("Switch"));
    g.settle();
    let perm = g.state.clone_with_permuted_hidden(&g.spec, Seat::P1, 99);
    assert_eq!(g.opp_view(), perm.player_view(&g.spec, Seat::P1));
    assert!(g.opp_view().opp_revealed_hand.is_empty());
    g.act(Action::EndTurn);
    g.act_p1(Action::EndTurn);
    assert!(g.hand().contains(&id("Rare Candy")));
    assert!(!g.hand().contains(&id("Switch")));
    g.act(Action::EndTurn);
    g.act_p1(Action::EndTurn);
    assert!(g.hand().contains(&id("Switch")));
}

#[test]
fn wallys_compassion_fully_heals_a_damaged_mega_and_returns_its_energy_publicly() {
    let attached = ["Fighting Energy", "Rocky Fighting Energy"];
    let mut pos = Position::vs(mon("Piplup", &[]).dmg(20), mon("Makuhita", &[]));
    pos.board[1] = mon("Mega Kangaskhan ex", &attached);
    pos.hand[0] = cards(&["Wally's Compassion"]);
    assert!(
        !pos.game().legal(play("Wally's Compassion")),
        "a damaged non-Mega does not qualify"
    );
    pos.board[1].damage = 120;
    pos.board[2] = mon("Mega Kangaskhan ex", &[]);
    let mut g = pos.game();
    g.act(play("Wally's Compassion"));
    assert_eq!(g.legal_actions(), [target(1)], "only the damaged Mega ex");
    g.act(target(1));
    g.settle();
    assert_eq!(g.damage(1), 0);
    assert!(g.energy(1).is_empty());
    assert_eq!(sorted(g.hand()), ids(&attached));
    assert_eq!(sorted(g.opp_view().opp_revealed_hand), ids(&attached));
    let perm = g.state.clone_with_permuted_hidden(&g.spec, Seat::P1, 777);
    assert_eq!(g.opp_view(), perm.player_view(&g.spec, Seat::P1));
}
