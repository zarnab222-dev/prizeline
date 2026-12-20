//! Lightning Pokemon behavior.

use crate::test_harness::*;

fn zeraora_thunder_raid(bench: &[&str]) -> Game {
    let energy = [
        "Lightning Energy",
        "Lightning Energy",
        "Lightning Energy",
        "Water Energy",
    ];
    let mut pos = Position::vs(pmon("DRI 78", &energy), mon("Iron Leaves ex", &[]));
    for (i, name) in bench.iter().enumerate() {
        pos.board[OPP_BENCH + i] = if *name == "Koraidon ex" {
            pmon("ASC 121", &[])
        } else {
            mon(name, &[])
        };
    }
    let mut g = pos.game();
    g.act(ATTACK_1);
    assert!(g.energy(0).is_empty(), "every attached Energy is discarded");
    assert_eq!(sorted(g.discard()), ids(&energy));
    g
}

#[test]
fn thunder_raid_offers_only_benched_ex_and_deals_210_there() {
    let mut g = zeraora_thunder_raid(&["Iron Crown ex", "Chien-Pao", "Koraidon ex"]);
    // Neither the Active ex nor the Benched non-ex is offered.
    assert_eq!(
        g.legal_actions(),
        [target(OPP_BENCH), target(OPP_BENCH + 2)]
    );
    let mut tera = g.fork();
    g.act(target(OPP_BENCH));
    assert_eq!(g.view().active_seat, Seat::P1);
    assert_eq!(
        (g.damage(OPP_BENCH), g.damage(OPP), g.damage(OPP_BENCH + 1)),
        (210, 0, 0)
    );
    // A Benched Tera ex is a legal target but its Bench shield still applies.
    tera.act(target(OPP_BENCH + 2));
    assert_eq!(tera.damage(OPP_BENCH + 2), 0);
}

#[test]
fn thunder_raid_still_discards_energy_without_a_benched_ex() {
    let g = zeraora_thunder_raid(&["Chien-Pao"]);
    assert_eq!(g.view().active_seat, Seat::P1);
    assert_eq!((g.damage(OPP), g.damage(OPP_BENCH)), (0, 0));
}

#[test]
fn zeraora_scratch_deals_20_and_keeps_energy() {
    let mut g = Position::vs(
        pmon("DRI 78", &["Water Energy"]),
        mon("Iron Leaves ex", &[]),
    )
    .game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 20);
    assert_eq!(g.energy(0), [id("Water Energy")]);
}

#[test]
fn tapu_koko_ex_adds_20_per_own_benched_creature_only_and_retreats_free() {
    let mut pos = Position::vs(
        mon("Tapu Koko ex", &["Lightning Energy"; 2]),
        mon("Raging Bolt ex", &[]),
    );
    pos.board[1..=2].fill(mon("Passimian", &[]));
    pos.board[OPP_BENCH..OPP_BENCH + 3].fill(mon("Passimian", &[]));
    let mut g = pos.game();
    g.act(ATTACK_0);
    // 60 + 2 own Benched x 20; the opponent's 3 Benched do not count.
    assert_eq!(g.damage(OPP), 100);

    pos.board[0] = mon("Tapu Koko ex", &[]);
    let mut g = pos.game();
    g.act(retreat(1));
    assert_eq!(g.slot_def(0), Some(id("Passimian")));
    assert_eq!(g.slot_def(1), Some(id("Tapu Koko ex")));
}

#[test]
fn mareep_thunder_wave_flips_after_damage_and_only_heads_paralyzes() {
    for (heads, condition) in [(false, 0), (true, COND_PARALYZED)] {
        let mut pos = Position::vs(
            mon("Mareep", &["Lightning Energy", "Water Energy"]),
            mon("Mega Kangaskhan ex", &[]),
        );
        pos.board[1] = mon("Mareep", &[]);
        pos.board[OPP_BENCH] = mon("Mega Kangaskhan ex", &[]);
        let mut g = pos.game();
        g.act(ATTACK_0);
        assert_eq!((g.damage(OPP), g.conditions(OPP)), (20, 0));
        g.flip(heads);
        assert_eq!(g.conditions(OPP), condition);
    }
}

#[test]
fn flaaffy_disconnect_locks_opposing_items_through_their_next_turn_only() {
    let flaaffy = mon("Flaaffy", &["Lightning Energy", "Grass Energy"]).under(&["Mareep"]);
    let mut pos = Position::vs(flaaffy, mon("Mega Kangaskhan ex", &[]));
    pos.board[1] = mon("Flaaffy", &[]).under(&["Mareep"]);
    pos.board[OPP_BENCH] = mon("Mega Kangaskhan ex", &[]);
    pos.hand[1] = cards(&["Switch", "Water Energy"]);
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 40);
    assert!(!g.legal(play("Switch")) && g.legal(attach("Water Energy", OPP)));
    g.act(Action::EndTurn);
    g.act(Action::EndTurn);
    assert!(g.legal(play("Switch")));
}

#[test]
fn ethans_pichu_zapping_draw_is_free_hits_for_30_and_draws_one() {
    let mut pos = Position::vs(mon("Ethan's Pichu", &[]), mon("Mega Kangaskhan ex", &[]));
    pos.deck[0] = cards(&["Fire Energy", "Water Energy"]);
    let mut g = pos.game();
    let deck = g.deck_len();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 30);
    assert_eq!(g.hand(), [id("Fire Energy")]);
    assert_eq!(g.deck_len(), deck - 1);
}

// Hop's and Iono's Pokemon, Tynamo / Electrike lines, against Mega Kangaskhan ex unless noted.
// Decks pad with Lightning Energy.

fn vs_kanga(active: SettledBoardSlot<'static>) -> Position<'static> {
    let mut pos = Position::vs(active, mon("Mega Kangaskhan ex", &[]));
    pos.filler = card("Lightning Energy");
    pos.prizes = [vec![pos.filler; 6], vec![pos.filler; 6]];
    pos
}

/// Resolve prize picks, promotions, and shuffles with the first legal choice.
fn settle_to_main(g: &mut Game) {
    g.settle();
    while g.state.phase() != Phase::Main && g.state.outcome().is_none() {
        g.act(g.legal_actions()[0]);
        g.settle();
    }
}

#[test]
fn hops_cramorant_attack_is_always_declarable_and_hits_only_at_three_or_four_opposing_prizes() {
    for prizes in 1..=6 {
        let mut pos = vs_kanga(mon("Hop's Cramorant", &["Lightning Energy"]));
        pos.prizes[1].truncate(prizes);
        pos.hand[1] = vec![pos.filler; 6 - prizes];
        let mut g = pos.game();
        g.act(ATTACK_0);
        assert_eq!(g.damage(OPP), if matches!(prizes, 3 | 4) { 120 } else { 0 });
        assert_eq!(g.state.active_seat(), Seat::P1);
    }
}

/// Hop's Wooloo hits for 50; Hop's Dubwool's evolve trigger lets its player switch in an
/// opposing Benched Pokemon (optional).
#[test]
fn hops_wooloo_attacks_and_dubwool_offers_the_evolving_player_a_bench_choice() {
    let mut pos = vs_kanga(mon("Hop's Wooloo", &["Lightning Energy"; 3]));
    pos.hand[0] = cards(&["Hop's Dubwool"]);
    let mut solo = pos.game();
    solo.act(evolve("Hop's Dubwool", 0));
    assert_eq!(solo.state.phase(), Phase::Main);
    solo.act(ATTACK_0);
    assert_eq!(solo.damage(OPP), 80);
    pos.board[OPP_BENCH] = mon("Tynamo", &[]);
    pos.board[OPP_BENCH + 1] = mon("Electrike", &[]);
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 50);
    for accept in [false, true] {
        let mut g = pos.game();
        g.act(evolve("Hop's Dubwool", 0));
        g.act(count(u8::from(accept)));
        if accept {
            assert_eq!(
                g.legal_actions(),
                [target(OPP_BENCH), target(OPP_BENCH + 1)]
            );
            g.act(target(OPP_BENCH + 1));
        }
        assert_eq!(
            g.slot_def(OPP),
            Some(id(if accept {
                "Electrike"
            } else {
                "Mega Kangaskhan ex"
            }))
        );
    }
}

/// Hop's Phantump: heads shields it from damage and attack effects for one opposing turn.
#[test]
fn hops_phantump_coin_shields_damage_and_attack_effects_for_one_opposing_turn() {
    for heads in [false, true] {
        let mut pos = vs_kanga(mon("Hop's Phantump", &["Psychic Energy"]));
        pos.board[OPP] = mon("Munkidori", &["Psychic Energy"; 2]);
        let mut g = pos.game();
        g.act(ATTACK_0);
        g.flip(heads);
        assert_eq!(g.damage(OPP), 10);
        g.act_p1(ATTACK_0);
        assert_eq!(g.damage(0), if heads { 0 } else { 60 });
        assert_eq!(g.conditions(0), if heads { 0 } else { COND_CONFUSED });
        if heads {
            g.act(Action::EndTurn);
            g.act_p1(ATTACK_0);
            assert_eq!((g.damage(0), g.conditions(0)), (60, COND_CONFUSED));
        }
    }
}

#[test]
fn ionos_wattrel_applies_weakness_once_to_the_result_of_quick_attack() {
    for (heads, damage) in [(false, 20), (true, 60)] {
        let mut pos = vs_kanga(mon("Iono's Wattrel", &["Lightning Energy"]));
        pos.board[OPP] = mon("Hop's Cramorant", &[]);
        let mut g = pos.game();
        g.act(ATTACK_0);
        g.flip(heads);
        assert_eq!(g.damage(OPP), damage);
    }
}

/// Iono's Kilowattrel's Flashing Draw discards a Basic Lightning Energy from itself to draw
/// until six cards; it needs that Energy and a drawable deck, once per copy.
#[test]
fn ionos_kilowattrel_flashing_draw_requires_drawable_cards_and_a_basic_lightning_on_the_user() {
    let kilowattrel =
        |energy: &[&str]| mon("Iono's Kilowattrel", energy).under(&["Iono's Wattrel"]);
    let position = |hand: usize, discard: usize| {
        let mut p = vs_kanga(kilowattrel(&["Lightning Energy"; 3]));
        p.board[1] = kilowattrel(&["Ignition Energy", "Fire Energy"]);
        p.hand[0] = cards(&vec!["Fire Energy"; hand]);
        p.discard[0] = cards(&vec!["Fire Energy"; discard]);
        p
    };
    let mut g = position(2, 0).game();
    assert!(!g.legal(ability(1)));
    g.act(ability(0));
    assert_eq!(g.legal_actions(), [choose("Lightning Energy")]);
    g.act(choose("Lightning Energy"));
    assert_eq!(g.hand().len(), 6);
    assert_eq!(g.discard(), [id("Lightning Energy")]);
    assert_eq!(g.energy(0).len(), 2);
    g.act(attach("Lightning Energy", 1));
    assert!(!g.legal(ability(0)) && g.legal(ability(1)));
    g.act(ability(1));
    assert_eq!(g.legal_actions(), [choose("Lightning Energy")]);
    g.act(choose("Lightning Energy"));
    assert_eq!((g.hand().len(), g.energy(1).len()), (6, 2));
    assert!(
        !position(6, 0).game().legal(ability(0)),
        "a full hand draws nothing"
    );
    // Nine in play plus six Prizes leaves 45 cards for the discard: an empty deck.
    assert!(!position(0, 45).game().legal(ability(0)));
    let mut g = position(0, 0).game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 70);
}

/// Eelektrik's Dynamotor attaches a Basic Lightning Energy from the discard to a friendly
/// Benched Pokemon, once per copy.
#[test]
fn eelektrik_dynamotor_filters_the_discard_and_attaches_only_to_a_friendly_bench() {
    let eelektrik = |energy: &[&str]| mon("Eelektrik", energy).under(&["Tynamo"]);
    let discard = [
        "Fire Energy",
        "Ignition Energy",
        "Lightning Energy",
        "Lightning Energy",
    ];
    let mut pos = vs_kanga(eelektrik(&["Lightning Energy"; 3]));
    pos.board[OPP_BENCH] = mon("Electrike", &[]);
    pos.discard[0] = cards(&discard);
    assert!(!pos.game().legal(ability(0)), "no friendly Bench");
    pos.board[1] = eelektrik(&[]);
    pos.board[2] = mon("Electrike", &[]);
    pos.discard[0] = cards(&discard[..2]);
    assert!(
        !pos.game().legal(ability(0)),
        "no Basic Lightning in the discard"
    );
    pos.discard[0] = cards(&discard);
    let mut g = pos.game();
    for (user, recipient) in [(0, 2), (1, 1)] {
        g.act(ability(user));
        assert_eq!(g.legal_actions(), [choose("Lightning Energy")]);
        g.act(choose("Lightning Energy"));
        assert_eq!(g.legal_actions(), [target(1), target(2)]);
        g.act(target(recipient));
        assert_eq!(g.energy(recipient), [id("Lightning Energy")]);
        assert!(!g.legal(ability(0)));
    }
    assert_eq!(g.discard().len(), 2);
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 50);
}

#[test]
fn tynamo_heals_one_counter_from_itself_and_electrike_takes_recoil() {
    for (before, after) in [(0, 0), (10, 0), (30, 20)] {
        let mut pos = vs_kanga(mon("Tynamo", &["Lightning Energy"]).dmg(before));
        pos.board[1] = mon("Electrike", &[]).dmg(20);
        let mut g = pos.game();
        g.act(ATTACK_0);
        assert_eq!((g.damage(0), g.damage(1), g.damage(OPP)), (after, 20, 0));
    }
    let mut pos = vs_kanga(pmon("MEG 49", &["Lightning Energy"]));
    pos.board[OPP] = mon("Hop's Cramorant", &[]);
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert_eq!((g.damage(OPP), g.damage(0)), (60, 10));
}

/// Hop's Zacian ex: Insta-Strike snipes one Benched Pokemon for 30 besides the Active;
/// Brave Slash (240) locks only itself next turn; Hop's Choice Band waives one Colorless and
/// adds 30 to the Active hit.
#[test]
fn hops_zacian_insta_strike_snipes_one_reserve_and_brave_slash_locks_only_itself() {
    let full = [
        "Metal Energy",
        "Metal Energy",
        "Metal Energy",
        "Lightning Energy",
    ];
    let mut lone = vs_kanga(mon("Hop's Zacian ex", &full)).game();
    lone.act(ATTACK_0);
    assert_eq!(lone.damage(OPP), 30);
    assert_eq!(lone.state.active_seat(), Seat::P1);
    let mut pos = vs_kanga(mon("Hop's Zacian ex", &full));
    pos.board[OPP_BENCH] = mon("Tynamo", &[]);
    pos.board[OPP_BENCH + 1] = mon("Electrike", &[]);
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert_eq!(
        g.legal_actions(),
        [target(OPP_BENCH), target(OPP_BENCH + 1)]
    );
    g.act(target(OPP_BENCH + 1));
    assert_eq!(
        [g.damage(OPP), g.damage(OPP_BENCH), g.damage(OPP_BENCH + 1)],
        [30, 0, 30]
    );
    let mut slash = pos.game();
    slash.act(ATTACK_1);
    assert_eq!(slash.damage(OPP), 240);
    slash.act_p1(Action::EndTurn);
    assert!(slash.legal(ATTACK_0) && !slash.legal(ATTACK_1));
    slash.act(Action::EndTurn);
    slash.act_p1(Action::EndTurn);
    assert!(slash.legal(ATTACK_1));
    pos.board[0] = mon("Hop's Zacian ex", &[]).tools(&["Hop's Choice Band"]);
    let mut banded = pos.game();
    assert!(banded.legal(ATTACK_0));
    banded.act(ATTACK_0);
    banded.act(target(OPP_BENCH));
    assert_eq!((banded.damage(OPP), banded.damage(OPP_BENCH)), (60, 30));
    pos.board[0] = mon("Hop's Zacian ex", &["Metal Energy"; 3]).tools(&["Hop's Choice Band"]);
    assert!(pos.game().legal(ATTACK_1));
    pos.board[0] = mon("Hop's Zacian ex", &["Metal Energy"; 3]);
    assert!(!pos.game().legal(ATTACK_1));
}

/// Hop's Snorlax adds 30 once (no stacking) to its owner's Hop's Pokemon hitting the Active.
#[test]
fn hops_snorlax_adds_thirty_once_to_its_owners_hop_attacks_on_the_active() {
    let energy = ["Lightning Energy"; 3];
    let hit = |pos: &Position<'static>| {
        let mut g = pos.game();
        g.act(ATTACK_0);
        g.damage(OPP)
    };
    let mut pos = vs_kanga(mon("Hop's Wooloo", &energy));
    assert_eq!(hit(&pos), 50);
    pos.board[OPP_BENCH] = mon("Hop's Snorlax", &[]);
    assert_eq!(hit(&pos), 50, "an opposing copy does not help");
    pos.board[1] = mon("Hop's Snorlax", &[]);
    assert_eq!(hit(&pos), 80);
    pos.board[2] = mon("Hop's Snorlax", &[]);
    assert_eq!(hit(&pos), 80, "a second copy does not stack");
    pos.board[0] = pmon("MEG 49", &energy[..1]);
    assert_eq!(hit(&pos), 30, "non-Hop attackers gain nothing");
    pos.board[0] = mon("Hop's Snorlax", &energy);
    let mut press = pos.game();
    press.act(ATTACK_0);
    assert_eq!((press.damage(OPP), press.damage(0)), (170, 80));
}

/// Postwick adds 30 to Hop's Pokemon attacks for both players; stacks with Snorlax.
#[test]
fn postwick_boosts_hop_attackers_on_both_sides_and_stacks_with_snorlax() {
    let energy = ["Lightning Energy"; 3];
    let hit = |mut pos: Position<'static>, owner| {
        pos.stadium = Some((card("Postwick"), owner));
        let mut g = pos.game();
        g.act(ATTACK_0);
        g.damage(OPP)
    };
    assert_eq!(hit(vs_kanga(mon("Hop's Wooloo", &energy)), Seat::P1), 80);
    let mut pos = vs_kanga(mon("Hop's Wooloo", &energy));
    pos.board[1] = mon("Hop's Snorlax", &[]);
    assert_eq!(hit(pos, Seat::P0), 110);
    assert_eq!(hit(vs_kanga(pmon("MEG 49", &energy[..1])), Seat::P0), 30);
    let mut pos = vs_kanga(mon("Hop's Wooloo", &energy));
    pos.hand[0] = cards(&["Postwick"]);
    let mut played = pos.game();
    played.act(play("Postwick"));
    assert_eq!(played.view().stadium, Some((id("Postwick"), Seat::P0)));
    played.act(ATTACK_0);
    assert_eq!(played.damage(OPP), 80);
    for (postwick, expected) in [(false, 50), (true, 80)] {
        let mut pos = vs_kanga(mon("Mega Kangaskhan ex", &[]));
        pos.board[OPP] = mon("Hop's Wooloo", &energy);
        pos.stadium = postwick.then(|| (card("Postwick"), Seat::P0));
        let mut g = pos.game();
        g.act(Action::EndTurn);
        g.act_p1(ATTACK_0);
        assert_eq!(g.damage(0), expected);
    }
}

#[test]
fn hops_choice_band_discounts_and_boosts_only_hop_hosts() {
    let mut pos = vs_kanga(mon("Hop's Wooloo", &["Lightning Energy"; 2]));
    pos.hand[0] = cards(&["Hop's Choice Band"]);
    let mut g = pos.game();
    assert!(!g.legal(ATTACK_0));
    g.act(tool("Hop's Choice Band", 0));
    assert!(g.legal(ATTACK_0));
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 80);
    assert!(
        !vs_kanga(mon("Electrike", &[]).tools(&["Hop's Choice Band"]))
            .game()
            .legal(ATTACK_0)
    );
    let mut plain =
        vs_kanga(pmon("MEG 49", &["Lightning Energy"]).tools(&["Hop's Choice Band"])).game();
    plain.act(ATTACK_0);
    assert_eq!(plain.damage(OPP), 30);
    let mut pos =
        vs_kanga(mon("Hop's Wooloo", &["Lightning Energy"; 2]).tools(&["Hop's Choice Band"]));
    pos.board[1] = mon("Hop's Snorlax", &[]);
    pos.stadium = Some((card("Postwick"), Seat::P1));
    let mut stacked = pos.game();
    stacked.act(ATTACK_0);
    assert_eq!(stacked.damage(OPP), 140);
}

/// Hop's Bag benches up to two Basic Hop's Pokemon from the deck, limited by Bench space.
#[test]
fn hops_bag_benches_up_to_two_basic_hop_creatures_from_the_deck() {
    let mut pos = vs_kanga(mon("Hop's Wooloo", &[]));
    pos.hand[0] = cards(&["Hop's Bag"]);
    pos.deck[0] = cards(&[
        "Hop's Dubwool",
        "Tynamo",
        "Hop's Wooloo",
        "Hop's Cramorant",
        "Hop's Snorlax",
    ]);
    let mut g = pos.game();
    g.act(play("Hop's Bag"));
    for name in ["Hop's Wooloo", "Hop's Cramorant", "Hop's Snorlax"] {
        assert!(g.legal(choose(name)), "{name}");
    }
    for name in ["Hop's Dubwool", "Tynamo"] {
        assert!(!g.legal(choose(name)), "{name}");
    }
    g.act(choose("Hop's Cramorant"));
    g.act(choose("Hop's Snorlax"));
    settle_to_main(&mut g);
    assert_eq!(
        sorted(vec![g.slot_def(1).unwrap(), g.slot_def(2).unwrap()]),
        ids(&["Hop's Cramorant", "Hop's Snorlax"])
    );
    assert_eq!(g.discard(), [id("Hop's Bag")]);
    let mut none = pos.game();
    none.act(play("Hop's Bag"));
    none.act(Action::Done);
    settle_to_main(&mut none);
    assert_eq!(none.slot_def(1), None);
    pos.board[1..=4].fill(mon("Tynamo", &[]));
    let mut last = pos.game();
    last.act(play("Hop's Bag"));
    last.act(choose("Hop's Wooloo"));
    settle_to_main(&mut last);
    assert_eq!(last.slot_def(5), Some(id("Hop's Wooloo")));
    pos.board[5] = mon("Tynamo", &[]);
    assert!(!pos.game().legal(play("Hop's Bag")));
}

/// Hop's Trevenant's first attack adds 100 if a Hop's Pokemon was KO'd by attack damage
/// during the opponent's last turn; its second locks the Defending Pokemon's retreat.
#[test]
fn hops_trevenant_revenge_needs_a_hop_creature_knocked_out_by_attack_damage() {
    for (fallen, revenge) in [("Hop's Wooloo", 130), ("Tynamo", 30)] {
        let mut pos = vs_kanga(mon(fallen, &[]));
        pos.board[1] = mon("Hop's Trevenant", &["Lightning Energy"]).under(&["Hop's Phantump"]);
        pos.board[OPP] = mon("Mega Manectric ex", &["Lightning Energy"; 2]).under(&["Electrike"]);
        let mut g = pos.game();
        g.act(Action::EndTurn);
        g.act_p1(ATTACK_0);
        settle_to_main(&mut g);
        assert_eq!(g.state.active_seat(), Seat::P0);
        assert_eq!(g.slot_def(0), Some(id("Hop's Trevenant")));
        g.act(ATTACK_0);
        assert_eq!(g.damage(OPP), revenge, "{fallen}");
        // The bonus only looks back at the immediately preceding opposing turn.
        g.act_p1(Action::EndTurn);
        g.act(ATTACK_0);
        assert_eq!(g.damage(OPP), revenge + 30, "{fallen}");
    }
    let mut pos = vs_kanga(
        mon(
            "Hop's Trevenant",
            &["Psychic Energy", "Lightning Energy", "Lightning Energy"],
        )
        .under(&["Hop's Phantump"]),
    );
    pos.board[OPP] = mon("Mega Kangaskhan ex", &["Lightning Energy"; 3]);
    pos.board[OPP_BENCH] = mon("Tynamo", &[]);
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 30);
    let mut g = pos.game();
    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 90);
    assert!(!g.legal(retreat(OPP_BENCH)));
    g.act_p1(Action::EndTurn);
    g.act(Action::EndTurn);
    assert!(g.legal(retreat(OPP_BENCH)));
}

/// Mega Manectric ex: Flash Ray shields it from Basic attackers for one opposing turn;
/// Blasting's 3-Energy discard is optional (discard → KO, else 200).
#[test]
fn mega_manectric_flash_ray_blocks_basic_attackers_and_blasting_discard_is_optional() {
    let three = ["Lightning Energy"; 3];
    let mut pos = vs_kanga(mon("Mega Manectric ex", &three).under(&["Electrike"]));
    pos.board[OPP] = mon("Mega Kangaskhan ex", &three);
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 120);
    g.act_p1(ATTACK_0);
    g.flip(false);
    assert_eq!(g.damage(0), 0, "basic attacker blocked");
    g.act(Action::EndTurn);
    g.act_p1(ATTACK_0);
    g.flip(false);
    assert_eq!(g.damage(0), 200, "shield lapses after one opposing turn");
    pos.board[OPP] = mon("Hop's Trevenant", &three[..1]).under(&["Hop's Phantump"]);
    let mut g = pos.game();
    g.act(ATTACK_0);
    g.act_p1(ATTACK_0);
    assert_eq!(g.damage(0), 30, "evolution attacker unaffected");
    pos.board[OPP] = mon("Mega Kangaskhan ex", &[]);
    for discard in [false, true] {
        let mut g = pos.game();
        g.act(ATTACK_1);
        assert_eq!(g.legal_actions(), [count(0), count(1)]);
        g.act(count(u8::from(discard)));
        if discard {
            assert_eq!(g.discard(), ids(&three));
            assert!(g.energy(0).is_empty());
            assert_eq!(
                g.view().opp_discard.first(),
                Some(&id("Mega Kangaskhan ex"))
            );
        } else {
            assert_eq!(g.damage(OPP), 200);
            assert_eq!(g.energy(0).len(), 3);
            assert!(g.discard().is_empty());
        }
    }
}

/// Manectric's barrier blocks evolution attackers for one opposing turn; Sonic Edge ignores
/// effects on the Defending Pokemon.
#[test]
fn manectric_barrier_blocks_evolution_attackers_and_sonic_edge_ignores_defender_effects() {
    let three = ["Lightning Energy"; 3];
    let manectric = || pmon("PBL 24", &three).under(&["Electrike"]);
    for (attacker, expected) in [
        (
            mon("Hop's Trevenant", &three[..1]).under(&["Hop's Phantump"]),
            0,
        ),
        (pmon("MEG 49", &three[..1]), 30),
    ] {
        let mut pos = vs_kanga(manectric());
        pos.board[OPP] = attacker;
        let mut g = pos.game();
        g.act(ATTACK_0);
        assert_eq!(g.damage(OPP), 50);
        g.act_p1(ATTACK_0);
        assert_eq!(g.damage(0), expected);
    }
    for (attack, expected) in [(ATTACK_0, 0), (ATTACK_1, 110)] {
        let mut pos = vs_kanga(manectric());
        pos.board[OPP] = manectric();
        let mut g = pos.game();
        g.act(Action::EndTurn);
        g.act_p1(ATTACK_0);
        assert_eq!(g.damage(0), 50);
        g.act(attack);
        assert_eq!(g.damage(OPP), expected);
    }
}

/// Iono's Bellibolt ex attaches Basic Lightning Energy from hand to Iono's Pokemon with no
/// per-turn cap; its attack (230) locks itself next turn.
#[test]
fn ionos_bellibolt_streamer_attaches_basic_lightning_to_iono_creatures_without_a_turn_cap() {
    let mut pos = vs_kanga(mon("Iono's Bellibolt ex", &[]).under(&["Iono's Tadbulb"]));
    pos.board[1] = mon("Iono's Wattrel", &[]);
    pos.board[2] = mon("Tynamo", &[]);
    pos.hand[0] = cards(&[
        "Lightning Energy",
        "Lightning Energy",
        "Lightning Energy",
        "Fire Energy",
    ]);
    let mut g = pos.game();
    for host in [1, 0, 1] {
        g.act(ability(0));
        assert_eq!(g.legal_actions(), [choose("Lightning Energy")]);
        g.act(choose("Lightning Energy"));
        assert_eq!(g.legal_actions(), [target(0), target(1)]);
        g.act(target(host));
    }
    assert_eq!(g.hand(), [id("Fire Energy")]);
    assert_eq!([0, 1, 2].map(|s| g.energy(s).len()), [1, 2, 0]);
    assert!(!g.legal(ability(0)));
    assert!(g.legal(attach("Fire Energy", 2)));
    pos.board[0] = mon("Iono's Bellibolt ex", &["Lightning Energy"; 4]).under(&["Iono's Tadbulb"]);
    pos.hand[0].clear();
    let mut bolt = pos.game();
    bolt.act(ATTACK_0);
    assert_eq!(bolt.damage(OPP), 230);
    bolt.act_p1(Action::EndTurn);
    assert!(!bolt.legal(ATTACK_0));
    bolt.act(Action::EndTurn);
    bolt.act_p1(Action::EndTurn);
    assert!(bolt.legal(ATTACK_0));
}

/// Iono's Voltorb: 20 + 20 per Lightning Energy unit on its owner's Iono's Pokemon only.
#[test]
fn ionos_voltorb_voltaic_chain_counts_lightning_units_on_every_ionos_creature_only() {
    let mut pos = vs_kanga(mon("Iono's Voltorb", &["Lightning Energy", "Water Energy"]));
    pos.board[1] = mon("Iono's Wattrel", &["Lightning Energy"; 2]);
    pos.board[2] = pmon("WHT 35", &["Lightning Energy"]);
    pos.board[OPP_BENCH] = mon("Iono's Wattrel", &["Lightning Energy"; 2]);
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 20 + 20 * 3);
}

fn eelektross(energy: &[&str]) -> Position<'static> {
    let mut pos = vs_kanga(mon("Mega Eelektross ex", energy).under(&["Eelektrik", "Tynamo"]));
    pos.board[OPP_BENCH] = pmon("WHT 35", &[]);
    pos.board[OPP_BENCH + 1] = pmon("WHT 35", &[]);
    pos
}

#[test]
fn mega_eelektross_split_bomb_hits_two_distinct_opposing_creatures_for_sixty() {
    let mut g = eelektross(&["Lightning Energy"; 2]).game();
    g.act(ATTACK_0);
    g.act(target(OPP));
    assert!(!g.legal(target(OPP)), "targets are distinct");
    g.act(target(OPP_BENCH + 1));
    assert_eq!(
        [OPP, OPP_BENCH, OPP_BENCH + 1].map(|s| g.damage(s)),
        [60, 0, 60]
    );
    let mut lone = vs_kanga(
        mon("Mega Eelektross ex", &["Lightning Energy"; 2]).under(&["Eelektrik", "Tynamo"]),
    )
    .game();
    lone.act(ATTACK_0);
    lone.act(target(OPP));
    assert_eq!(lone.damage(OPP), 60);
    assert_eq!(lone.view().active_seat, Seat::P1);
}

/// Disaster Shock: 190; optionally discard two Lightning Energy (only Lightning may pay) to
/// Paralyze.
#[test]
fn mega_eelektross_disaster_shock_paralyzes_only_when_two_lightning_units_are_discarded() {
    let energy = [
        "Lightning Energy",
        "Lightning Energy",
        "Lightning Energy",
        "Water Energy",
    ];
    for shock in [false, true] {
        let mut g = eelektross(&energy).game();
        g.act(ATTACK_1);
        assert_eq!(g.damage(OPP), 190);
        assert_eq!(g.legal_actions(), [count(0), count(1)]);
        g.act(count(u8::from(shock)));
        while g.legal(choose("Lightning Energy")) {
            assert!(!g.legal(choose("Water Energy")), "only Lightning may pay");
            g.act(choose("Lightning Energy"));
        }
        assert_eq!(g.conditions(OPP) & COND_PARALYZED != 0, shock);
        assert_eq!(
            g.energy(0),
            if shock {
                ids(&["Lightning Energy", "Water Energy"])
            } else {
                ids(&energy)
            }
        );
        assert_eq!(g.discard().len(), if shock { 2 } else { 0 });
    }
}

/// Stunfisk's Pouncing Trap blocks the Defending Pokemon's retreat and adds 100 next own
/// turn if that same Pokemon is still Active.
#[test]
fn stunfisk_pouncing_trap_blocks_retreat_then_adds_100_on_the_next_own_turn() {
    let mut pos = vs_kanga(pmon("ASC 62", &["Lightning Energy"]));
    pos.board[OPP] = mon("Mega Kangaskhan ex", &["Water Energy"; 4]);
    pos.board[OPP_BENCH] = pmon("ASC 62", &[]);
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 30);
    assert!(!g.legal(retreat(OPP_BENCH)));
    g.act_p1(Action::EndTurn);
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 30 + 30 + 100);
    assert!(!g.legal(retreat(OPP_BENCH)));
}

#[test]
fn stunfisk_pouncing_trap_bonus_ends_when_the_defender_leaves_the_active_spot() {
    let mut pos = vs_kanga(pmon("ASC 62", &["Lightning Energy"]));
    pos.board[OPP_BENCH] = mon("Mega Kangaskhan ex", &[]);
    pos.hand[1] = cards(&["Switch"]);
    let mut g = pos.game();
    g.act(ATTACK_0);
    g.act_p1(play("Switch"));
    g.act_p1(target(OPP_BENCH));
    g.act_p1(Action::EndTurn);
    assert_eq!(
        (g.slot_def(OPP_BENCH), g.damage(OPP_BENCH)),
        (Some(id("Mega Kangaskhan ex")), 30)
    );
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 30, "fresh Active takes no bonus");
}

fn ampharos() -> SettledBoardSlot<'static> {
    mon("Ampharos", &["Lightning Energy", "Water Energy"]).under(&["Flaaffy", "Mareep"])
}

#[test]
fn ampharos_synchro_pulse_adds_80_only_while_hand_sizes_match() {
    for (own, opp, damage) in [(0, 0, 220), (1, 0, 140), (1, 1, 220)] {
        let mut pos = vs_kanga(ampharos());
        pos.hand = [
            cards(&vec!["Water Energy"; own]),
            cards(&vec!["Lightning Energy"; opp]),
        ];
        let mut g = pos.game();
        g.act(ATTACK_0);
        assert_eq!(g.damage(OPP), damage, "{own} vs {opp}");
    }
}

#[test]
fn ampharos_flashing_bolt_is_unusable_during_the_next_own_turn() {
    let mut g = vs_kanga(ampharos()).game();
    g.act(ATTACK_0);
    g.act_p1(Action::EndTurn);
    assert!(!g.legal(ATTACK_0));
    g.act(Action::EndTurn);
    g.act_p1(Action::EndTurn);
    assert!(g.legal(ATTACK_0));
}

/// Raging Bolt (SCR 111): Thunderburst Storm does 30 per attached Energy to one chosen
/// target (no discard); its second attack hits for 130.
#[test]
fn raging_bolt_thunderburst_storm_scales_with_attached_units_onto_one_chosen_target() {
    let energy = ["Lightning Energy", "Fighting Energy", "Water Energy"];
    for (choice, expected) in [(OPP, [90, 0]), (OPP_BENCH, [0, 90])] {
        let mut pos = vs_kanga(mon("Raging Bolt", &energy));
        pos.board[OPP_BENCH] = pmon("WHT 35", &[]);
        let mut g = pos.game();
        g.act(ATTACK_0);
        g.act(target(choice));
        assert_eq!([g.damage(OPP), g.damage(OPP_BENCH)], expected);
        assert_eq!(g.energy(0).len(), 3);
    }
    let mut g = vs_kanga(mon("Raging Bolt", &energy)).game();
    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 130);
}

/// Tapu Koko's Fast Flight works on the first turn going first: discard the hand, draw 5.
#[test]
fn tapu_koko_fast_flight_works_on_the_first_turn_going_first_and_replaces_the_hand() {
    let mut pos = vs_kanga(pmon("ASC 67", &["Lightning Energy"]));
    pos.turn = 1;
    pos.hand[0] = cards(&["Switch", "Water Energy"]);
    let mut g = pos.game();
    assert!(g.legal(ATTACK_0));
    g.act(ATTACK_0);
    g.act(choose("Switch"));
    g.act(choose("Water Energy"));
    g.settle();
    assert_eq!(sorted(g.discard()), ids(&["Switch", "Water Energy"]));
    assert_eq!(g.hand().len(), 5);
    assert_eq!(g.damage(OPP), 0);
    let mut pos = vs_kanga(pmon("ASC 67", &["Lightning Energy"; 3]));
    pos.turn = 1;
    let g = pos.game();
    assert!(g.legal(ATTACK_0) && !g.legal(ATTACK_1));
}

#[test]
fn tapu_koko_thunder_blast_hits_for_130_and_discards_two_energy_units() {
    let mut g = vs_kanga(pmon(
        "ASC 67",
        &["Lightning Energy", "Lightning Energy", "Water Energy"],
    ))
    .game();
    g.act(ATTACK_1);
    while g.view().phase == Phase::AwaitPrompt {
        g.act(g.legal_actions()[0]);
    }
    assert_eq!(g.damage(OPP), 130);
    assert_eq!(g.discard().len(), 2);
    assert_eq!(g.energy(0).len(), 1);
    assert_eq!(g.view().active_seat, Seat::P1);
}

#[test]
fn iron_thorns_ex_locks_non_future_rule_box_abilities_while_active_and_volt_cyclone_moves_energy() {
    let mut pos = Position::vs(
        mon("Iron Thorns ex", &["Lightning Energy"; 3]),
        mon("Mega Kangaskhan ex", &[]),
    );
    pos.board[1] = mon("Ethan's Ho-Oh ex", &[]);
    pos.board[2] = pmon("MEG 75", &[]);
    pos.board[3] = mon("Ethan's Ho-Oh ex", &[]);
    pos.board[OPP_BENCH] = pmon("MEG 74", &[]);
    pos.board[OPP_BENCH + 1] = pmon("MEG 75", &[]);
    pos.hand = [
        cards(&["Fire Energy", "Fire Energy", "Switch"]),
        cards(&["Fighting Energy"]),
    ];
    let mut g = pos.game();
    assert!(
        !g.legal(ability(1)) && !g.legal(ability(3)),
        "own Rule Box abilities are locked too"
    );
    g.act(ATTACK_0);
    assert_eq!(g.choices(), [id("Lightning Energy")]);
    g.act(choose("Lightning Energy"));
    assert_eq!(g.slot_choices(), [1, 2, 3], "Benched destinations only");
    g.act(target(1));
    g.settle();
    assert_eq!(g.damage(OPP), 140);
    assert_eq!((g.energy(0).len(), g.energy(1).len()), (2, 1));
    assert!(
        !g.legal(ability(OPP)),
        "the opponent's Rule Box ability is locked"
    );
    assert!(
        g.legal(ability(OPP_BENCH)),
        "non-Rule Box abilities are unaffected"
    );
    g.act_p1(ability(OPP_BENCH));
    g.act_p1(choose("Fighting Energy"));
    g.settle();
    g.act_p1(Action::EndTurn);
    assert!(!g.legal(ability(1)));
    g.act(play("Switch"));
    g.act(target(2));
    g.settle();
    assert!(
        g.legal(ability(1)),
        "the lock ends once Iron Thorns ex leaves the Active Spot"
    );
}
