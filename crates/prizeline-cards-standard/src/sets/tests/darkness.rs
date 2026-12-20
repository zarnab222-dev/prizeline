//! Darkness Pokemon behavior.

use crate::test_harness::*;

#[test]
fn hide_n_sneak_blocks_opposing_ability_counters_but_not_boss_orders() {
    // Munkidori's ability moves 3 counters onto an opposing creature.
    for (dest, shielded) in [(OPP, true), (OPP_BENCH, false)] {
        let mut pos = Position::vs(
            mon("Munkidori", &["Darkness Energy"]).dmg(30),
            pmon("PBL 33", &[]),
        );
        pos.board[OPP_BENCH] = mon("Passimian", &[]);
        let mut g = pos.game();
        g.act(ability(0));
        g.act(target(0));
        g.act(target(dest));
        g.act(count(3));
        assert_eq!(
            (g.view().phase, g.view().active_seat),
            (Phase::Main, Seat::P0)
        );
        assert_eq!(g.damage(0), 0);
        assert_eq!(g.damage(dest), if shielded { 0 } else { 30 });
    }
    // A Supporter is not a creature's attack or Ability: Boss's Orders still gusts.
    let mut pos = Position::vs(mon("Passimian", &[]), mon("Passimian", &[]));
    pos.board[OPP_BENCH] = mon("Banette", &[]).under(&["Shuppet"]);
    pos.hand[0] = cards(&["Boss's Orders"]);
    let mut g = pos.game();
    g.act(play("Boss's Orders"));
    g.act(target(OPP_BENCH));
    assert_eq!(g.view().phase, Phase::Main);
    assert_eq!(g.slot_def(OPP), Some(id("Banette")));
    assert_eq!(g.slot_def(OPP_BENCH), Some(id("Passimian")));
}

#[test]
fn impidimp_draws_one_and_punches_for_ten_and_morgrem_evolves_from_it() {
    let mut pos = Position::vs(
        mon("Marnie's Impidimp", &["Darkness Energy"]),
        mon("Weedle", &[]),
    );
    pos.filler = card("Darkness Energy");
    pos.deck[0] = cards(&["Max Rod", "Weedle"]);
    let mut g = pos.game();
    let deck = g.deck_len();
    g.act(ATTACK_0);
    assert_eq!(g.hand(), [id("Max Rod")]);
    assert_eq!(g.deck_len(), deck - 1);
    assert_eq!(g.damage(OPP), 0);
    let mut g = pos.game();
    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 10);

    let mut pos = Position::vs(
        mon("Marnie's Impidimp", &["Darkness Energy"; 2]),
        pmon("MEG 1", &[]),
    );
    pos.board[1] = mon("Weedle", &[]);
    pos.hand[0] = cards(&["Marnie's Morgrem"]);
    let mut g = pos.game();
    assert!(!g.legal(evolve("Marnie's Morgrem", 1)));
    g.act(evolve("Marnie's Morgrem", 0));
    assert_eq!(g.slot_def(0), Some(id("Marnie's Morgrem")));
    assert_eq!(g.slot(0).under_evolutions, [id("Marnie's Impidimp")]);
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 60);
}

#[test]
fn dhelmise_anchor_counts_only_tagged_discards_and_applies_one_damage_packet() {
    for (fourth, damage) in [(card("Fire Energy"), 30), (printed("MEG 88"), 170)] {
        let mut pos = Position::vs(pmon("PBL 39", &["Psychic Energy"]), mon("N's Zekrom", &[]));
        pos.discard[0] = vec![
            printed("MEG 88"),
            printed("MEG 88"),
            printed("MEG 88"),
            fourth,
            card("Explorer's Guidance"),
        ];
        // Synthetic stand-ins for unavailable tagged printings and a defender that survives either hit.
        pos.patch_defs = Some(|defs| {
            defs[pid("MEG", "88").0 as usize].trait_mask = crate::traits::TRAIT_HIDE_N_SNEAK;
            defs[id("N's Zekrom").0 as usize].hp = 200;
        });
        let mut g = pos.game();
        g.act(ATTACK_0);
        assert_eq!(g.damage(OPP), damage, "{fourth:?}");
    }
}

#[test]
fn yveltal_clutch_prevents_an_otherwise_free_retreat_for_one_opposing_turn() {
    let mut pos = Position::vs(pmon("MEG 88", &["Darkness Energy"]), mon("N's Zekrom", &[]));
    pos.board[OPP_BENCH] = pmon("JTG 70", &[]);
    pos.stadium = Some((card("N's Castle"), Seat::P0));
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert!(!g.legal(retreat(OPP_BENCH)));
    assert_eq!(g.damage(OPP), 20);
    g.act(Action::EndTurn);
    g.act(Action::EndTurn);
    assert!(g.legal(retreat(OPP_BENCH)));
}

/// Cynthia's Spiritomb counts damage on friendly Benched Cynthia's Pokemon only; it ignores
/// Weakness (Frillish) but not Resistance.
#[test]
fn cynthias_spiritomb_counts_only_damage_on_matching_friendly_bench_slots() {
    let mut pos = Position::vs(
        mon("Cynthia's Spiritomb", &["Psychic Energy"]).dmg(20),
        mon("Frillish", &[]),
    );
    pos.board[3] = mon("Ethan's Cyndaquil", &[]).dmg(30);
    pos.board[OPP_BENCH] = mon("Cynthia's Gible", &[]).dmg(40);
    for (first, second, expected) in [(0, 0, 0), (20, 30, 50)] {
        pos.board[1] = mon("Cynthia's Gible", &[]).dmg(first);
        pos.board[2] = mon("Cynthia's Roselia", &[]).dmg(second);
        let mut g = pos.game();
        g.act(ATTACK_0);
        assert_eq!(g.damage(OPP), expected);
    }
    let mut g = pos.game();
    g.spec.card_defs[id("Frillish").0 as usize].resistance = Some(Element::Darkness);
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 20);
}

/// Marnie's Grimmsnarl ex's evolve trigger (optional) attaches up to five Darkness Energy from
/// the deck among Marnie's Pokemon.
#[test]
fn marnies_grimmsnarl_punk_up_attaches_up_to_five_dark_energy_among_marnie_creatures() {
    let mut pos = Position::vs(
        mon("Marnie's Morgrem", &[]).under(&["Marnie's Impidimp"]),
        mon("Genesect ex", &[]),
    );
    pos.board[1] = mon("Marnie's Impidimp", &[]);
    pos.board[2] = pmon("SCR 81", &[]);
    pos.deck[0] = cards(&["Darkness Energy"; 6]);
    pos.hand[0] = cards(&["Marnie's Grimmsnarl ex"]);
    let mut g = pos.game();
    let deck = g.deck_len();
    g.act(evolve("Marnie's Grimmsnarl ex", 0));
    assert_eq!(g.legal_actions(), [count(0), count(1)]);
    let mut declined = g.fork();
    declined.act(count(0));
    assert_eq!(declined.view().phase, Phase::Main);
    assert_eq!(declined.deck_len(), deck);
    g.act(count(1));
    assert_eq!(g.legal_actions(), [Action::Done, choose("Darkness Energy")]);
    for host in [0, 0, 0, 1, 1] {
        g.act(choose("Darkness Energy"));
        assert_eq!(g.legal_actions(), [target(0), target(1)]);
        g.act(target(host));
    }
    g.shuffle();
    assert_eq!(g.view().phase, Phase::Main);
    assert_eq!(g.deck_len(), deck - 5);
    assert_eq!(
        g.slot(0).under_evolutions,
        [id("Marnie's Morgrem"), id("Marnie's Impidimp")]
    );
    assert_eq!(
        [g.energy(0), g.energy(1), g.energy(2)],
        [
            ids(&["Darkness Energy"; 3]),
            ids(&["Darkness Energy"; 2]),
            vec![]
        ]
    );
}

#[test]
fn marnies_grimmsnarl_shadow_bullet_hits_the_active_for_180_and_one_benched_creature_for_30() {
    let grimmsnarl = || {
        mon("Marnie's Grimmsnarl ex", &["Darkness Energy"; 2])
            .under(&["Marnie's Morgrem", "Marnie's Impidimp"])
    };
    let mut lone = Position::vs(grimmsnarl(), mon("Genesect ex", &[])).game();
    lone.act(ATTACK_0);
    assert_eq!(lone.damage(OPP), 180);
    assert_eq!(lone.view().active_seat, Seat::P1);
    let mut pos = Position::vs(grimmsnarl(), mon("Genesect ex", &[]));
    pos.board[OPP_BENCH] = mon("Mega Skarmory ex", &[]);
    pos.board[OPP_BENCH + 1] = mon("Genesect ex", &[]);
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert_eq!(
        g.legal_actions(),
        [target(OPP_BENCH), target(OPP_BENCH + 1)]
    );
    g.act(target(OPP_BENCH + 1));
    assert_eq!(
        [g.damage(OPP), g.damage(OPP_BENCH), g.damage(OPP_BENCH + 1)],
        [180, 0, 30]
    );
    assert_eq!(g.view().active_seat, Seat::P1);
}

fn gengar_line(name: &str, energy: &[&str]) -> SettledBoardSlot<'static> {
    mon(name, energy).under(&["Haunter", "Gastly"])
}

#[test]
fn gengar_ex_chaotic_pain_places_thirteen_counters_on_any_opposing_creature() {
    for (tgt, other) in [(OPP, OPP_BENCH), (OPP_BENCH, OPP)] {
        let mut pos = Position::vs(
            gengar_line("Gengar ex", &["Darkness Energy"; 2]),
            gengar_line("Mega Gengar ex", &[]),
        );
        pos.board[OPP_BENCH] = mon("Mega Chandelure ex", &[]).under(&["Lampent", "Litwick"]);
        let mut g = pos.game();
        g.act(ATTACK_0);
        assert!(g.legal(target(OPP)) && g.legal(target(OPP_BENCH)) && !g.legal(target(0)));
        g.act(target(tgt));
        assert_eq!((g.damage(tgt), g.damage(other)), (130, 0));
    }
}

/// Opposing Gengar ex at 270 damage, Knocked Out by `attacker`'s first attack.
fn ko_gengar_ex(
    attacker: SettledBoardSlot<'static>,
    opp_bench: &[SettledBoardSlot<'static>],
) -> Game {
    let mut pos = Position::vs(attacker, gengar_line("Gengar ex", &[]).dmg(270));
    pos.board[1] = pmon("PBL 36", &[]);
    for (i, &body) in opp_bench.iter().enumerate() {
        pos.board[OPP_BENCH + i] = body;
    }
    let mut g = pos.game();
    g.act(ATTACK_0);
    g
}

fn haunter_attacker() -> SettledBoardSlot<'static> {
    pmon("PFL 55", &["Darkness Energy"]).under(&["Gastly"])
}

fn mega_gengar_attacker() -> SettledBoardSlot<'static> {
    gengar_line("Mega Gengar ex", &["Darkness Energy"; 2])
}

/// Resolve P0's pending prompts, the Fainting Spell coin (`heads`, or assert none), then any
/// promotion/shuffle steps.
fn finish_ko(g: &mut Game, heads: Option<bool>) {
    while g.state.phase() == Phase::AwaitPrompt && g.state.chooser() == Seat::P0 {
        g.act(g.legal_actions()[0]);
    }
    match heads {
        Some(heads) => g.flip(heads),
        None => assert_ne!(g.state.phase(), Phase::AwaitChance),
    }
    for _ in 0..8 {
        match g.state.phase() {
            Phase::AwaitChance => {
                g.settle();
            }
            Phase::AwaitPrompt => {
                g.act(g.legal_actions()[0]);
            }
            _ => break,
        }
    }
}

/// Gengar ex's Fainting Spell flips when it is Knocked Out by attack damage; heads Knocks Out
/// the attacker. A KO by counters (Chaotic Pain) does not flip.
#[test]
fn gengar_ex_fainting_spell_flips_on_attack_ko_and_heads_knocks_out_the_attacker() {
    for heads in [false, true] {
        let mut g = ko_gengar_ex(haunter_attacker(), &[pmon("PBL 36", &[])]);
        finish_ko(&mut g, Some(heads));
        let v = g.view();
        assert_eq!(v.own_prizes_len, 4, "P0 takes two for the ex");
        assert_eq!(v.opp_prizes_len, if heads { 5 } else { 6 });
        let alive = v
            .board
            .iter()
            .flatten()
            .any(|s| s.root_def == Some(pid("PFL", "55")));
        assert_eq!(alive, !heads);
    }
    let mut pos = Position::vs(
        gengar_line("Gengar ex", &["Darkness Energy"; 2]),
        gengar_line("Gengar ex", &[]).dmg(160),
    );
    pos.board[1] = pmon("PBL 36", &[]);
    pos.board[OPP_BENCH] = pmon("PBL 36", &[]);
    let mut g = pos.game();
    g.act(ATTACK_0);
    g.act(target(OPP));
    assert_ne!(g.state.phase(), Phase::AwaitChance);
    assert_eq!(g.view().own_prizes_len, 4);
}

/// Mega Gengar ex's Shadowy Concealment: the opponent takes one fewer Prize for a friendly
/// Pokemon KO'd by an ex attacker's damage; copies do not stack.
#[test]
fn mega_gengar_shadowy_concealment_cuts_one_prize_only_against_ex_attackers_and_never_stacks() {
    for (ex_attacker, copies, taken) in [
        (false, 0, 2),
        (false, 1, 2),
        (true, 0, 2),
        (true, 1, 1),
        (true, 2, 1),
    ] {
        let attacker = if ex_attacker {
            mega_gengar_attacker()
        } else {
            haunter_attacker()
        };
        let mut bench = vec![pmon("PBL 36", &[])];
        bench.extend((0..copies).map(|_| gengar_line("Mega Gengar ex", &[])));
        let mut g = ko_gengar_ex(attacker, &bench);
        finish_ko(&mut g, Some(false));
        assert_eq!(
            6 - g.view().own_prizes_len,
            taken,
            "ex={ex_attacker} copies={copies}"
        );
    }
    let mut pos = Position::vs(
        mega_gengar_attacker(),
        gengar_line("Mega Gengar ex", &[]).dmg(130),
    );
    pos.board[1] = pmon("PBL 36", &[]);
    pos.board[OPP_BENCH] = pmon("PBL 36", &[]);
    let mut g = pos.game();
    g.act(ATTACK_0);
    finish_ko(&mut g, None);
    assert_eq!(
        g.view().own_prizes_len,
        4,
        "the holder itself is not covered"
    );
}

#[test]
fn fainting_spell_ko_of_a_mega_attacker_is_not_attack_damage_so_three_prizes_go() {
    let mut g = ko_gengar_ex(mega_gengar_attacker(), &[pmon("PBL 36", &[])]);
    finish_ko(&mut g, Some(true));
    assert_eq!(g.view().opp_prizes_len, 3);
}

/// Void Gale: 230, then one Energy must move from Mega Gengar ex to a Benched Pokemon.
#[test]
fn mega_gengar_void_gale_hits_for_230_and_must_shift_one_energy_to_the_bench() {
    let energy = ["Darkness Energy", "Darkness Energy", "Psychic Energy"];
    let mut pos = Position::vs(
        gengar_line("Mega Gengar ex", &energy),
        gengar_line("Mega Gengar ex", &[]),
    );
    pos.board[1] = pmon("PBL 36", &[]);
    pos.board[2] = mon("Scorbunny", &[]);
    pos.board[OPP_BENCH] = pmon("PBL 36", &[]);
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 230);
    assert!(!g.legal(Action::Done));
    g.act(choose("Psychic Energy"));
    assert!(!g.legal(target(0)));
    g.act(target(2));
    assert_eq!(g.energy(2), [id("Psychic Energy")]);
    assert_eq!(g.energy(0), ids(&["Darkness Energy"; 2]));
    let mut pos = Position::vs(
        gengar_line("Mega Gengar ex", &energy[..2]),
        gengar_line("Mega Gengar ex", &[]),
    );
    pos.board[OPP_BENCH] = pmon("PBL 36", &[]);
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 230);
    assert_eq!(
        g.energy(0),
        ids(&["Darkness Energy"; 2]),
        "no Bench: nothing moves"
    );
}

fn vs_audino(attacker: SettledBoardSlot<'static>) -> Position<'static> {
    let mut pos = Position::vs(attacker, mon("Mega Audino ex", &[]));
    pos.run_seed = 23;
    pos
}

#[test]
fn absol_requires_exactly_six_counters_for_an_effect_ko() {
    for damage in [50, 60, 70] {
        let mut pos = vs_audino(mon("Mega Absol ex", &["Darkness Energy", "Fire Energy"]));
        pos.board[OPP] = pos.board[OPP].dmg(damage);
        pos.board[OPP_BENCH] = mon("Azurill", &[]);
        let mut g = pos.game();
        g.act(ATTACK_0);
        assert_eq!(
            g.view().opp_discard.contains(&id("Mega Audino ex")),
            damage == 60
        );
        assert!(!g.state.settled_main_history().ko_by_attack[1]);
        if damage != 60 {
            assert_eq!(g.damage(OPP), damage);
        }
    }
}

#[test]
fn absol_hits_even_with_an_empty_hand_and_must_discard_one_from_a_revealed_hand() {
    let hand = cards(&["Ultra Ball", "Fire Energy"]);
    for len in 0..=2 {
        let mut pos = vs_audino(mon("Mega Absol ex", &["Darkness Energy"; 3]));
        pos.hand[1] = hand[..len].to_vec();
        let mut g = pos.game();
        assert!(g.view().opp_revealed_hand.is_empty());
        g.act(ATTACK_1);
        assert_eq!(g.damage(OPP), 200);
        if len != 0 {
            let revealed = g.view().opp_revealed_hand;
            assert_eq!(revealed.len(), len);
            for &(def_id, _) in &hand[..len] {
                assert!(revealed.contains(&def_id) && g.legal(choose_def(def_id)));
            }
            assert!(!g.legal(Action::Done));
            g.act(choose_def(hand[len - 1].0));
            assert_eq!(g.view().opp_discard, [hand[len - 1].0]);
        }
        assert_eq!(g.state.phase(), Phase::Main);
        assert_eq!(g.view().opp_hand_len as usize, len.saturating_sub(1) + 1);
    }
}

#[test]
fn darkrai_counts_only_friendly_bench_damage_and_applies_the_bonus_once() {
    for active_damage in [0, 10] {
        for damaged_bench in 0..=2 {
            let mut pos =
                vs_audino(mon("Mega Darkrai ex", &["Darkness Energy"; 2]).dmg(active_damage));
            pos.board[1..=damaged_bench].fill(mon("Azurill", &[]).dmg(10));
            pos.board[OPP_BENCH] = mon("Azurill", &[]).dmg(10);
            let mut g = pos.game();
            g.act(ATTACK_0);
            assert_eq!(g.damage(OPP), if damaged_bench > 0 { 220 } else { 110 });
        }
    }
}

#[test]
fn darkrai_checks_all_five_conditions_before_effect_ko() {
    for condition in [
        0,
        COND_ASLEEP,
        COND_BURNED,
        COND_CONFUSED,
        COND_PARALYZED,
        COND_POISONED,
    ] {
        let mut pos = vs_audino(mon("Mega Darkrai ex", &["Darkness Energy"; 3]));
        pos.board[OPP] = pos.board[OPP].cond(condition);
        pos.board[OPP_BENCH] = mon("Azurill", &[]);
        let mut g = pos.game();
        g.act(ATTACK_1);
        assert_eq!(
            g.view().opp_discard.contains(&id("Mega Audino ex")),
            condition != 0
        );
        assert!(!g.state.settled_main_history().ko_by_attack[1]);
    }
}

fn hydreigon(energy: &[&str]) -> SettledBoardSlot<'static> {
    mon("Hydreigon ex", energy).under(&["Zweilous", "Deino"])
}

#[test]
fn hydreigon_mills_the_opponents_top_three_after_damage() {
    let mut pos = vs_audino(hydreigon(&["Darkness Energy", "Water Energy"]));
    let top = cards(&["Ultra Ball", "Darkness Energy", "Azurill", "Fire Energy"]);
    pos.deck[1] = top.clone();
    let mut g = pos.game();
    g.act(ATTACK_0);
    let v = g.view();
    assert_eq!(g.damage(OPP), 200);
    assert_eq!(v.opp_discard.len(), 3);
    for &(milled, _) in &top[..3] {
        assert!(v.opp_discard.contains(&milled));
    }
    assert_eq!(g.opp_view().own_hand, [top[3].0]);
}

#[test]
fn hydreigon_requires_three_distinct_types_and_hits_distinct_bench_targets() {
    let energy = [
        "Psychic Energy",
        "Darkness Energy",
        "Metal Energy",
        "Water Energy",
    ];
    for idx in 0..3 {
        let mut wrong = energy;
        wrong[idx] = "Water Energy";
        assert!(!vs_audino(hydreigon(&wrong)).game().legal(ATTACK_1));
    }
    for benches in 0..=3 {
        let mut pos = vs_audino(hydreigon(&energy));
        for i in 1..=benches {
            pos.board[OPP + i] = mon("Mega Audino ex", &[]);
        }
        if benches == 2 {
            pos.board[OPP + 2] = pos.board[0];
        }
        let mut g = pos.game();
        g.act(ATTACK_1);
        for i in 1..=benches.min(2) {
            assert!(!g.legal(Action::Done));
            assert!(!g.legal(target(OPP + i - 1)));
            g.act(target(OPP + i));
        }
        assert_eq!(g.state.phase(), Phase::Main);
        assert_eq!(g.damage(OPP), 130);
        for i in 1..=benches {
            let protected_or_unchosen = (benches == 2 && i == 2) || i == 3;
            assert_eq!(
                g.damage(OPP + i),
                if protected_or_unchosen { 0 } else { 130 }
            );
        }
    }
}

#[test]
fn poisonous_musculature_shuffles_searched_deck_and_poisons_only_after_attachment() {
    let mut pos = Position::vs(pmon("SFA 36", &["Fire Energy"]), mon("Mega Audino ex", &[]));
    pos.pad = Pad::Discard;
    pos.deck = [
        cards(&["Darkness Energy", "Darkness Energy", "Fire Energy"]),
        vec![pos.filler; 6],
    ];
    for picks in 0..=2u8 {
        let mut g = pos.game();
        let mut step = g.act(ATTACK_0);
        assert!(!g.legal(choose("Fire Energy")));
        for _ in 0..picks {
            step = g.act(choose("Darkness Energy"));
        }
        if picks < 2 {
            step = g.act(Action::Done);
        }
        let spec = prizeline_core::ChanceSpec::MacroShuffle {
            seat: Seat::P0,
            pile_len: 3 - picks,
        };
        assert_eq!(step, StepOutcome::Chance { spec, outcomes: 1 });
        assert_eq!(
            g.conditions(0),
            0,
            "poison waits for the shuffle to finish the attach"
        );
        g.shuffle();
        let dark = g
            .energy(0)
            .iter()
            .filter(|&&e| e == id("Darkness Energy"))
            .count();
        assert_eq!(dark, usize::from(picks));
        assert_eq!(g.conditions(0), if picks == 0 { 0 } else { COND_POISONED });
    }
    pos.deck[0].clear();
    let mut g = pos.game();
    assert_eq!(g.act(ATTACK_0), StepOutcome::Decision { chooser: Seat::P1 });
    assert_eq!(g.conditions(0), 0);
}

#[test]
fn chain_crazed_checks_only_its_attackers_poison() {
    for (ours, theirs, damage) in [
        (0, 0, 130),
        (0, COND_POISONED, 130),
        (COND_POISONED, 0, 260),
    ] {
        let pos = Position::vs(
            pmon("SFA 36", &["Darkness Energy"; 3]).cond(ours),
            mon("Mega Audino ex", &[]).cond(theirs),
        );
        let mut g = pos.game();
        g.act(ATTACK_1);
        let poison_tick = if theirs == COND_POISONED { 10 } else { 0 };
        assert_eq!(g.damage(OPP), damage + poison_tick);
    }
}

/// `active` vs `opp` with P0's deck empty unless set (spares sit in the discard) and a
/// six-card opposing deck.
pub(super) fn lean_vs(
    active: SettledBoardSlot<'static>,
    opp: SettledBoardSlot<'static>,
) -> Position<'static> {
    let mut pos = Position::vs(active, opp);
    pos.run_seed = 24;
    pos.pad = Pad::Discard;
    pos.deck[1] = vec![pos.filler; 6];
    pos
}

fn zoroark(energy: &[&str]) -> SettledBoardSlot<'static> {
    mon("N's Zoroark ex", energy).under(&["N's Zorua"])
}

#[test]
fn sinister_surge_selects_energy_before_host_and_counts_only_successful_attachments() {
    let toxtricity = || mon("Toxtricity", &[]).under(&["Toxel"]);
    let mut pos = lean_vs(toxtricity(), mon("Mega Rayquaza ex", &[]));
    pos.board[1] = mon("N's Reshiram", &[]);
    let deck = cards(&["Darkness Energy", "Fire Energy", "Ignition Energy"]);
    pos.deck[0] = deck.clone();
    assert!(
        !pos.game().legal(ability(0)),
        "no eligible Benched recipient"
    );
    pos.board[2] = mon("Toxel", &[]);
    pos.board[3] = toxtricity();
    pos.deck[0].clear();
    assert!(!pos.game().legal(ability(0)), "empty deck");
    pos.deck[0] = deck;
    let mut g = pos.game();
    g.act(ability(0));
    assert!(g.legal(choose("Darkness Energy")) && g.legal(Action::Done));
    for other in ["Fire Energy", "Ignition Energy"] {
        assert!(!g.legal(choose(other)));
    }
    g.act(choose("Darkness Energy"));
    assert_eq!(g.legal_actions(), [target(2), target(3)]);
    g.act(target(2));
    assert_eq!(g.damage(2), 0);
    g.shuffle();
    assert_eq!(g.energy(2), [id("Darkness Energy")]);
    assert_eq!(g.damage(2), 20);
    assert!(!g.legal(ability(0)));
    g.act(ability(3));
    assert_eq!(g.legal_actions(), [Action::Done]);
    g.act(Action::Done);
    g.shuffle();
    assert_eq!(g.deck_len(), 2);
    assert_eq!(
        (g.damage(2), g.damage(3)),
        (20, 0),
        "a whiffed search places no counters"
    );

    pos.board[0] = toxtricity();
    pos.board[0].attached_energy = leak(&["Darkness Energy", "Darkness Energy", "Fire Energy"]);
    pos.deck[0].clear();
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 100);
}

#[test]
fn thieving_swipe_requires_one_revealed_card_and_preserves_its_known_bottom_position() {
    let mut pos = lean_vs(
        mon("N's Purrloin", &["Darkness Energy", "Fire Energy"]),
        mon("Mega Rayquaza ex", &[]),
    );
    let mut empty = pos.game();
    empty.act(ATTACK_0);
    assert_eq!(empty.view().opp_deck_len, 5);
    assert_eq!(empty.damage(OPP), 30);
    pos.hand[1] = cards(&["Blowtorch", "Custom Vest"]);
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert_eq!(
        g.view().opp_revealed_hand,
        ids(&["Blowtorch", "Custom Vest"])
    );
    assert!(!g.legal(Action::Done));
    g.act(choose("Blowtorch"));
    let v = g.view();
    assert_eq!(g.damage(OPP), 30);
    assert_eq!(v.opp_hand_len, 2);
    assert_eq!(
        v.opp_deck_known_bottom_groups,
        [(5, 1, vec![id("Blowtorch")])]
    );
    assert!(!v.opp_discard.contains(&id("Blowtorch")));
}

#[test]
fn brute_bonnet_poisons_or_scales_from_the_defenders_existing_counters() {
    let mut g = lean_vs(
        mon("Brute Bonnet", &["Darkness Energy"]).dmg(30),
        mon("Mega Rayquaza ex", &[]),
    )
    .game();
    assert!(!g.legal(ATTACK_1));
    g.act(ATTACK_0);
    assert_eq!((g.damage(OPP), g.conditions(OPP)), (10, COND_POISONED));
    for (prior, total) in [(0, 50), (20, 170)] {
        let bonnet = mon("Brute Bonnet", &["Darkness Energy"; 3]).dmg(30);
        let mut g = lean_vs(bonnet, mon("Mega Rayquaza ex", &[]).dmg(prior)).game();
        g.act(ATTACK_1);
        assert_eq!(g.damage(OPP), total);
    }
}

#[test]
fn pecharunt_increases_only_opposing_poison_while_active_and_locks_one_turn_of_retreat() {
    let energy = ["Darkness Energy", "Psychic Energy"];
    let mut pos = lean_vs(
        mon("Pecharunt", &energy).cond(COND_POISONED),
        mon("Mega Rayquaza ex", &energy),
    );
    pos.board[OPP_BENCH] = mon("Toxel", &[]);
    pos.deck[0] = cards(&energy);
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(0), 10, "own poison ticks normally");
    assert_eq!((g.damage(OPP), g.conditions(OPP)), (70, COND_POISONED));
    assert!(!g.legal(retreat(OPP_BENCH)));
    g.act(Action::EndTurn);
    g.act(Action::EndTurn);
    assert!(g.legal(retreat(OPP_BENCH)));

    pos.board[1] = mon("Pecharunt", &[]);
    pos.board[0] = mon("Brute Bonnet", &[]);
    pos.board[OPP] = pos.board[OPP].cond(COND_POISONED);
    let mut g = pos.game();
    g.act(Action::EndTurn);
    assert_eq!(
        g.damage(OPP),
        10,
        "a Benched Pecharunt does not boost poison"
    );
    assert!(g.legal(retreat(OPP_BENCH)));
}

#[test]
fn chi_yu_ignores_weakness_on_both_sides_of_its_threshold() {
    for (prior, expected) in [(0, 20), (10, 20), (20, 110), (30, 110)] {
        let mut g = lean_vs(
            pmon("PBL 59", &["Darkness Energy"]).dmg(prior),
            pmon("JTG 70", &[]),
        )
        .game();
        assert_eq!(g.spec.def(pid("JTG", "70")).weakness, Some(Element::Darkness));
        g.act(ATTACK_0);
        assert_eq!(g.damage(OPP), expected);
    }
    let mut pos = lean_vs(
        pmon("PBL 59", &["Darkness Energy"]).dmg(30),
        pmon("JTG 70", &[]),
    );
    // Synthetic: a Darkness-resistant defender.
    pos.patch_defs =
        Some(|defs| defs[pid("JTG", "70").0 as usize].resistance = Some(Element::Darkness));
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 80);
}

#[test]
fn spiritomb_checks_the_discard_threshold_and_requires_distinct_targets() {
    let mut pos = lean_vs(
        mon("Spiritomb", &["Psychic Energy"]),
        mon("Mega Rayquaza ex", &[]).dmg(30),
    );
    pos.board[OPP_BENCH] = mon("Brute Bonnet", &[]).dmg(20);
    pos.board[OPP_BENCH + 1] = mon("Toxel", &[]);
    let discard: Vec<_> = [
        printed("PBL 33"),
        printed("PBL 5"),
        card("Banette"),
        printed("PBL 6"),
    ]
    .into_iter()
    .cycle()
    .take(13)
    .collect();
    pos.discard[0] = discard[..12].to_vec();
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 30);
    assert_eq!(g.view().opp_deck_len, 5);
    pos.discard[0] = discard;
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert!(!g.legal(Action::Done));
    g.act(target(OPP));
    assert!(!g.legal(target(OPP)) && !g.legal(Action::Done));
    g.act(target(OPP_BENCH));
    assert_eq!(
        (g.damage(OPP), g.damage(OPP_BENCH), g.damage(OPP_BENCH + 1)),
        (120, 80, 0)
    );
    pos.board[OPP_BENCH] = SettledBoardSlot::default();
    pos.board[OPP_BENCH + 1] = SettledBoardSlot::default();
    let mut g = pos.game();
    g.act(ATTACK_0);
    g.act(target(OPP));
    assert_eq!(g.damage(OPP), 120);
    assert_eq!(g.view().opp_deck_len, 5);
}

#[test]
fn trade_needs_a_discard_and_a_draw_and_tracks_each_copy_separately() {
    let mut pos = lean_vs(zoroark(&[]), mon("Toxel", &[]));
    pos.board[1] = zoroark(&[]);
    let top = cards(&["Fire Energy", "Darkness Energy", "Lightning Energy"]);
    pos.deck[0] = top.clone();
    assert!(!pos.game().legal(ability(0)), "empty hand");
    pos.hand[0] = cards(&["Blowtorch"]);
    pos.deck[0].clear();
    assert!(!pos.game().legal(ability(0)), "empty deck");
    pos.deck[0] = top;
    let mut g = pos.game();
    g.act(ability(0));
    assert!(!g.legal(Action::Done));
    g.act(choose("Blowtorch"));
    assert!(g.discard().contains(&id("Blowtorch")));
    assert_eq!(g.hand().len(), 2);
    assert!(!g.legal(ability(0)));
    g.act(ability(1));
    g.act(choose("Fire Energy"));
    assert_eq!(g.deck_len(), 0);
    assert_eq!(g.hand().len(), 2);
}

#[test]
fn night_joker_uses_the_attackers_counters_and_type_and_only_friendly_n_bench() {
    let mut pos = lean_vs(
        zoroark(&["Darkness Energy"; 2]).dmg(30),
        pmon("JTG 70", &[]).tools(&["Custom Vest"]),
    );
    pos.board[1] = mon("N's Reshiram", &[]).dmg(10);
    pos.board[2] = mon("Toxel", &[]);
    pos.board[OPP_BENCH] = mon("N's Reshiram", &[]);
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert_eq!(g.legal_actions(), [target(1)]);
    g.act(target(1));
    g.act(count(0));
    assert_eq!(g.damage(OPP), 120);
}

#[test]
fn toxel_searches_for_basic_creatures_within_bench_capacity() {
    let mut pos = Position::vs(mon("Toxel", &["Darkness Energy"]), pmon("JTG 70", &[]));
    pos.run_seed = 17;
    pos.deck[0] = cards(&["N's Reshiram", "Drakloak", "N's Zorua"]);
    let mut g = pos.game();
    let deck_size = g.deck_len();
    g.act(ATTACK_0);
    assert_eq!(
        sorted(g.legal_actions()),
        sorted(vec![
            Action::Done,
            choose("N's Reshiram"),
            choose("N's Zorua")
        ])
    );
    let mut declined = g.fork();
    declined.act(Action::Done);
    declined.shuffle();
    assert_eq!(declined.deck_len(), deck_size);
    g.act(choose("N's Reshiram"));
    g.act(choose("N's Zorua"));
    g.shuffle();
    assert_eq!(g.deck_len(), deck_size - 2);
    assert_eq!(
        (g.slot_def(1), g.slot_def(2)),
        (Some(id("N's Reshiram")), Some(id("N's Zorua")))
    );
    assert_eq!(g.damage(OPP), 0);

    pos.board[1..5].fill(mon("Dreepy", &[]));
    let mut g = pos.game();
    g.act(ATTACK_0);
    g.act(choose("N's Reshiram"));
    g.shuffle();
    assert_eq!(
        g.slot_def(5),
        Some(id("N's Reshiram")),
        "one open bench slot caps the search"
    );
    pos.board[5] = mon("N's Zorua", &[]);
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert_eq!(
        (g.view().phase, g.view().active_seat),
        (Phase::Main, Seat::P1),
        "a full bench skips the search"
    );
    assert!(g.view().own_deck_known_multiset.is_empty());
    pos.board[0] = mon("Toxel", &["Darkness Energy", "Psychic Energy"]);
    let mut g = pos.game();
    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 40);
}

#[test]
fn subjugating_chains_excludes_pecharunt_and_poisons_its_target_once_per_turn() {
    let mut pos = Position::vs(mon("Toxel", &[]), mon("Mega Kangaskhan ex", &[]));
    pos.board[1] = mon("Pecharunt ex", &[]);
    pos.board[2] = pmon("SFA 93", &[]);
    pos.board[3] = mon("Tatsugiri", &[]);
    assert!(
        !pos.game().legal(ability(1)),
        "no non-Pecharunt Darkness creature on the bench"
    );
    pos.board[4] = pmon("PFL 60", &["Darkness Energy"]).tools(&["Binding Mochi"]);
    let mut g = pos.game();
    assert!(g.legal(ability(2)));
    g.act(ability(1));
    assert_eq!(g.legal_actions(), [target(4)]);
    g.act(target(4));
    assert_eq!(g.slot_def(0), Some(pid("PFL", "60")));
    assert_eq!(g.conditions(0), COND_POISONED);
    assert_eq!(g.slot_def(4), Some(id("Toxel")));
    assert_eq!(g.conditions(4), 0);
    assert!(
        !g.legal(ability(1)) && !g.legal(ability(2)),
        "once per turn across copies"
    );
    g.act(ATTACK_0);
    assert_eq!(
        g.damage(OPP),
        30 + 40,
        "Binding Mochi on a poisoned attacker"
    );
}

#[test]
fn irritated_outburst_scales_with_opponents_prizes_taken() {
    for taken in [0, 1, 4] {
        let mut pos = Position::vs(
            mon("Pecharunt ex", &["Darkness Energy"; 2]),
            mon("Mega Kangaskhan ex", &[]),
        );
        pos.prizes[1].truncate(6 - taken);
        pos.hand[1] = vec![pos.filler; taken];
        let mut g = pos.game();
        g.act(ATTACK_0);
        assert_eq!(g.damage(OPP), 60 * taken as u16);
    }
}

#[test]
fn carvanha_reckless_charge_applies_recoil_alongside_attack_damage() {
    let mut pos = Position::vs(
        pmon("PFL 60", &["Darkness Energy"]),
        mon("Mega Kangaskhan ex", &[]),
    );
    pos.board[1] = mon("Toxel", &[]);
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert_eq!((g.damage(0), g.damage(OPP)), (10, 30));
    pos.board[0].damage = 60;
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert!(g.discard().contains(&pid("PFL", "60")));
    assert_eq!(g.damage(OPP), 30);
    assert_eq!(g.view().opp_prizes_len, 5);
    g.act(target(1));
    assert_eq!(g.slot_def(0), Some(id("Toxel")));
}

#[test]
fn sharpedo_evolves_from_carvanha_and_its_damage_bonus_is_flat() {
    for (damage, expected) in [(0, 120), (10, 270), (60, 270)] {
        let mut pos = Position::vs(
            pmon("PFL 60", &["Darkness Energy"; 2]).dmg(damage),
            mon("Mega Kangaskhan ex", &[]),
        );
        pos.board[1] = mon("Toxel", &[]);
        pos.hand[0] = cards(&["Mega Sharpedo ex"]);
        let mut g = pos.game();
        assert!(!g.legal(evolve("Mega Sharpedo ex", 1)));
        g.act(evolve("Mega Sharpedo ex", 0));
        assert_eq!(g.slot_def(0), Some(id("Mega Sharpedo ex")));
        assert_eq!(g.slot(0).under_evolutions, [pid("PFL", "60")]);
        assert_eq!(g.damage(0), damage);
        g.act(ATTACK_1);
        assert_eq!(g.damage(OPP), expected);
    }
    let mut pos = Position::vs(
        pmon("PFL 60", &["Darkness Energy"]),
        mon("Mega Kangaskhan ex", &[]),
    );
    pos.board[1] = mon("Toxel", &[]);
    pos.hand[0] = cards(&["Mega Sharpedo ex"]);
    pos.deck[0] = cards(&["Fire Energy", "Psychic Energy", "Water Energy"]);
    let mut g = pos.game();
    g.act(evolve("Mega Sharpedo ex", 0));
    assert!(!g.legal(ATTACK_1));
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 70);
    assert_eq!(sorted(g.hand()), ids(&["Fire Energy", "Psychic Energy"]));
}
