//! Stadium and Pokemon Tool behavior.

use crate::test_harness::*;

#[test]
fn academy_at_night_tops_one_hand_card_once_per_turn_for_each_player() {
    let use_it = Action::USE_STADIUM_ABILITY;
    let mut pos = Position::vs(
        mon("Slowpoke", &["Psychic Energy"]),
        mon("Mega Kangaskhan ex", &[]),
    );
    pos.stadium = Some((card("Academy at Night"), Seat::P1));
    assert!(!pos.game().legal(use_it));

    pos.hand[0] = vec![printed("ASC 83"), card("Fire Energy")];
    let mut g = pos.game();
    let deck_before = g.deck_len();
    g.act(use_it);
    assert_eq!(g.legal_actions().len(), 2);
    assert_eq!(g.choices(), sorted(vec![pid("ASC", "83"), id("Fire Energy")]));
    g.act(choose_def(pid("ASC", "83")));
    let view = g.view();
    assert_eq!(view.phase, Phase::Main);
    assert_eq!(view.own_hand, [id("Fire Energy")]);
    assert_eq!(view.own_deck_len, deck_before + 1);
    assert_eq!(view.own_deck_known_top, [pid("ASC", "83")]);
    assert!(!view.legal_actions.contains(&use_it));
    // The opponent cannot see which card went on top.
    assert!(g.opp_view().opp_deck_known_top.is_empty());

    // The opponent may use it once during their own turn as well.
    g.act(Action::EndTurn);
    assert_eq!(g.state.active_seat(), Seat::P1);
    assert_eq!(g.opp_view().own_hand.len(), 1);
    g.act(use_it);
    let opp_card = g.opp_view().own_hand[0];
    g.act(choose_def(opp_card));
    let opp = g.opp_view();
    assert!(opp.own_hand.is_empty());
    assert_eq!(opp.own_deck_known_top, [opp_card]);
    assert!(!opp.legal_actions.contains(&use_it));

    // Back on our turn the topped card is the one drawn.
    g.act(Action::EndTurn);
    assert_eq!(g.state.active_seat(), Seat::P0);
    assert_eq!(sorted(g.hand()), sorted(vec![id("Fire Energy"), pid("ASC", "83")]));
    assert!(g.legal(use_it));
}

#[test]
fn spikemuth_gym_lets_each_player_search_a_marnie_pokemon_once_per_turn() {
    let use_it = Action::USE_STADIUM_ABILITY;
    for owner in [Seat::P0, Seat::P1] {
        let mut pos = Position::vs(mon("Weedle", &[]), pmon("MEG 1", &[]));
        pos.filler = card("Darkness Energy");
        pos.deck[0] = cards(&["Weedle", "Marnie's Morgrem", "Marnie's Impidimp", "Max Rod"]);
        pos.stadium = Some((card("Spikemuth Gym"), owner));
        let mut g = pos.game();
        let deck = g.deck_len();
        g.act(use_it);
        assert_eq!(
            g.legal_actions(),
            [
                Action::Done,
                choose("Marnie's Impidimp"),
                choose("Marnie's Morgrem")
            ]
        );
        g.act(choose("Marnie's Morgrem"));
        g.shuffle();
        assert_eq!(g.hand(), [id("Marnie's Morgrem")]);
        assert_eq!(g.deck_len(), deck - 1);
        assert!(!g.legal(use_it));
        let reveal = prizeline_core::PublicEvent::SearchReveal {
            seat: Seat::P0,
            def_id: id("Marnie's Morgrem"),
        };
        assert_eq!(g.opp_view().public_events, [reveal]);
        // The opponent gets its own use on its turn.
        g.act(Action::EndTurn);
        assert!(g.legal(use_it));
    }
}

#[test]
fn levincia_recovers_one_or_two_basic_lightning_for_either_player_once_per_turn() {
    let use_it = Action::USE_STADIUM_ABILITY;
    let other = ["Water Energy", "Ignition Energy"];
    let discarded = [
        "Lightning Energy",
        other[0],
        other[1],
        "Lightning Energy",
        "Lightning Energy",
    ];
    let mut pos = Position::vs(mon("Dratini", &[]), mon("Mega Kangaskhan ex", &[]));
    pos.board[1] = mon("Dratini", &[]);
    pos.filler = card("Water Energy");
    pos.pad = Pad::Lost;
    pos.prizes = [vec![pos.filler; 6], vec![pos.filler; 6]];
    pos.stadium = Some((card("Levincia"), Seat::P0));
    pos.deck = [cards(&["Water Energy"]), cards(&["Water Energy"])];
    pos.discard = [cards(&other), cards(&discarded)];
    assert!(!pos.game().legal(use_it));
    pos.discard[0] = cards(&discarded);
    let mut g = pos.game();
    for (seat, take) in [(Seat::P0, 1), (Seat::P1, 2)] {
        g.act(use_it);
        assert_eq!(g.legal_actions(), [choose("Lightning Energy")]);
        g.act(choose("Lightning Energy"));
        g.act(if take == 1 {
            Action::Done
        } else {
            choose("Lightning Energy")
        });
        let view = g.state.player_view(&g.spec, seat);
        assert_eq!(
            view.own_hand
                .iter()
                .filter(|&&c| c == id("Lightning Energy"))
                .count(),
            take
        );
        assert_eq!(view.own_discard.len(), 5 - take);
        assert!(!view.legal_actions.contains(&use_it));
        g.act(Action::EndTurn);
    }
}

#[test]
fn surfing_beach_requires_two_water_creatures_and_allows_each_player_one_switch() {
    let use_it = Action::USE_STADIUM_ABILITY;
    for (active, reserve) in [
        ("Grookey", "Staryu"),
        ("Staryu", "Grookey"),
        ("Staryu", "Staryu"),
    ] {
        let mut pos = Position::vs(mon(active, &[]), mon("Snorunt", &[]));
        pos.run_seed = 19;
        pos.board[1] = mon(reserve, &[]);
        pos.board[2] = mon("Grookey", &[]);
        pos.board[OPP_BENCH] = mon("Staryu", &[]);
        pos.hand[0] = cards(&["Surfing Beach"]);
        let mut g = pos.game();
        g.act(play("Surfing Beach"));
        let usable = active == "Staryu" && reserve == "Staryu";
        assert_eq!(g.legal(use_it), usable);
        if usable {
            g.act(use_it);
            assert_eq!(g.legal_actions(), [target(1)]);
            g.act(target(1));
            assert!(!g.legal(use_it));
            g.act(Action::EndTurn);
            g.act(use_it);
            g.act(target(OPP_BENCH));
            assert_eq!(g.slot_def(OPP), Some(id("Staryu")));
            assert!(!g.legal(use_it));
        }
    }
}

#[test]
fn ns_castle_grants_free_retreat_to_affiliated_creatures_on_both_sides() {
    let mut pos = Position::vs(mon("N's Zorua", &[]), mon("N's Zekrom", &[]));
    pos.board[1] = pmon("JTG 70", &[]);
    pos.board[OPP_BENCH] = pmon("JTG 70", &[]);
    pos.hand[0] = cards(&["N's Castle"]);
    let mut g = pos.game();
    assert!(!g.legal(retreat(1)));
    g.act(play("N's Castle"));
    g.act(retreat(1));
    g.act(Action::EndTurn);
    assert!(g.legal(retreat(OPP_BENCH)));
    g.act(Action::EndTurn);
    assert!(!g.legal(retreat(1)));
}

/// Handheld Fan moves an Energy off the attacker onto its Bench; Jamming Tower suspends it.
#[test]
fn jamming_tower_suspends_handheld_fans_mandatory_energy_move() {
    let mut pos = Position::vs(
        pmon("TEF 128", &["Fire Energy"]),
        mon("Psyduck", &[]).tools(&["Handheld Fan"]),
    );
    pos.board[1] = pmon("TEF 128", &[]);
    for suppressed in [false, true] {
        pos.stadium = suppressed.then(|| (card("Jamming Tower"), Seat::P1));
        let mut g = pos.game();
        g.act(ATTACK_0);
        if !suppressed {
            g.act(choose("Fire Energy"));
            g.act(target(1));
        }
        assert_eq!(g.damage(OPP), 10);
        assert_eq!(g.energy(0).contains(&id("Fire Energy")), suppressed);
        assert_eq!(g.energy(1).contains(&id("Fire Energy")), !suppressed);
    }
}

#[test]
fn cynthias_power_weight_changes_only_a_cynthia_holders_maximum_hp() {
    let mut pos = Position::vs(
        mon("Cynthia's Gible", &[]).dmg(20),
        mon("Cynthia's Gible", &[]),
    );
    pos.board[1] = mon("Ethan's Cyndaquil", &[]);
    pos.hand[0] = cards(&["Cynthia's Power Weight"]);
    for (holder, hp) in [(0, [140, 70]), (1, [70, 70])] {
        let mut g = pos.game();
        g.act(tool("Cynthia's Power Weight", holder));
        assert_eq!([0, 1].map(|s| g.state.effective_hp(&g.spec, s)), hp);
        assert_eq!(g.damage(0), 20);
        assert_eq!(g.state.effective_hp(&g.spec, OPP), 70);
    }
}

/// Hero's Cape: +100 HP. A 40-HP Applin at 20 damage survives a second 20-damage hit only
/// with the Tool (else the lone Active is KO'd and P1 wins).
#[test]
fn heros_cape_adds_100_hp_to_its_host() {
    for cape in [false, true] {
        let tools: &[&str] = if cape { &["Hero's Cape"] } else { &[] };
        let mut g = Position::vs(
            pmon("TWM 17", &[]).tools(tools).dmg(20),
            pmon("MEG 8", &["Grass Energy"]),
        )
        .game();
        assert_eq!(
            g.state.effective_hp(&g.spec, 0),
            if cape { 140 } else { 40 }
        );
        g.act(Action::EndTurn);
        g.act_p1(ATTACK_0);
        if cape {
            assert_eq!((g.view().active_seat, g.damage(0)), (Seat::P0, 40));
            assert_eq!(g.tools(0), [id("Hero's Cape")]);
        } else {
            assert_eq!(
                g.state.outcome(),
                Some(prizeline_core::MatchOutcome::Winner(Seat::P1))
            );
        }
    }
}

/// Area Zero Underdepths raises its owner's Bench limit to eight only while they have a Tera
/// Pokemon in play; the opponent without one stays at five.
#[test]
fn area_zero_underdepths_expands_the_bench_to_eight_only_with_a_tera_in_play() {
    for tera in [false, true] {
        let active = if tera {
            mon("Dragapult ex", &[]).under(&["Dreepy"])
        } else {
            mon("Dreepy", &[])
        };
        let mut pos = Position::vs(active, pmon("MEG 8", &[]));
        for s in 1..=5 {
            pos.board[s] = mon("Dreepy", &[]);
            pos.board[OPP + s] = pmon("MEG 8", &[]);
        }
        pos.hand = [
            cards(&[
                "Area Zero Underdepths",
                "Dreepy",
                "Dreepy",
                "Dreepy",
                "Dreepy",
                "Buddy-Buddy Poffin",
            ]),
            vec![printed("MEG 8")],
        ];
        let mut g = pos.game();
        assert!(!g.legal(bench("Dreepy")));
        g.act(play("Area Zero Underdepths"));
        assert_eq!(g.legal(bench("Dreepy")), tera);
        if tera {
            for _ in 0..3 {
                g.act(bench("Dreepy"));
            }
            assert!((1..=8).all(|s| g.slot_def(s).is_some()));
            assert!(
                !g.legal(bench("Dreepy")) && !g.legal(play("Buddy-Buddy Poffin")),
                "eight is the cap"
            );
        }
        g.act(Action::EndTurn);
        assert!(!g.legal(Action::PlayBasicToBench {
            def_id: pid("MEG", "8")
        }));
    }
}

/// Replacing Area Zero Underdepths makes its owner discard Benched Pokemon of their choice
/// down to five.
#[test]
fn replacing_area_zero_underdepths_forces_the_bench_back_down_to_five() {
    let mut pos = Position::vs(
        mon("Dragapult ex", &[]).under(&["Dreepy"]),
        pmon("MEG 8", &[]),
    );
    pos.board[1..=7].fill(mon("Dreepy", &[]));
    pos.bench_limit = [8, 5];
    pos.stadium = Some((card("Area Zero Underdepths"), Seat::P0));
    pos.hand[0] = cards(&["Forest of Vitality"]);
    let mut g = pos.game();
    g.act(play("Forest of Vitality"));
    assert_eq!(g.view().stadium, Some((id("Forest of Vitality"), Seat::P0)));
    for discarded in 0..2 {
        assert_eq!(g.state.chooser(), Seat::P0);
        assert_eq!(g.view().prompt_kind, PromptKind::DiscardExcessBench);
        assert_eq!(
            g.legal_actions().len(),
            7 - discarded,
            "any Benched Pokemon may go"
        );
        g.act(*g.legal_actions().last().unwrap());
    }
    assert_eq!(g.view().phase, Phase::Main);
    assert_eq!((1..=8).filter(|&s| g.slot_def(s).is_some()).count(), 5);
    let discard = g.discard();
    assert_eq!(discard.iter().filter(|&&d| d == id("Dreepy")).count(), 2);
    assert!(discard.contains(&id("Area Zero Underdepths")));
}

/// Forest of Vitality lets Grass Pokemon (Chikorita → Bayleef) evolve the turn they enter
/// play, for both players, but never on a player's first turn and never non-Grass ones.
#[test]
fn forest_of_vitality_lets_only_grass_creatures_evolve_the_turn_they_enter_play() {
    for (basic, evo, forest, turn, fresh, seasoned, opponent) in [
        ("MEG 8", "MEG 9", true, 3, true, true, true),
        ("MEG 8", "MEG 9", false, 3, false, true, false),
        ("MEG 8", "MEG 9", true, 1, false, false, false),
        ("TWM 128", "TWM 129", true, 3, false, true, false),
    ] {
        let (basic, evo) = (printed(basic), printed(evo));
        let mut pos = Position::vs(slot_card(basic, &[]), slot_card(basic, &[]));
        pos.turn = turn;
        pos.stadium = forest.then(|| (card("Forest of Vitality"), Seat::P0));
        pos.hand = [vec![basic, evo, evo], vec![basic, evo]];
        let mut g = pos.game();
        g.act(Action::PlayBasicToBench { def_id: basic.0 });
        let onto = |slot: usize| Action::Evolve {
            def_id: evo.0,
            slot: slot as u8,
        };
        assert_eq!(g.legal(onto(1)), fresh, "{evo:?} fresh, turn {turn}");
        assert_eq!(g.legal(onto(0)), seasoned, "{evo:?} seasoned, turn {turn}");
        if fresh {
            g.act(onto(1));
            assert_eq!(g.slot(1).under_evolutions, [basic.0]);
        }
        if turn > 1 {
            g.act(Action::EndTurn);
            g.act_p1(Action::PlayBasicToBench { def_id: basic.0 });
            assert_eq!(g.legal(onto(OPP_BENCH)), opponent, "{evo:?} opponent fresh");
        }
    }
}

#[test]
fn custom_vest_reduces_mega_attack_damage_after_weakness() {
    let sharpedo = mon("Mega Sharpedo ex", &["Darkness Energy"]).under(&["Carvanha"]);
    let mut g =
        super::darkness::lean_vs(sharpedo, pmon("JTG 70", &[]).tools(&["Custom Vest"])).game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 80);
}

#[test]
fn pyroduct_needs_different_halves_and_blowtorch_discards_both_to_restore_trade() {
    let zoroark = || mon("N's Zoroark ex", &[]).under(&["N's Zorua"]);
    let mut pos = super::darkness::lean_vs(zoroark(), mon("Mega Kangaskhan ex", &[]));
    pos.board[OPP_BENCH] = zoroark();
    pos.deck[0] = cards(&["Darkness Energy"; 2]);
    let [left, right] = [printed("DLR 94"), printed("DLR 95")];
    for half in [left, right] {
        pos.hand[0] = vec![half; 2];
        let g = pos.game();
        assert!(!g.legal(play_card(left)) && !g.legal(play_card(right)));
    }
    pos.hand[0] = vec![
        right,
        left,
        card("Blowtorch"),
        card("Fire Energy"),
        card("Toxel"),
    ];
    let mut g = pos.game();
    assert!(!g.legal(play_card(right)));
    assert!(g.legal(ability(0)));
    g.act(play_card(left));
    assert_eq!(g.view().stadium, Some((left.0, Seat::P0)));
    assert_eq!(g.view().stadium_partner, Some(right.0));
    assert!(!g.legal(ability(0)));
    g.act(Action::EndTurn);
    assert!(g.legal(ability(OPP)));
    assert!(!g.legal(ability(OPP_BENCH)));
    g.act(Action::EndTurn);
    g.act(play("Blowtorch"));
    g.act(choose("Fire Energy"));
    assert!(g.view().stadium.is_none() && g.view().stadium_partner.is_none());
    assert!(g.discard().contains(&left.0) && g.discard().contains(&right.0));
    assert!(g.legal(ability(0)));
}

#[test]
fn blowtorch_requires_fire_and_an_opposing_target_and_removes_exactly_one_attachment() {
    let mut pos = super::darkness::lean_vs(
        mon("Toxel", &[]).tools(&["Custom Vest"]),
        mon("Toxel", &["Fire Energy"]),
    );
    let hand = cards(&["Blowtorch", "Fire Energy", "Darkness Energy"]);
    pos.hand[0] = hand.clone();
    assert!(
        !pos.game().legal(play("Blowtorch")),
        "no opposing Tool or Special Energy"
    );
    pos.board[OPP_BENCH] = mon("N's Zorua", &[]).tools(&["Custom Vest"]);
    pos.board[OPP] = mon("Toxel", &["Fire Energy", "Ignition Energy"]);
    pos.hand[0] = vec![hand[0], hand[2]];
    assert!(
        !pos.game().legal(play("Blowtorch")),
        "needs a Fire Energy to discard"
    );
    pos.hand[0] = hand;
    for mode in [0, 1] {
        let mut g = pos.game();
        g.act(play("Blowtorch"));
        assert_eq!(g.legal_actions(), [choose("Fire Energy")]);
        g.act(choose("Fire Energy"));
        assert_eq!(g.legal_actions(), [count(0), count(1)]);
        g.act(count(mode));
        let dest = if mode == 0 { OPP_BENCH } else { OPP };
        assert_eq!(g.legal_actions(), [target(dest)]);
        g.act(target(dest));
        let v = g.view();
        assert!(v.opp_discard.contains(&id(if mode == 0 {
            "Custom Vest"
        } else {
            "Ignition Energy"
        })));
        assert_eq!(g.energy(OPP).len(), if mode == 0 { 2 } else { 1 });
        assert_eq!(g.tools(OPP_BENCH).len(), usize::from(mode != 0));
        assert_eq!(g.tools(0), [id("Custom Vest")]);
    }
}

/// P1's Tool-disabling stadium (TWM 153).
fn tool_disabler() -> Option<(Card, Seat)> {
    Some((printed("TWM 153"), Seat::P1))
}

fn helmet_duel(defender: SettledBoardSlot<'static>, defender_damage: u16, disabled: bool) -> Game {
    let mut pos = Position::vs(
        pmon("PBL 39", &["Psychic Energy"]),
        defender
            .tools(&["Punk Helmet"])
            .dmg(defender_damage),
    );
    pos.board[OWN_BENCH] = mon("Rellor", &[]);
    pos.board[OPP_BENCH] = pmon("MEG 88", &[]);
    if disabled {
        pos.stadium = tool_disabler();
    }
    let mut g = pos.game();
    assert!(g.legal(ATTACK_0));
    g.act(ATTACK_0);
    g
}

#[test]
fn punk_helmet_puts_four_counters_on_the_attacker_of_a_darkness_host() {
    let g = helmet_duel(pmon("PFL 60", &[]), 0, false);
    assert!(g.damage(OPP) > 0);
    assert_eq!(g.damage(0), 40);
    let g = helmet_duel(mon("Chikorita", &[]), 0, false);
    assert!(g.damage(OPP) > 0);
    assert_eq!(g.damage(0), 0, "non-Darkness host");
    let g = helmet_duel(pmon("PFL 60", &[]), 0, true);
    assert_eq!(g.damage(0), 0, "disabled Tool");
}

#[test]
fn punk_helmet_still_fires_when_its_darkness_host_is_knocked_out() {
    let mut g = helmet_duel(pmon("PFL 60", &[]), 60, false);
    assert_eq!(g.damage(0), 40);
    assert!(g.view().board[OPP].is_none());
    assert!(g.opp_view().own_discard.contains(&id("Punk Helmet")));
    assert_eq!(g.view().prompt_kind, PromptKind::PromoteBenched);
    g.act_p1(target(OPP_BENCH));
    assert_eq!(g.slot_def(OPP), Some(pid("MEG", "88")));
    assert_eq!(g.damage(0), 40);
}

#[test]
fn rescue_board_cuts_one_and_waives_retreat_at_thirty_hp_or_less() {
    let position = |damage: u16, disabled: bool| {
        let mut pos = Position::vs(
            pmon("PBL 39", &[]).tools(&["Rescue Board"]).dmg(damage),
            pmon("PBL 39", &[]),
        );
        pos.board[OWN_BENCH] = pmon("MEG 88", &[]);
        if disabled {
            pos.stadium = tool_disabler();
        }
        pos
    };
    let retreat_cost = |damage, disabled| {
        let g = position(damage, disabled).game();
        g.state.effective_retreat_cost(&g.spec, 0)
    };
    assert_eq!(retreat_cost(0, false), 2);
    assert_eq!(retreat_cost(100, false), 2, "40 HP remaining");
    assert_eq!(retreat_cost(110, false), 0, "exactly 30 HP remaining");
    assert_eq!(retreat_cost(130, false), 0);
    assert_eq!(retreat_cost(110, true), 3, "disabled Tools grant nothing");
    let mut g = position(120, false).game();
    g.act(retreat(OWN_BENCH));
    assert_eq!(g.slot_def(0), Some(pid("MEG", "88")));
    assert_eq!(g.tools(OWN_BENCH), [id("Rescue Board")]);
}

#[test]
fn sparkling_crystal_waives_one_energy_for_tera_hosts_only() {
    let attack_legal = |host: &str, crystal: bool, disabled: bool| {
        let tools: &[&str] = if crystal { &["Sparkling Crystal"] } else { &[] };
        let mut pos = Position::vs(mon(host, &[]).tools(tools), pmon("JTG 70", &[]));
        if disabled {
            pos.stadium = tool_disabler();
        }
        pos.game().legal(ATTACK_0)
    };
    assert!(!attack_legal("Wellspring Mask Ogerpon ex", false, false));
    assert!(attack_legal("Wellspring Mask Ogerpon ex", true, false));
    assert!(!attack_legal("Wellspring Mask Ogerpon ex", true, true));
    assert!(!attack_legal("Dhelmise", true, false));
}

/// Two-prize `Position::new` duel with Grookey/Smoliv prizes and P0's deck exactly
/// Water, Grass, and Psychic Energy.
pub(super) fn two_prize(active: &str, opponent: &str) -> Position<'static> {
    let mut pos = Position::duel(active, opponent);
    pos.deck[0] = cards(&["Water Energy", "Grass Energy", "Psychic Energy"]);
    pos.prizes = [0, 1].map(|_| cards(&["Grookey", "Smoliv"]));
    pos
}

#[test]
fn festival_bases_evolve_into_thwackey_mamoswine_and_jellicent_ex() {
    for (base, evolved) in [
        ("Grookey", "Thwackey"),
        ("Piloswine", "Mamoswine"),
        ("Frillish", "Jellicent ex"),
    ] {
        let mut pos = two_prize(base, "Grookey");
        pos.hand[0] = cards(&[evolved]);
        let mut g = pos.game();
        g.act(evolve(evolved, 0));
        assert_eq!(g.slot(0).under_evolutions, [id(base)], "{evolved}");
    }
}

#[test]
fn thwackey_tutor_requires_a_working_festival_active_and_is_once_per_copy() {
    let mut pos = two_prize("Grookey", "Grookey");
    pos.board[1] = mon("Thwackey", &[]);
    pos.board[2] = mon("Thwackey", &[]);
    pos.board[3] = mon("Dipplin", &[]);
    assert!(
        !pos.game().legal(ability(1)),
        "Grookey is not a Festival Active"
    );
    pos.board[0] = pmon("PRE 21", &[]);
    pos.board[OPP] = mon("Flutter Mane", &[]);
    assert!(
        !pos.game().legal(ability(1)),
        "Flutter Mane suppresses the ability"
    );
    pos.board[OPP] = mon("Grookey", &[]);
    let mut g = pos.game();
    g.act(ability(1));
    assert!(!g.legal(Action::Done));
    g.act(choose("Psychic Energy"));
    g.shuffle();
    assert_eq!(g.hand(), [id("Psychic Energy")]);
    assert!(g.opp_view().opp_revealed_hand.is_empty());
    assert!(!g.legal(ability(1)));
    assert!(g.legal(ability(2)));
    pos.deck[0].clear();
    assert!(!pos.game().legal(ability(1)));
}

#[test]
fn lumiose_benches_only_a_basic_and_ends_the_searchers_turn_even_on_a_miss() {
    let mut pos = two_prize("Grookey", "Frillish");
    pos.stadium = Some((card("Lumiose City"), Seat::P1));
    pos.deck[0] = cards(&["Smoliv", "Thwackey"]);
    for recruit in [false, true] {
        let mut g = pos.game();
        g.act(STADIUM_ACTION);
        assert!(!g.legal(choose("Thwackey")));
        g.act(if recruit {
            choose("Smoliv")
        } else {
            Action::Done
        });
        g.shuffle();
        let view = g.view();
        assert_eq!(view.active_seat, Seat::P1);
        assert_eq!(g.slot_def(1), recruit.then(|| id("Smoliv")));
        assert_eq!(view.own_deck_len, 2 - u8::from(recruit));
        assert!(g.legal(STADIUM_ACTION));
    }
    pos.board[1..=5].fill(mon("Smoliv", &[]));
    assert!(!pos.game().legal(STADIUM_ACTION));
}

#[test]
fn rice_ball_counts_only_prior_copies_and_never_heals_the_bench() {
    let rice = card("Tasty Rice Ball");
    let mut pos = two_prize("Mamoswine", "Grookey");
    pos.board[1] = mon("Thwackey", &[]).dmg(40);
    pos.hand[0] = vec![rice; 2];
    assert!(
        !pos.game().legal(play("Tasty Rice Ball")),
        "undamaged Active"
    );
    pos.board[0].damage = 100;
    for (prior, remaining) in [(0, 70), (1, 40), (2, 10), (3, 0)] {
        pos.discard[0] = vec![rice; prior];
        pos.hand[0] = vec![rice; (4 - prior).min(2)];
        let mut g = pos.game();
        g.act(play("Tasty Rice Ball"));
        assert_eq!(g.damage(0), remaining);
        assert_eq!(g.damage(1), 40);
        assert_eq!(
            g.discard().iter().filter(|&&d| d == rice.0).count(),
            prior + 1
        );
    }
}

#[test]
fn grand_tree_searches_one_eligible_lineage_and_allows_stopping_at_either_stage() {
    let mut pos = two_prize("Swinub", "Grookey");
    pos.board[1] = mon("Swinub", &[]).entered(3);
    pos.stadium = Some((card("Grand Tree"), Seat::P1));
    pos.deck[0] = cards(&["Piloswine", "Mamoswine", "Thwackey"]);
    for depth in 0..=2 {
        let mut g = pos.game();
        g.act(STADIUM_ACTION);
        assert!(!g.legal(choose("Thwackey")));
        assert!(!g.legal(choose("Mamoswine")));
        if depth > 0 {
            g.act(choose("Piloswine"));
            assert_eq!(
                g.legal_actions(),
                [target(0)],
                "the Swinub played this turn is ineligible"
            );
            g.act(target(0));
        }
        g.act(if depth == 2 {
            choose("Mamoswine")
        } else {
            Action::Done
        });
        g.shuffle();
        assert_eq!(
            g.slot_def(0),
            Some(id(["Swinub", "Piloswine", "Mamoswine"][depth]))
        );
        assert_eq!(g.slot(0).under_evolutions.len(), depth);
        assert_eq!(g.slot_def(1), Some(id("Swinub")));
        assert!(!g.legal(STADIUM_ACTION));
    }
    pos.board[0].turn_entered = 3;
    assert!(
        !pos.game().legal(STADIUM_ACTION),
        "no Basic in play since before this turn"
    );
    pos.turn = 1;
    pos.board[0].turn_entered = 0;
    pos.board[1] = SettledBoardSlot::default();
    assert!(!pos.game().legal(STADIUM_ACTION), "no evolving on turn 1");
}

#[test]
fn redeemable_ticket_splits_known_old_prizes_between_short_deck_and_new_prizes_privately() {
    let mut pos = two_prize("Seaking", "Grookey");
    pos.board[0] = pmon("PRE 21", &[]);
    pos.board[1] = mon("Thwackey", &[]);
    pos.deck[0] = cards(&["Redeemable Ticket", "Water Energy"]);
    let mut g = pos.game();
    g.act(ability(1));
    g.act(choose("Redeemable Ticket"));
    g.shuffle();
    assert_eq!(g.view().own_deck_known_multiset, [id("Water Energy")]);
    g.act(play("Redeemable Ticket"));
    g.shuffle();
    let view = g.view();
    assert_eq!((view.own_deck_len, view.own_prizes_len), (1, 2));
    assert_eq!(view.active_seat, Seat::P0);
    assert_eq!(
        view.known_prize_groups[0],
        vec![(0, 1, vec![id("Water Energy")])]
    );
    assert!(view.own_deck_known_multiset.is_empty());
    let opponent = g.opp_view();
    assert!(opponent.known_prizes[0].is_empty() && opponent.known_prize_groups[0].is_empty());
}

#[test]
fn jellicent_lock_follows_the_active_and_power_press_counts_surplus_units() {
    let mut pos = two_prize("Grookey", "Jellicent ex");
    pos.hand[0] = cards(&["Redeemable Ticket", "Hero's Cape", "Grand Tree"]);
    let g = pos.game();
    assert!(!g.legal(play("Redeemable Ticket")));
    assert!(!g.legal(tool("Hero's Cape", 0)));
    assert!(g.legal(play("Grand Tree")));
    pos.board.swap(OPP, OPP + 1);
    pos.board[OPP] = mon("Mamoswine", &[]);
    let g = pos.game();
    assert!(g.legal(play("Redeemable Ticket")) && g.legal(tool("Hero's Cape", 0)));
    for (energy, damage) in [
        (&["Psychic Energy"; 2][..], 80),
        (&["Psychic Energy"; 3], 80),
        (&["Psychic Energy", "Ignition Energy"], 160),
    ] {
        let mut pos = two_prize("Jellicent ex", "Mamoswine");
        pos.board[0] = mon("Jellicent ex", energy);
        let mut g = pos.game();
        g.act(ATTACK_0);
        assert_eq!(g.damage(OPP), damage);
    }
}

#[test]
fn mamoswine_wreck_checks_the_stadium_before_discarding_it() {
    let mut pos = two_prize("Mamoswine", "Jellicent ex");
    pos.board[0] = mon("Mamoswine", &["Ignition Energy"]);
    for stadium in [false, true] {
        pos.stadium = stadium.then(|| (card("Grand Tree"), Seat::P1));
        let mut g = pos.game();
        g.act(ATTACK_0);
        assert_eq!(g.damage(OPP), if stadium { 240 } else { 120 });
        assert!(g.view().stadium.is_none());
        assert_eq!(g.view().opp_discard.contains(&id("Grand Tree")), stadium);
    }
}

#[test]
fn blizzard_edge_spends_two_units_with_one_multi_unit_card_or_two_singles() {
    for (energy, payment, left) in [
        (
            &["Water Energy", "Ignition Energy"][..],
            &["Ignition Energy"][..],
            &["Water Energy"][..],
        ),
        (
            &["Water Energy"; 4],
            &["Water Energy"; 2],
            &["Water Energy"; 2],
        ),
    ] {
        let mut pos = two_prize("Mamoswine", "Jellicent ex");
        pos.board[0] = mon("Mamoswine", energy);
        let mut g = pos.game();
        g.act(ATTACK_1);
        for (i, &name) in payment.iter().enumerate() {
            assert_eq!(g.view().remaining_energy_units, Some(2 - i as u8));
            assert!(!g.legal(Action::Done));
            g.act(choose(name));
        }
        if payment.len() == 1 {
            assert_eq!(g.view().remaining_energy_units, Some(0));
            g.act(Action::Done);
        }
        assert_eq!(g.damage(OPP), 200);
        assert_eq!(g.view().active_seat, Seat::P1);
        assert_eq!(g.energy(0), ids(left));
    }
}

#[test]
fn knocking_out_jellicent_ex_takes_two_prizes() {
    let hp = def_of("Jellicent ex").hp;
    let mut pos = two_prize("Mamoswine", "Jellicent ex");
    pos.board[0] = mon("Mamoswine", &["Ignition Energy"]);
    pos.board[OPP] = mon("Jellicent ex", &[]).dmg(hp - 10);
    pos.board[OPP_BENCH] = mon("Frillish", &[]);
    let mut g = pos.game();
    let outcome = prizeline_core::MatchOutcome::Winner(Seat::P0);
    assert_eq!(
        g.act(ATTACK_0),
        StepOutcome::Terminal { outcome },
        "both of P0's two prizes"
    );
}

#[test]
fn brave_bangle_and_maximum_belt_boost_only_against_an_ex() {
    for (tool, bonus, rule_box_bonus) in [("Brave Bangle", 30, 0), ("Maximum Belt", 50, 50)] {
        let hit = |attacker: SettledBoardSlot<'static>, defender: &str| {
            let mut g = Position::vs(attacker.tools(&[tool]), mon(defender, &[])).game();
            g.act(ATTACK_0);
            g.damage(OPP)
        };
        assert_eq!(
            hit(mon("Rellor", &["Psychic Energy"]), "Mega Kangaskhan ex"),
            30 + bonus,
            "{tool}"
        );
        assert_eq!(
            hit(mon("Rellor", &["Psychic Energy"]), "Dhelmise"),
            30,
            "{tool}"
        );
        assert_eq!(
            hit(
                mon("Tapu Koko ex", &["Lightning Energy"; 2]),
                "Mega Kangaskhan ex"
            ),
            60 + rule_box_bonus,
            "{tool} on a Rule Box host"
        );
    }
}

#[test]
fn counter_gain_discounts_one_colorless_only_while_behind_on_prizes_taken() {
    let position = |energy: &[&str], prizes: [usize; 2]| {
        let froslass = mon("Froslass", energy)
            .under(&["Snorunt"])
            .tools(&["Counter Gain"]);
        let mut pos = Position::vs(froslass, pmon("JTG 70", &[]));
        pos.prizes = prizes.map(|n| vec![pos.filler; n]);
        pos
    };
    for (prizes, legal) in [
        ([6, 6], false),
        ([6, 5], true),
        ([4, 5], false),
        ([2, 1], true),
    ] {
        assert_eq!(
            position(&["Water Energy"], prizes).game().legal(ATTACK_0),
            legal,
            "prizes left {prizes:?}"
        );
    }
    let g = position(&[], [6, 1]).game();
    assert!(!g.legal(ATTACK_0));
    use prizeline_core::EnergyCost;
    let cost = g
        .state
        .effective_attack_cost(&g.spec, 0, EnergyCost::single(Element::Water, 1, 1));
    assert_eq!(cost, EnergyCost::single(Element::Water, 1, 0));
    let mut g = position(&["Water Energy"], [6, 5]).game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 60);
}

const AMULET_DECK_TOP: [&str; 4] = ["Rellor", "Ultra Ball", "Hassel", "Lucian"];

/// Fan Rotom attacks an Amulet of Hope Hoothoot (Rellor benched) under `stadium`.
fn amulet_position(stadium: &str) -> Position<'static> {
    let mut pos = Position::vs(
        mon("Fan Rotom", &["Psychic Energy"]),
        mon("Hoothoot", &[]).tools(&["Amulet of Hope"]),
    );
    pos.run_seed = 23;
    pos.board[OPP_BENCH] = mon("Rellor", &[]);
    pos.deck[1] = cards(&AMULET_DECK_TOP);
    pos.stadium = Some((card(stadium), Seat::P0));
    pos
}

#[test]
fn amulet_of_hope_searches_up_to_three_when_its_holder_is_knocked_out_by_an_attack() {
    let mut g = amulet_position("Community Center").game();
    let opp_deck = g.opp_view().own_deck_len;
    g.act(ATTACK_0);
    g.settle();
    assert_eq!(g.state.chooser(), Seat::P1);
    assert!(g.legal(choose("Rellor")) && g.legal(choose("Ultra Ball")));
    for name in ["Rellor", "Ultra Ball", "Hassel"] {
        g.act_p1(choose(name));
    }
    g.settle();
    let ov = g.opp_view();
    assert_eq!(
        sorted(ov.own_hand.clone()),
        ids(&["Rellor", "Ultra Ball", "Hassel"])
    );
    assert_eq!(ov.own_deck_len, opp_deck - 3);
    assert!(ov.own_discard.contains(&id("Amulet of Hope")));
}

#[test]
fn amulet_of_hope_may_take_fewer_cards() {
    let mut g = amulet_position("Community Center").game();
    let opp_deck = g.opp_view().own_deck_len;
    g.act(ATTACK_0);
    g.settle();
    g.act_p1(choose("Lucian"));
    assert!(g.legal(Action::Done));
    g.act_p1(Action::Done);
    g.settle();
    assert_eq!(g.opp_view().own_hand, [id("Lucian")]);
    assert_eq!(g.opp_view().own_deck_len, opp_deck - 1);
}

#[test]
fn amulet_of_hope_stays_silent_without_a_knock_out_and_lively_stadium_adds_basic_hp() {
    let mut g = amulet_position("Lively Stadium").game();
    assert_eq!(g.state.effective_hp(&g.spec, 0), 100);
    assert_eq!(g.state.effective_hp(&g.spec, OPP), 100);
    assert_eq!(
        g.state.effective_hp(&g.spec, OPP_BENCH),
        30 + g.spec.def(id("Rellor")).hp
    );
    let opp_deck = g.opp_view().own_deck_len;
    g.act(ATTACK_0);
    g.settle();
    assert_eq!(g.damage(OPP), 70);
    assert_eq!(g.state.active_seat(), Seat::P1);
    assert_eq!(
        g.opp_view().own_deck_len,
        opp_deck - 1,
        "only the turn draw"
    );
    assert_eq!(g.opp_view().own_hand, [id(AMULET_DECK_TOP[0])]);
    assert_eq!(g.tools(OPP), [id("Amulet of Hope")]);
}

/// Hoothoot (Fan Rotom benched) vs Noctowl (Hoothoot benched).
fn owl_position() -> Position<'static> {
    let mut pos = Position::vs(mon("Hoothoot", &[]), pmon("SCR 115", &[]));
    pos.run_seed = 23;
    pos.board[OWN_BENCH] = mon("Fan Rotom", &[]);
    pos.board[OPP_BENCH] = mon("Hoothoot", &[]);
    pos
}

#[test]
fn lively_stadium_skips_evolved_creatures_and_ends_when_replaced() {
    let mut pos = owl_position();
    pos.hand[0] = cards(&["Lively Stadium"]);
    let mut g = pos.game();
    assert_eq!(g.state.effective_hp(&g.spec, 0), 70);
    g.act(play("Lively Stadium"));
    assert_eq!(g.state.effective_hp(&g.spec, 0), 100);
    assert_eq!(g.state.effective_hp(&g.spec, OWN_BENCH), 100);
    assert_eq!(g.state.effective_hp(&g.spec, OPP), 100, "Stage 1 unchanged");
    assert_eq!(
        g.state.effective_hp(&g.spec, OPP_BENCH),
        100,
        "opposing Basics too"
    );
    pos.hand[0] = cards(&["Community Center"]);
    pos.stadium = Some((card("Lively Stadium"), Seat::P1));
    let mut g = pos.game();
    assert_eq!(g.state.effective_hp(&g.spec, 0), 100);
    g.act(play("Community Center"));
    assert_eq!(g.state.effective_hp(&g.spec, 0), 70);
}

fn center(supporter_played: bool, damages: [u16; 3]) -> Game {
    let mut pos = owl_position();
    for (slot, damage) in [0, OWN_BENCH, OPP].into_iter().zip(damages) {
        pos.board[slot].damage = damage;
    }
    pos.stadium = Some((card("Community Center"), Seat::P1));
    if supporter_played {
        pos.flags[0] |= prizeline_core::state::SEAT_FLAG_SUPPORTER_PLAYED;
    }
    pos.game()
}

#[test]
fn community_center_needs_a_supporter_this_turn_and_a_damaged_creature() {
    assert!(!center(false, [30, 10, 0]).legal(STADIUM_ACTION));
    assert!(!center(true, [0, 0, 30]).legal(STADIUM_ACTION));
    assert!(center(true, [0, 10, 0]).legal(STADIUM_ACTION));
}

#[test]
fn community_center_heals_ten_from_each_own_creature_once_per_turn() {
    let mut g = center(true, [30, 10, 40]);
    g.act(STADIUM_ACTION);
    assert_eq!(g.view().phase, Phase::Main);
    assert_eq!(
        [g.damage(0), g.damage(OWN_BENCH), g.damage(OPP)],
        [20, 0, 40]
    );
    assert!(!g.legal(STADIUM_ACTION));
}

#[test]
fn community_center_unlocks_after_playing_a_supporter_from_hand() {
    let mut pos = owl_position();
    pos.board[OWN_BENCH] = SettledBoardSlot::default();
    pos.board[0].damage = 20;
    pos.hand[0] = cards(&["Tyme", "Fan Rotom"]);
    pos.stadium = Some((card("Community Center"), Seat::P0));
    let mut g = pos.game();
    assert!(!g.legal(STADIUM_ACTION));
    g.act(play("Tyme"));
    g.act(choose("Fan Rotom"));
    g.act_p1(Action::GuessHp { hp: 0 });
    assert!(g.legal(STADIUM_ACTION));
    g.act(STADIUM_ACTION);
    assert_eq!(g.damage(0), 10);
}

fn factory_game(deck: &[&str], hand: &[&str]) -> Game {
    let mut pos = Position::vs(mon("Rellor", &[]), pmon("JTG 70", &[]));
    pos.run_seed = 29;
    pos.pad = Pad::Discard;
    pos.deck[0] = cards(deck);
    pos.hand[0] = cards(hand);
    pos.stadium = Some((card("Team Rocket's Factory"), Seat::P1));
    pos.game()
}

fn play_petrel(g: &mut Game, take: Option<&str>) {
    g.act(play("Team Rocket's Petrel"));
    g.act(take.map_or(Action::Done, choose));
    g.settle();
    assert_eq!(g.view().phase, Phase::Main);
}

#[test]
fn team_rockets_factory_needs_a_team_rocket_supporter_played_this_turn() {
    let mut g = factory_game(
        &["Ultra Ball", "Hassel", "Lucian", "Rellor"],
        &["Black Belt's Training", "Team Rocket's Petrel"],
    );
    assert!(!g.legal(STADIUM_ACTION));
    let mut other = g.fork();
    other.act(play("Black Belt's Training"));
    assert!(
        !other.legal(STADIUM_ACTION),
        "a non-Rocket Supporter does not unlock it"
    );
    play_petrel(&mut g, None);
    assert!(g.legal(STADIUM_ACTION));
    let (hand, deck) = (g.hand().len(), g.deck_len());
    g.act(STADIUM_ACTION);
    assert_eq!(g.view().phase, Phase::Main);
    assert_eq!((g.hand().len(), g.deck_len()), (hand + 2, deck - 2));
    assert!(!g.legal(STADIUM_ACTION));
}

#[test]
fn team_rockets_factory_draws_what_is_left_and_is_unusable_on_an_empty_deck() {
    let mut g = factory_game(&["Ultra Ball", "Hassel"], &["Team Rocket's Petrel"]);
    play_petrel(&mut g, Some("Ultra Ball"));
    assert_eq!(g.deck_len(), 1);
    g.act(STADIUM_ACTION);
    assert_eq!(g.deck_len(), 0);
    assert_eq!(sorted(g.hand()), ids(&["Ultra Ball", "Hassel"]));
    let mut g = factory_game(&["Ultra Ball"], &["Team Rocket's Petrel"]);
    play_petrel(&mut g, Some("Ultra Ball"));
    assert_eq!(g.deck_len(), 0);
    assert!(!g.legal(STADIUM_ACTION));
}

#[test]
fn nighttime_mine_adds_one_colorless_to_tera_attacks_only() {
    for (owner, energy, tera_can_attack) in [
        (None, 1, true),
        (Some(Seat::P1), 1, false),
        (Some(Seat::P0), 2, true),
    ] {
        let mut pos = Position::vs(
            mon("Wellspring Mask Ogerpon ex", &vec!["Water Energy"; energy]),
            pmon("JTG 70", &[]),
        );
        pos.stadium = owner.map(|o| (card("Nighttime Mine"), o));
        assert_eq!(
            pos.game().legal(ATTACK_0),
            tera_can_attack,
            "{owner:?} {energy}"
        );
    }
    let mut pos = Position::vs(mon("Rellor", &["Grass Energy"]), pmon("JTG 70", &[]));
    pos.stadium = Some((card("Nighttime Mine"), Seat::P0));
    assert!(pos.game().legal(ATTACK_0), "non-Tera attacks are untaxed");
}

#[test]
fn nighttime_mine_also_taxes_the_opponents_tera_attacks() {
    for (energy, can_attack) in [(1, false), (2, true)] {
        let mut pos = Position::vs(
            mon("Rellor", &[]),
            mon("Wellspring Mask Ogerpon ex", &vec!["Water Energy"; energy]),
        );
        pos.stadium = Some((card("Nighttime Mine"), Seat::P0));
        let mut g = pos.game();
        g.act(Action::EndTurn);
        g.settle();
        assert_eq!(g.state.chooser(), Seat::P1);
        assert_eq!(g.legal(ATTACK_0), can_attack, "{energy}");
    }
}

fn powerglass_game(on_bench: bool, discard: &[&str]) -> Game {
    let mut pos = Position::vs(mon("Rellor", &[]), pmon("JTG 70", &[]));
    pos.run_seed = 23;
    if on_bench {
        pos.board[OWN_BENCH] = pmon("DRI 78", &[]).tools(&["Powerglass"]);
    } else {
        pos.board[0] = pos.board[0].tools(&["Powerglass"]);
    }
    pos.discard[0] = cards(discard);
    pos.game()
}

#[test]
fn powerglass_may_attach_a_basic_energy_from_discard_to_its_active_host_at_turn_end() {
    let (decline, confirm) = (count(0), count(1));
    let mut g = powerglass_game(false, &["Ultra Ball", "Grass Energy", "Water Energy"]);
    g.act(Action::EndTurn);
    assert_eq!(g.legal_actions(), [decline, confirm]);
    let mut declined = g.fork();
    g.act(confirm);
    assert!(!g.legal(choose("Ultra Ball")) && !g.legal(Action::Done));
    g.act(choose("Water Energy"));
    g.settle();
    assert_eq!(g.state.chooser(), Seat::P1);
    assert_eq!(g.energy(0), [id("Water Energy")]);
    assert_eq!(sorted(g.discard()), ids(&["Ultra Ball", "Grass Energy"]));
    declined.act(decline);
    declined.settle();
    assert_eq!(declined.state.chooser(), Seat::P1);
    assert!(declined.energy(0).is_empty());
    assert_eq!(declined.discard().len(), 3);
}

#[test]
fn powerglass_does_nothing_on_the_bench_or_without_basic_energy_in_discard() {
    let special = crate::all_standard_cards()
        .iter()
        .find(|e| e.energy_kind == Some(prizeline_dsl::EnergyKind::Special))
        .unwrap()
        .canonical_name;
    for (on_bench, discard) in [
        (true, &["Grass Energy"][..]),
        (false, &["Ultra Ball", "Hassel"]),
        (false, &[special]),
    ] {
        let mut g = powerglass_game(on_bench, discard);
        g.act(Action::EndTurn);
        g.settle();
        assert_eq!(g.state.chooser(), Seat::P1, "{on_bench} {discard:?}");
        assert!(g.energy(0).is_empty());
        assert_eq!(g.discard().len(), discard.len());
    }
}

#[test]
fn binding_mochi_requires_an_attached_tool_and_poison_before_weakness() {
    for (tools, condition, expected) in [
        (&["Binding Mochi"][..], 0, 40),
        (&["Binding Mochi"], COND_BURNED, 40),
        (&[], COND_POISONED, 40),
        (&["Binding Mochi"], COND_POISONED, 120),
    ] {
        let zorua = mon("N's Zorua", &["Darkness Energy"])
            .tools(tools)
            .cond(condition);
        let mut g = Position::vs(zorua, pmon("JTG 70", &[])).game();
        g.act(ATTACK_0);
        assert_eq!(g.damage(OPP), expected);
    }
}
