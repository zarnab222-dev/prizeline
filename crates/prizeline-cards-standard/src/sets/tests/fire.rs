//! Fire Pokemon behavior.

use crate::test_harness::*;
use prizeline_core::ChanceSpec;

/// Turn-3 P0 Main against a bare Latias ex; P0's spare cards sit in the discard so `deck`
/// can model an empty or no-hit search.
fn vs_latias(active: SettledBoardSlot<'static>, hand: &[Card], deck: &[Card]) -> Game {
    let mut pos = Position::vs(active, mon("Latias ex", &[]));
    pos.run_seed = 1;
    pos.pad = Pad::Discard;
    pos.hand[0] = hand.to_vec();
    pos.deck = [deck.to_vec(), vec![pos.filler; 53]];
    pos.game()
}

/// Turn-3 P0 Main against Mega Charizard Y ex. P0's unlisted cards are Firebreather
/// (a non-Energy Supporter) in the discard, so discard-pile Energy counts stay exact.
fn vs_mega_y(active: SettledBoardSlot<'static>) -> Position<'static> {
    let mut pos = Position::vs(active, pmon("ASC 22", &[]));
    let opp_filler = card("Psychic Energy");
    pos.run_seed = 7;
    pos.pad = Pad::Discard;
    pos.filler = printed("PFL 89");
    pos.opp_filler = Some(opp_filler);
    pos.prizes = [vec![pos.filler; 6], vec![opp_filler; 6]];
    pos.deck[1] = vec![opp_filler; 20];
    // The opposing list needs a Basic creature even when its board is all evolved.
    pos.discard[1] = vec![printed("ASC 20")];
    pos
}

const MEGA_X: &str = "PFL 13";
const MEGA_Y: &str = "ASC 22";

#[test]
fn charmander_and_charmeleon_have_distinct_costs_and_can_evolve_in_play() {
    let charmeleon = [card("Charmeleon")];
    let mut g = vs_latias(pmon("ASC 20", &["Fire Energy"]), &charmeleon, &[]);
    assert!(!g.legal(ATTACK_0));
    g.act(evolve("Charmeleon", 0));
    assert_eq!(g.slot(0).under_evolutions, [pid("ASC", "20")]);
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 40);

    let mut g = vs_latias(pmon("ASC 20", &["Fire Energy", "Psychic Energy"]), &[], &[]);
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 30);
    let mut g = vs_latias(pmon("ASC 20", &["Psychic Energy"; 2]), &charmeleon, &[]);
    assert!(!g.legal(ATTACK_0));
    g.act(evolve("Charmeleon", 0));
    assert!(!g.legal(ATTACK_0));
}

#[test]
fn charcadet_printings_attack_with_different_damage_and_chance_and_both_evolve_into_ceruledge() {
    let mut g = vs_latias(pmon("SSP 32", &["Fire Energy"]), &[], &[]);
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 20);
    for (heads, expected) in [(false, 0), (true, 40)] {
        let mut g = vs_latias(pmon("PBL 11", &["Fire Energy"]), &[], &[]);
        assert_eq!(
            g.act(ATTACK_0),
            StepOutcome::Chance {
                spec: ChanceSpec::FairCoin,
                outcomes: 2
            }
        );
        g.flip(heads);
        assert_eq!(g.damage(OPP), expected);
    }
    for charcadet in ["SSP 32", "PBL 11"] {
        let g = vs_latias(
            pmon(charcadet, &["Psychic Energy"]),
            &[card("Ceruledge ex")],
            &[],
        );
        assert!(!g.legal(ATTACK_0));
        assert!(g.legal(evolve("Ceruledge ex", 0)), "{charcadet}");
    }
}

#[test]
fn firebreather_reveals_only_chosen_basic_fire_then_shuffles_even_when_declined() {
    let fb = printed("PFL 89");
    let mut deck = vec![card("Fire Energy"); 8];
    deck.extend([
        printed("SSP 32"),
        card("Psychic Energy"),
        card("Ignition Energy"),
    ]);
    for n in [0, 3, 7] {
        let mut g = vs_latias(pmon("SSP 32", &[]), &[fb, fb], &deck);
        let mut outcome = g.act(play_card(fb));
        for _ in 0..n {
            assert_eq!(g.legal_actions(), [Action::Done, choose("Fire Energy")]);
            outcome = g.act(choose("Fire Energy"));
        }
        if n < 7 {
            outcome = g.act(Action::Done);
        }
        assert!(matches!(outcome, StepOutcome::Chance {
            spec: ChanceSpec::MacroShuffle { seat: Seat::P0, pile_len }, ..
        } if usize::from(pile_len) == deck.len() - n));
        g.shuffle();
        assert_eq!(g.hand().len(), 1 + n);
        assert_eq!(
            g.hand().iter().filter(|&&c| c == id("Fire Energy")).count(),
            n
        );
        assert_eq!(usize::from(g.deck_len()), deck.len() - n);
        assert!(!g.legal(play_card(fb)));
        assert_eq!(g.revealed(), vec![id("Fire Energy"); n]);
    }
}

#[test]
fn firebreather_needs_a_nonempty_deck_but_no_public_guarantee_of_a_hit() {
    let fb = printed("PFL 89");
    assert!(!vs_latias(pmon("SSP 32", &[]), &[fb], &[]).legal(play_card(fb)));
    let deck = [printed("SSP 32"), card("Psychic Energy")];
    let mut g = vs_latias(pmon("SSP 32", &[]), &[fb], &deck);
    g.act(play_card(fb));
    assert_eq!(g.legal_actions(), [Action::Done]);
    g.act(Action::Done);
    g.shuffle();
    assert_eq!(g.view().phase, Phase::Main);
    assert!(g.hand().is_empty());
    assert_eq!(g.deck_len(), 2);
}

#[test]
fn agile_charmander_retreats_free_only_without_energy_and_evolves_like_its_reprint() {
    let with_bench = |energy: &[&str]| {
        let mut pos = vs_mega_y(pmon("PFL 11", energy));
        pos.board[1] = pmon("SSP 32", &[]);
        pos.game()
    };
    let mut g = with_bench(&[]);
    g.act(retreat(1));
    assert_eq!(g.view().phase, Phase::Main);
    assert_eq!(g.slot_def(0), Some(pid("SSP", "32")));
    assert_eq!(g.slot_def(1), Some(pid("PFL", "11")));
    // One attached Energy restores the printed cost of two, which one card cannot pay.
    assert!(!with_bench(&["Fire Energy"]).legal(retreat(1)));
    assert!(with_bench(&["Fire Energy"; 2]).legal(retreat(1)));

    let mut pos = vs_mega_y(pmon("PFL 11", &["Fire Energy"]));
    pos.hand[0] = cards(&["Charmeleon"]);
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 20);
    let mut g = pos.game();
    g.act(evolve("Charmeleon", 0));
    assert_eq!(g.slot(0).under_evolutions, [pid("PFL", "11")]);
}

#[test]
fn inferno_x_discards_chosen_fire_from_any_own_slot_and_scores_ninety_each() {
    let fire = id("Fire Energy");
    let mut pos = vs_mega_y(
        pmon(MEGA_X, &["Fire Energy", "Fire Energy", "Psychic Energy"])
            .under(&["Charmander", "Charmeleon"]),
    );
    pos.board[1] = pmon("PFL 11", &["Fire Energy", "Psychic Energy"]);
    pos.board[2] = mon("Yanma", &["Psychic Energy"]);
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert_eq!(g.legal_actions().len(), 3);
    assert_eq!(
        (g.slot_choices(), g.legal(Action::Done)),
        (vec![0, 1], true)
    );
    for slot in [0, 1, 0] {
        g.act(target(slot));
    }
    // Every Fire is gone, so the loop closes on its own and the Psychic stays put.
    assert_eq!(g.view().phase, Phase::Main, "{:?}", g.legal_actions());
    assert_eq!(g.damage(OPP), 270);
    for slot in 0..3 {
        assert_eq!(g.energy(slot), [id("Psychic Energy")]);
    }
    assert_eq!(g.discard().iter().filter(|&&c| c == fire).count(), 3);
    for picks in [0u16, 1] {
        let mut g = pos.game();
        g.act(ATTACK_0);
        for _ in 0..picks {
            g.act(target(1));
        }
        g.act(Action::Done);
        assert_eq!(g.view().phase, Phase::Main);
        assert_eq!(g.damage(OPP), 90 * picks);
        assert_eq!(g.energy(0).len(), 3);
    }
}

#[test]
fn explosion_y_pays_three_units_with_one_ignition_card_and_snipes_without_bench_wr() {
    let (fire, ignition) = (id("Fire Energy"), id("Ignition Energy"));
    let mega_y = |energy: &[&str]| pmon(MEGA_Y, energy).under(&["Charmander", "Charmeleon"]);
    let pool = crate::compile_standard_card_pool().unwrap();
    let fire_weak = pool
        .card_defs
        .iter()
        .find(|d| d.weakness == Some(Element::Fire) && d.hp > 280)
        .expect("a Fire-weak creature that survives 280")
        .id;
    // Ignition Energy alone pays all three units on an Evolution host.
    let mut pos = vs_mega_y(mega_y(&["Fire Energy", "Fire Energy", "Ignition Energy"]));
    pos.board[OPP_BENCH] = slot_card((fire_weak, 0), &[]);
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert_eq!(g.legal_actions(), [target(OPP), target(OPP_BENCH)]);
    g.act(target(OPP_BENCH));
    assert_eq!(g.view().remaining_energy_units, Some(3));
    assert_eq!(g.legal_actions().len(), 2);
    assert_eq!(g.choices(), sorted(vec![fire, ignition]));
    g.act(choose_def(ignition));
    assert_eq!(g.view().remaining_energy_units, Some(0));
    g.act(Action::Done);
    assert_eq!(g.view().phase, Phase::Main);
    assert_eq!((g.damage(OPP_BENCH), g.damage(OPP)), (280, 0));
    assert_eq!(g.energy(0), [fire, fire]);
    assert!(g.discard().contains(&ignition));

    // Three single-unit cards close the payment without a Done prompt.
    let mut g = vs_mega_y(mega_y(&["Fire Energy"; 3])).game();
    g.act(ATTACK_0);
    assert_eq!(g.legal_actions(), [target(OPP)]);
    g.act(target(OPP));
    g.act(choose_def(fire));
    assert_eq!(g.view().remaining_energy_units, Some(2));
    g.act(choose_def(fire));
    g.act(choose_def(fire));
    assert_eq!(g.damage(OPP), 280);
    assert!(g.energy(0).is_empty());

    // Two units can never reach the three-unit cost.
    assert!(
        !vs_mega_y(mega_y(&["Fire Energy"; 2]))
            .game()
            .legal(ATTACK_0)
    );
}

#[test]
fn explosion_y_commits_energy_before_hawluchas_survival_flip() {
    // ASC/22 vs ASC/116. Compendium 2002 separates declaration from removal.
    use prizeline_core::SimulationVersion::{Legacy, V2};

    let energy = ["Fire Energy", "Fire Energy", "Water Energy", "Metal Energy"];
    let mut pos = Position::vs(
        pmon(MEGA_Y, &energy).under(&["Charmander", "Charmeleon"]),
        pmon("ASC 116", &[]),
    );
    pos.board[OPP_BENCH] = pmon("DLR 9", &[]);
    for version in [Legacy, V2] {
        let mut g = pos.game_with_version(version);
        g.act(ATTACK_0);
        g.act(target(OPP));
        for name in &energy[..3] {
            assert!(!g.legal(Action::Done));
            g.act(choose(name));
        }
        assert_eq!(g.view().phase, Phase::AwaitChance);
        assert_eq!(g.damage(OPP), 0);
        assert_eq!(g.energy(0).len(), 4);
        let payment = ids(&energy[..3]);
        assert_eq!(g.view().group_selection, payment);
        assert_eq!(g.opp_view().group_selection, payment);
        let mut tails = g.fork();
        g.chance(1);
        tails.chance(0);
        assert_eq!(g.damage(OPP), 240);
        assert_eq!(tails.slot_def(OPP), None);
        for result in [g, tails] {
            assert_eq!(result.energy(0), [id("Metal Energy")]);
            assert_eq!(sorted(result.discard()), payment);
            assert!(result.view().group_selection.is_empty());
        }
    }
}

#[test]
fn explosion_y_cannot_damage_a_benched_tera_creature() {
    let mut pos = vs_mega_y(pmon(MEGA_Y, &["Fire Energy"; 3]).under(&["Charmander", "Charmeleon"]));
    pos.board[OPP_BENCH] = mon("Ceruledge ex", &[]).under(&["Charcadet"]);
    let mut g = pos.game();
    g.act(ATTACK_0);
    g.act(target(OPP_BENCH));
    for _ in 0..3 {
        g.act(choose("Fire Energy"));
    }
    assert_eq!(g.view().phase, Phase::Main);
    assert_eq!((g.damage(OPP_BENCH), g.damage(OPP)), (0, 0));
}

#[test]
fn oricorio_attaches_basic_fire_to_benched_fire_as_often_as_a_fire_mega_allows() {
    let fire = id("Fire Energy");
    let mega_x = pmon(MEGA_X, &[]).under(&["Charmander", "Charmeleon"]);
    let setup = |with_mega: bool| {
        let mut pos = vs_mega_y(mon("Oricorio ex", &[]));
        let bench = [mega_x, pmon("PFL 11", &[]), mon("Yanma", &[])];
        let bench = if with_mega { &bench[..] } else { &bench[1..] };
        pos.board[1..=bench.len()].copy_from_slice(bench);
        pos.hand[0] = cards(&[
            "Fire Energy",
            "Fire Energy",
            "Fire Energy",
            "Grass Energy",
            "Ignition Energy",
        ]);
        pos.game()
    };
    let attach_via = |g: &mut Game, source: usize, host: usize| {
        g.act(ability(source));
        if g.legal_actions() == [choose_def(fire)] {
            g.act(choose_def(fire));
        }
        let hosts = g.slot_choices();
        assert_eq!(g.legal_actions().len(), hosts.len());
        g.act(target(host));
        assert_eq!(g.view().phase, Phase::Main);
        hosts
    };
    assert!(!setup(false).legal(ability(0)));
    let mut g = setup(true);
    for host in [1, 2, 1] {
        assert_eq!(attach_via(&mut g, 0, host), [1, 2]);
    }
    assert_eq!(g.energy(1), [fire, fire]);
    assert_eq!(g.energy(2), [fire]);
    assert!(g.energy(0).is_empty() && g.energy(3).is_empty());
    // No Basic Fire left in hand: Grass and the Special Energy never qualify.
    assert!(!g.legal(ability(0)));

    // The Benched Fire Mega is itself a legal Fire recipient.
    let mut pos = vs_mega_y(mon("Oricorio ex", &[]));
    pos.board[1] = mega_x;
    pos.hand[0] = cards(&["Fire Energy"]);
    let mut g = pos.game();
    assert_eq!(attach_via(&mut g, 0, 1), [1]);
    assert_eq!(g.energy(1), [fire]);

    // A Fire Mega in the Active Spot still unlocks a Benched Oricorio ex.
    let mut pos = vs_mega_y(mega_x);
    pos.board[1] = mon("Oricorio ex", &[]);
    pos.board[2] = pmon("PFL 11", &[]);
    pos.hand[0] = cards(&["Fire Energy"]);
    let mut g = pos.game();
    assert_eq!(attach_via(&mut g, 1, 2), [1, 2]);

    // A non-Fire Mega does not unlock the Ability.
    let mut pos = vs_mega_y(mon("Oricorio ex", &[]));
    pos.board[1] = mon("Mega Audino ex", &[]);
    pos.board[2] = pmon("PFL 11", &[]);
    pos.hand[0] = cards(&["Fire Energy"]);
    assert!(!pos.game().legal(ability(0)));
}

#[test]
fn ceruledge_scales_with_discarded_energy_cards_and_strips_itself_after_its_big_hit() {
    let ceruledge = |energy: &[&str]| mon("Ceruledge ex", energy).under(&["Charcadet"]);
    let discard = [
        card("Fire Energy"),
        card("Psychic Energy"),
        card("Ignition Energy"),
        printed("PFL 89"),
    ];
    for (discard, expected) in [(&[][..], 30), (&discard[..], 90)] {
        let mut pos = vs_mega_y(ceruledge(&["Fire Energy"]));
        pos.discard[0] = discard.to_vec();
        let mut g = pos.game();
        g.act(ATTACK_0);
        assert_eq!(g.damage(OPP), expected);
        assert_eq!(g.energy(0), [id("Fire Energy")]);
    }
    let mut g = vs_mega_y(ceruledge(&[
        "Fire Energy",
        "Psychic Energy",
        "Metal Energy",
    ]))
    .game();
    g.act(ATTACK_1);
    assert_eq!(g.view().phase, Phase::Main);
    assert_eq!(g.damage(OPP), 280);
    assert!(g.energy(0).is_empty());
    let g = vs_mega_y(ceruledge(&[
        "Fire Energy",
        "Psychic Energy",
        "Psychic Energy",
    ]))
    .game();
    assert!(!g.legal(ATTACK_1));
}

#[test]
fn scorbunny_and_raboot_resolve_coin_flip_snipe_and_evolution() {
    for (heads, expected) in [(true, 30), (false, 0)] {
        let mut g = vs_mega_y(mon("Scorbunny", &["Fire Energy"])).game();
        g.act(ATTACK_0);
        g.flip(heads);
        assert_eq!(g.damage(OPP), expected);
    }
    let mut pos = vs_mega_y(mon("Scorbunny", &[]));
    pos.hand[0] = cards(&["Raboot"]);
    assert!(pos.game().legal(evolve("Raboot", 0)));
    let mut pos = vs_mega_y(mon("Raboot", &["Fire Energy"]).under(&["Scorbunny"]));
    pos.board[OPP_BENCH] = pmon("PFL 11", &[]);
    let mut g = pos.game();
    g.act(ATTACK_0);
    g.act(target(OPP_BENCH));
    assert_eq!((g.damage(OPP_BENCH), g.damage(OPP)), (40, 0));
}

/// Quilava / Gabite search their deck for one specific card, reveal it and shuffle once per
/// copy; a second copy may whiff (`Done`) but still shuffles.
#[test]
fn quilava_and_gabite_search_reveal_and_shuffle_once_per_copy() {
    for (source, base, target, other) in [
        (
            "Ethan's Quilava",
            "Ethan's Cyndaquil",
            "Ethan's Adventure",
            "Ethan's Typhlosion",
        ),
        (
            "Cynthia's Gabite",
            "Cynthia's Gible",
            "Cynthia's Garchomp ex",
            "Cynthia's Power Weight",
        ),
    ] {
        let mut pos = Position::vs(mon(base, &[]), mon("Frillish", &[]));
        pos.board[1] = mon(source, &[]).under(&[base]);
        pos.deck[0] = cards(&[target, other, "Lillie's Determination"]);
        pos.hand[0] = cards(&[source]);
        let mut g = pos.game();
        g.act(evolve(source, 0));
        g.act(ability(0));
        assert_eq!(
            g.legal_actions(),
            [Action::Done, choose(target)],
            "{source}"
        );
        g.act(choose(target));
        assert_eq!(g.revealed(), [id(target)]);
        assert_eq!(g.hand(), [id(target)]);
        assert_eq!(g.settle(), 1);
        assert!(!g.legal(ability(0)));
        g.act(ability(1));
        assert_eq!(g.legal_actions(), [Action::Done]);
        g.act(Action::Done);
        assert_eq!(g.settle(), 1);
        assert_eq!(g.hand(), [id(target)]);
        assert!(!g.legal(ability(1)));
    }
}

/// Typhlosion's first attack adds 60 per Ethan's Adventure in its owner's discard only.
#[test]
fn typhlosion_counts_only_adventure_copies_in_its_owners_discard() {
    let quilava = |energy: &[&str]| mon("Ethan's Quilava", energy).under(&["Ethan's Cyndaquil"]);
    let discard = [
        "Lillie's Determination",
        "Ethan's Adventure",
        "Ethan's Adventure",
    ];
    for copies in 0..=2 {
        let mut pos = Position::vs(quilava(&["Fire Energy"]), mon("Mega Kangaskhan ex", &[]));
        pos.deck[0] = cards(&["Ethan's Adventure"]);
        pos.hand[0] = cards(&["Ethan's Typhlosion", "Ethan's Adventure"]);
        pos.discard = [cards(&discard[..=copies]), cards(&["Ethan's Adventure"])];
        let mut g = pos.game();
        g.act(evolve("Ethan's Typhlosion", 0));
        assert!(!g.legal(ATTACK_1));
        g.act(ATTACK_0);
        assert_eq!(g.damage(OPP), 40 + 60 * copies as u16);
    }
    let mut pos = Position::vs(
        quilava(&["Fire Energy", "Fire Energy", "Psychic Energy"]),
        mon("Mega Kangaskhan ex", &[]),
    );
    pos.hand[0] = cards(&["Ethan's Typhlosion"]);
    pos.discard[0] = cards(&discard);
    let mut g = pos.game();
    g.act(evolve("Ethan's Typhlosion", 0));
    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 160);
}

/// Victini boosts friendly Fire evolutions only (per copy, before Weakness).
#[test]
fn victini_stacks_before_weakness_for_friendly_fire_evolutions() {
    for (source, under, energy, target, expected) in [
        (
            "Ethan's Quilava",
            &["Ethan's Cyndaquil"][..],
            &["Fire Energy"; 2][..],
            "Cynthia's Roserade",
            120,
        ),
        (
            "Victini",
            &[][..],
            &["Fire Energy"; 2][..],
            "Cynthia's Roserade",
            60,
        ),
        (
            "Cynthia's Gabite",
            &["Cynthia's Gible"][..],
            &["Fighting Energy"][..],
            "Cynthia's Garchomp ex",
            40,
        ),
    ] {
        let attacker = if source == "Victini" {
            pmon("SSP 21", energy).under(under)
        } else {
            mon(source, energy).under(under)
        };
        let mut pos = Position::vs(attacker, mon(target, &[]));
        pos.board[1] = pmon("SSP 21", &[]);
        pos.board[2] = pmon("SSP 21", &[]);
        pos.board[OPP_BENCH] = pmon("SSP 21", &[]);
        let mut g = pos.game();
        g.act(ATTACK_0);
        assert_eq!(g.damage(OPP), expected, "{source}");
    }
}

/// Ember: 30 damage, then exactly one attached Energy (any type) is discarded.
#[test]
fn cyndaquil_ember_hits_for_30_and_discards_exactly_one_attached_energy() {
    for (energy, pick, kept) in [
        (&["Fire Energy"][..], "Fire Energy", &[][..]),
        (
            &["Fire Energy", "Psychic Energy"][..],
            "Psychic Energy",
            &["Fire Energy"][..],
        ),
        (&["Fire Energy"; 2][..], "Fire Energy", &["Fire Energy"][..]),
    ] {
        let mut g = Position::vs(
            mon("Ethan's Cyndaquil", energy),
            mon("Mega Kangaskhan ex", &[]),
        )
        .game();
        g.act(ATTACK_0);
        assert_eq!(g.view().phase, Phase::AwaitPrompt);
        let mut options = ids(energy);
        options.dedup();
        assert_eq!(g.legal_actions().len(), options.len());
        assert_eq!(g.choices(), options);
        g.act(choose(pick));
        assert_eq!(g.damage(OPP), 30);
        assert_eq!(g.energy(0), ids(kept));
        assert_eq!(g.discard(), [id(pick)]);
        assert_eq!(g.view().active_seat, Seat::P1);
    }
    assert!(
        !Position::vs(
            mon("Ethan's Cyndaquil", &[]),
            mon("Mega Kangaskhan ex", &[])
        )
        .game()
        .legal(ATTACK_0)
    );
}

fn vs_mega_gengar(active: SettledBoardSlot<'static>) -> Position<'static> {
    Position::vs(
        active,
        mon("Mega Gengar ex", &[]).under(&["Haunter", "Gastly"]),
    )
}

/// Chandelure (TWM 38) evolves from Lampent; Alluring Light makes both players draw a card
/// once per turn; Mind Ruler scales with the opponent's hand.
#[test]
fn chandelure_alluring_light_draws_for_both_players_once_and_mind_ruler_scales_with_their_hand() {
    let mut pos = vs_mega_gengar(pmon("WHT 17", &[]).under(&["Litwick"]));
    pos.hand[0] = cards(&["Chandelure"]);
    pos.game().act(evolve("Chandelure", 0));
    let chandelure = || mon("Chandelure", &["Fire Energy"]).under(&["Lampent", "Litwick"]);
    let mut pos = vs_mega_gengar(chandelure());
    pos.hand[1] = cards(&["Litwick"; 3]);
    let mut g = pos.game();
    let (own_deck, opp_deck) = (g.deck_len(), g.view().opp_deck_len);
    g.act(ability(0));
    g.settle();
    let v = g.view();
    assert_eq!((v.own_hand.len(), v.opp_hand_len), (1, 4));
    assert_eq!(
        (v.own_deck_len, v.opp_deck_len),
        (own_deck - 1, opp_deck - 1)
    );
    assert!(!g.legal(ability(0)));
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 120);
    let mut g = vs_mega_gengar(chandelure()).game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 0, "an empty opposing hand scores nothing");
}

/// Cinderace (MEG 28): Turbo Flare hits for 50 then attaches up to three Basic Energy from
/// the deck to Benched Pokemon in any split, then shuffles once.
#[test]
fn cinderace_turbo_flare_hits_then_splits_up_to_three_basic_energy_across_the_bench() {
    let mut pos = vs_mega_gengar(pmon("MEG 28", &["Fire Energy"]).under(&["Raboot", "Scorbunny"]));
    pos.board[1] = pmon("PBL 36", &[]);
    pos.board[2] = mon("Scorbunny", &[]);
    pos.deck[0] = cards(&["Fire Energy", "Darkness Energy", "Lampent"]);
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 50);
    assert!(!g.legal(choose_def(pid("WHT", "17"))));
    assert!(g.legal(Action::Done), "up to three: zero is allowed");
    for (energy, host) in [
        ("Fire Energy", 1),
        ("Darkness Energy", 1),
        ("Psychic Energy", 2),
    ] {
        g.act(choose(energy));
        assert!(!g.legal(target(0)), "Active cannot receive");
        assert!(g.legal(target(1)) && g.legal(target(2)));
        g.act(target(host));
    }
    assert_eq!(g.settle(), 1);
    assert_eq!(g.state.phase(), Phase::Main);
    assert_eq!(g.energy(1), ids(&["Fire Energy", "Darkness Energy"]));
    assert_eq!(g.energy(2), [id("Psychic Energy")]);
    assert_eq!(g.energy(0), [id("Fire Energy")]);
}

/// Cinderace (MEG 28) may be placed as the starting Active; Chandelure (Stage 2) may not.
#[test]
fn cinderace_can_start_as_active_but_chandelure_cannot() {
    use prizeline_core::{FormatConfig, MatchSpec, MatchState};
    let pool = crate::compile_standard_card_pool().unwrap();
    let deck: Vec<CardDefId> = [
        vec![pid("PBL", "36"); 4],
        vec![pid("MEG", "28"); 28],
        vec![id("Chandelure"); 28],
    ]
    .concat();
    let spec = MatchSpec::with_predicates(
        FormatConfig::STANDARD_2026_02,
        pool.card_defs,
        pool.programs,
        pool.predicates,
        &deck,
        &deck,
    )
    .unwrap();
    let mut st = MatchState::new_initial(&spec, 1, 0, Seat::P0);
    st.advance(&spec);
    while st.phase() == Phase::AwaitChance {
        st.apply_chance(&spec, 0).unwrap();
    }
    let hand = st.player_view(&spec, st.chooser()).own_hand;
    let legal = st.legal_actions(&spec);
    let place = |def_id| Action::SetupPlaceActive { def_id };
    assert!(
        hand.contains(&pid("MEG", "28")) && hand.contains(&id("Chandelure")),
        "{hand:?}"
    );
    assert!(legal.contains(&place(pid("MEG", "28"))));
    assert!(!legal.contains(&place(id("Chandelure"))));
}

#[test]
fn charmeleon_evolves_from_every_charmander_printing() {
    for printing in ["ASC 20", "MEP 38", "PFL 11"] {
        let mut g = vs_latias(pmon(printing, &[]), &cards(&["Charmeleon"]), &[]);
        g.act(evolve("Charmeleon", 0));
        assert_eq!(
            g.slot(0).under_evolutions,
            [printed(printing).0],
            "{printing}"
        );
    }
}

#[test]
fn scalding_steam_is_per_active_copy_and_cyclone_moves_energy_after_damage() {
    let energy = ["Fire Energy", "Fire Energy", "Enriching Energy"];
    let mut pos = Position::vs(pmon("JTG 31", &energy), mon("Mega Audino ex", &[]));
    pos.board[1] = pmon("JTG 31", &[]);
    let mut g = pos.game();
    assert!(!g.legal(ability(1)));
    g.act(ability(0));
    assert_eq!(g.conditions(OPP), COND_BURNED);
    assert!(!g.legal(ability(0)));
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 160);
    assert!(!g.legal(Action::Done));
    g.act(choose("Enriching Energy"));
    g.act(target(1));
    assert_eq!(g.energy(0), [id("Fire Energy"); 2]);
    assert_eq!(g.energy(1), [id("Enriching Energy")]);

    let mut g = Position::vs(pmon("JTG 31", &energy), mon("Mega Audino ex", &[])).game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 160);
    assert_eq!(
        g.energy(0).len(),
        3,
        "no Benched creature to receive the Energy"
    );
}

#[test]
fn ethans_ho_oh_ex_golden_flame_is_once_per_copy_onto_a_benched_ethans_creature() {
    let mut pos = Position::vs(mon("Ethan's Ho-Oh ex", &[]), mon("Makuhita", &[]));
    pos.board[1] = mon("Piplup", &[]);
    pos.hand[0] = cards(&["Fire Energy"; 4]);
    assert!(!pos.game().legal(ability(0)), "no Benched Ethan's creature");
    pos.board[2] = mon("Ethan's Ho-Oh ex", &[]);
    let mut g = pos.game();
    g.act(ability(0));
    assert_eq!(g.slot_choices(), [2], "only the Benched Ethan's creature");
    g.act(target(2));
    assert!(
        !g.legal(Action::Done),
        "at least one Fire Energy once activated"
    );
    g.act(choose("Fire Energy"));
    g.act(choose("Fire Energy"));
    g.settle();
    assert_eq!(g.energy(2).len(), 2);
    assert!(!g.legal(ability(0)), "once per turn for this copy");
    g.act(ability(2));
    assert_eq!(g.slot_choices(), [2]);
    g.act(target(2));
    g.act(choose("Fire Energy"));
    if g.legal(Action::Done) {
        g.act(Action::Done);
    }
    g.settle();
    assert_eq!(
        g.energy(2).len(),
        3,
        "a second copy may activate the same turn"
    );
    assert_eq!(g.hand(), [id("Fire Energy")]);
}

#[test]
fn ethans_ho_oh_ex_shining_feather_heals_50_from_every_friendly_creature() {
    let mut pos = Position::vs(
        mon("Ethan's Ho-Oh ex", &["Fire Energy"; 4]).dmg(70),
        mon("Mega Kangaskhan ex", &[]),
    );
    pos.board[1] = mon("Piplup", &[]).dmg(30);
    pos.board[2] = mon("Ethan's Ho-Oh ex", &[]);
    pos.board[OPP_BENCH] = mon("Makuhita", &[]).dmg(20);
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 160);
    assert_eq!(
        (g.damage(0), g.damage(1), g.damage(2), g.damage(OPP_BENCH)),
        (20, 0, 0, 20)
    );
}

#[test]
fn ethans_adventure_fetches_up_to_three_ethans_creatures_or_basic_fire_publicly() {
    let mut pos = Position::vs(mon("Piplup", &[]), mon("Makuhita", &[]));
    pos.hand[0] = cards(&["Ethan's Adventure"]);
    pos.deck[0] = cards(&[
        "Piplup",
        "Ethan's Ho-Oh ex",
        "Metal Energy",
        "Fire Energy",
        "Ethan's Cyndaquil",
        "Fire Energy",
    ]);
    let mut g = pos.game();
    g.act(play("Ethan's Adventure"));
    assert_eq!(
        sorted(g.choices()),
        ids(&["Ethan's Cyndaquil", "Ethan's Ho-Oh ex", "Fire Energy"])
    );
    for name in ["Ethan's Ho-Oh ex", "Fire Energy", "Fire Energy"] {
        g.act(choose(name));
    }
    g.settle();
    let picked = ids(&["Ethan's Ho-Oh ex", "Fire Energy", "Fire Energy"]);
    assert_eq!(sorted(g.hand()), picked);
    assert_eq!(sorted(g.opp_view().opp_revealed_hand), picked);
}
