//! Independently verified Standard printings for the Wave 3j shard (Trainers & Techs).
//!
//! Assigned printings skipped because `prizeline-core` lacks an exact primitive:
//! - Xerosic's Machinations (SFA/64) and Hand Trimmer (TEF/150): `DiscardHandDownTo`
//!   gives each owner the discard choices, but legality needs a public opposing hand-size
//!   threshold. The verifier rejects even `HasZoneMatching(Hand, Any)` on the opponent.
//! - Rabsca (TEF/24): no passive prevents both attack damage and attack effects on every
//!   friendly Benched creature (`PreventBenchAttackDamageNonRuleBox` covers damage to
//!   non-Rule-Box creatures only; `PreventBenchDamageToSelf` covers the host only).
//! - Lisia's Appeal (SSP/179): the filtered switch can select a Basic, but the play
//!   precondition cannot require a Basic on the opposing Bench specifically.
//! - Punk Helmet (PFL/92): the damage trigger captures the attacker, but tests the
//!   defender's element at dispatch. An intervening switch can replace the damaged host.
//! - Hop's Bag (JTG/147): no `CardFilter` combines Basic stage with a trait mask, and
//!   `PickDest::ActorBench` rejects `CardFilter::HasTrait`.
//! - Postwick (JTG/154): `DamageBoostForTrait` is only read from board-slot passives of the
//!   attacker's seat; no Stadium passive boosts trait attackers for both players.
//! - Hop's Snorlax (JTG/117): `DamageBoostForTrait` stacks per source in play; the printed
//!   boost must not stack across copies.

use crate::{
    CardProvenance, CardVerificationStatus, PrintingAlias, StandardCardEntry,
    author::{CardDraft, attack, pick, prog},
    traits::TRAIT_MEGA,
};
use prizeline_core::{
    BoardFilter, CardFilter, Condition, Element, EnergyCost, PickDest, PickZone,
    RelSeat::{Actor, Opponent},
    bytecode::TopDeckRest,
};
use prizeline_dsl::{
    BuildError, CardSupertype, CreatureStage, EffectCategory as Effect, ElementType,
    ProgramBuilder, RulingRef, TrainerKind,
};

const fn verified(source: &'static str, note: &'static str) -> CardProvenance {
    CardProvenance {
        status: CardVerificationStatus::Verified,
        ruling: RulingRef { source, note },
    }
}

const fn trainer(
    canonical_name: &'static str,
    canonical_set: &'static str,
    canonical_number: &'static str,
    kind: TrainerKind,
    is_ace_spec: bool,
    categories: &'static [Effect],
    provenance: CardProvenance,
) -> StandardCardEntry {
    StandardCardEntry {
        canonical_name,
        canonical_set,
        canonical_number,
        supertype: CardSupertype::Trainer,
        stage: None,
        trainer_kind: Some(kind),
        energy_kind: None,
        element: None,
        hp: 0,
        prize_value: 1,
        trait_mask: 0,
        has_rule_box: false,
        is_ace_spec,
        is_tera: false,
        categories,
        provenance,
    }
}

pub const ENTRIES: &[StandardCardEntry] = &[
    trainer(
        "Miracle Headset",
        "SSP",
        "183",
        TrainerKind::Item,
        true,
        &[Effect::DiscardRecovery],
        verified(
            "https://limitlesstcg.com/cards/SSP/183",
            "ACE SPEC. Return one or two Supporters from the public discard pile to hand; playable only while the discard holds a Supporter.",
        ),
    ),
    StandardCardEntry {
        canonical_name: "Rellor",
        canonical_set: "TEF",
        canonical_number: "23",
        supertype: CardSupertype::Creature,
        stage: Some(CreatureStage::Basic),
        trainer_kind: None,
        energy_kind: None,
        element: Some(ElementType::Grass),
        hp: 50,
        prize_value: 1,
        trait_mask: 0,
        has_rule_box: false,
        is_ace_spec: false,
        is_tera: false,
        categories: &[Effect::ActiveAttackDamage],
        provenance: verified(
            "https://limitlesstcg.com/cards/TEF/23",
            "Basic Grass, 50 HP, Fire weakness, retreat 1. One Colorless pays for 30 to the defender plus 10 recoil to the attacker.",
        ),
    },
    trainer(
        "Brilliant Blender",
        "SSP",
        "164",
        TrainerKind::Item,
        true,
        &[Effect::DeckSearchAndShuffle],
        verified(
            "https://limitlesstcg.com/cards/SSP/164",
            "ACE SPEC. Privately search the deck, send one through five chosen cards to the discard pile, then randomize the deck.",
        ),
    ),
    trainer(
        "Pokémon Catcher",
        "POR",
        "82",
        TrainerKind::Item,
        false,
        &[Effect::CoinFlipChance, Effect::SwitchActive],
        verified(
            "https://limitlesstcg.com/cards/POR/82",
            "Needs an opposing Benched creature. On a heads flip the user promotes an opposing Benched creature of their choice; tails does nothing.",
        ),
    ),
    trainer(
        "Hassel",
        "TWM",
        "151",
        TrainerKind::Supporter,
        false,
        &[Effect::DeckSearchAndShuffle],
        verified(
            "https://limitlesstcg.com/cards/TWM/151",
            "Gated on a friendly Knock Out during the previous opposing turn. Privately keep one to three of the first eight deck cards, then randomize the rest back in.",
        ),
    ),
    trainer(
        "Lucian",
        "TWM",
        "157",
        TrainerKind::Supporter,
        false,
        &[Effect::HandShuffleDraw, Effect::CoinFlipChance],
        verified(
            "https://limitlesstcg.com/cards/TWM/157",
            "Both hands go to the bottom of their decks in random order. If at least one card moved, each seat flips once and draws six on heads or three on tails.",
        ),
    ),
    trainer(
        "Mega Signal",
        "MEG",
        "121",
        TrainerKind::Item,
        false,
        &[Effect::DeckSearchAndShuffle],
        verified(
            "https://limitlesstcg.com/cards/MEG/121",
            "Search the deck for at most one Mega Evolution ex creature, show it, add it to hand, then randomize the deck.",
        ),
    ),
    trainer(
        "Roto-Stick",
        "PRE",
        "127",
        TrainerKind::Item,
        false,
        &[Effect::DeckSearchAndShuffle],
        verified(
            "https://limitlesstcg.com/cards/PRE/127",
            "Inspect the first four privately. Any Supporters the player keeps become public as they enter hand. Randomize the remaining deck.",
        ),
    ),
    trainer(
        "Repel",
        "MEG",
        "126",
        TrainerKind::Item,
        false,
        &[Effect::SwitchActive],
        verified(
            "https://limitlesstcg.com/cards/MEG/126",
            "Requires an occupied opposing Bench. The other player chooses which of their Benched creatures replaces their Active.",
        ),
    ),
];

const fn alias(
    set: &'static str,
    number: &'static str,
    canonical_set: &'static str,
    canonical_number: &'static str,
) -> PrintingAlias {
    PrintingAlias {
        set,
        number,
        canonical_set,
        canonical_number,
    }
}

pub const PRINTING_ALIASES: &[PrintingAlias] = &[
    alias("SVI", "187", "POR", "82"),
    alias("TWM", "205", "TWM", "151"),
    alias("TWM", "208", "TWM", "157"),
    alias("ASC", "193", "MEG", "121"),
    alias("MEG", "171", "MEG", "121"),
];

fn trainer_draft(f: impl FnOnce(&mut ProgramBuilder)) -> Result<CardDraft, BuildError> {
    Ok(CardDraft {
        trainer: Some(prog(f)?),
        ..CardDraft::default()
    })
}

pub fn author_card(entry: &StandardCardEntry) -> Option<Result<CardDraft, BuildError>> {
    use PickDest::{ActorDiscard, ActorHand};
    use PickZone::{Deck, Discard};

    let build = || -> Result<Option<CardDraft>, BuildError> {
        let draft = match (entry.canonical_set, entry.canonical_number) {
            ("SSP", "183") => trainer_draft(|b| {
                b.precondition(Condition::HasZoneMatching {
                    seat: Actor,
                    zone: Discard,
                    filter: CardFilter::Supporter,
                    min: 1,
                });
                pick(b, Discard, CardFilter::Supporter, 1, 2, ActorHand, true);
            })?,
            ("TEF", "23") => CardDraft {
                weakness: Some(Element::Fire),
                retreat: 1,
                attacks: vec![attack(EnergyCost::colorless(1), 30, |b| {
                    b.deal_active_damage(30).self_attack_damage(10);
                })?],
                ..CardDraft::default()
            },
            ("SSP", "164") => trainer_draft(|b| {
                b.precondition(Condition::DeckNonEmpty(Actor));
                pick(b, Deck, CardFilter::Any, 1, 5, ActorDiscard, false);
                b.shuffle_deck(Actor);
            })?,
            ("POR", "82") => trainer_draft(|b| {
                b.precondition(Condition::HasBenchCreature(Opponent))
                    .on_heads(|b| {
                        b.switch_active(Opponent);
                    });
            })?,
            ("TWM", "151") => trainer_draft(|b| {
                b.preconditions([Condition::OppKoLastTurn, Condition::DeckNonEmpty(Actor)])
                    .top_deck_pick(8, 1, 3, CardFilter::Any, TopDeckRest::ShuffleIntoDeck);
            })?,
            ("TWM", "157") => trainer_draft(|b| {
                let actor_moved = b.declare_label();
                let draws = b.declare_label();
                b.any_preconditions([
                    Condition::HasHandDiscardable(1),
                    Condition::HandNonEmpty(Opponent),
                ])
                .shuffle_hand_to_bottom_deck(Actor)
                    .jump_if_to(Condition::LastCountPositive, actor_moved)
                    .shuffle_hand_to_bottom_deck(Opponent)
                    .jump_if_to(Condition::LastCountPositive, draws)
                    .halt()
                    .bind_label(actor_moved)
                    .shuffle_hand_to_bottom_deck(Opponent)
                    .bind_label(draws);
                for seat in [Actor, Opponent] {
                    b.coin_flip(
                        |b| {
                            b.draw(seat, 6);
                        },
                        |b| {
                            b.draw(seat, 3);
                        },
                    );
                }
            })?,
            ("MEG", "121") => trainer_draft(|b| {
                b.precondition(Condition::DeckNonEmpty(Actor));
                pick(
                    b,
                    Deck,
                    CardFilter::HasTrait(TRAIT_MEGA),
                    0,
                    1,
                    ActorHand,
                    true,
                );
                b.shuffle_deck(Actor);
            })?,
            ("PRE", "127") => trainer_draft(|b| {
                // A nonempty deck still gets shuffled when all four inspected cards are kept.
                b.precondition(Condition::DeckNonEmpty(Actor))
                    .top_deck_pick_revealed(4, 0, 4, CardFilter::Supporter, TopDeckRest::Bottom)
                    .when(Condition::DeckNonEmpty(Actor), |b| {
                        b.shuffle_deck(Actor);
                    });
            })?,
            ("MEG", "126") => trainer_draft(|b| {
                b.precondition(Condition::HasBenchCreature(Opponent))
                    .switch_active_filtered(Opponent, Opponent, BoardFilter::Any);
            })?,
            _ => return Ok(None),
        };
        Ok(Some(draft))
    };
    build().transpose()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        PrintingId, compile_standard_card_pool, parse_and_validate_standard_deck, resolve_printing,
        worlds_2026::{card_def_id, render_card_text, resolved_deck_def_ids},
    };
    use prizeline_core::state::SEAT_FLAG_KO_DURING_OPP_LAST_TURN;
    use prizeline_core::{
        Action, CardDefId, FormatConfig, MAX_BOARD_SLOTS, MatchSpec, MatchState, Phase, PlayerView,
        PublicEvent, Seat, SettledBoardSlot, SettledMainSnapshot, Stage, Supertype,
        TrainerKind as CoreTrainerKind, active_slot,
    };
    use prizeline_dsl::{render_program_text, verify_program, verify_ruling_ref};

    const OPP_ACTIVE: usize = active_slot(Seat::P1);
    const OPP_BENCH: usize = OPP_ACTIVE + 1;

    fn id(name: &str) -> CardDefId {
        card_def_id(name).unwrap()
    }

    fn card(name: &str) -> (CardDefId, i32) {
        (id(name), 0)
    }

    fn cards(names: &[&str]) -> Vec<(CardDefId, i32)> {
        names.iter().map(|n| card(n)).collect()
    }

    fn basic(name: &str) -> SettledBoardSlot<'static> {
        SettledBoardSlot {
            root: Some(card(name)),
            turn_entered: 1,
            ..SettledBoardSlot::default()
        }
    }

    fn play(name: &str) -> Action {
        Action::PlayTrainer { def_id: id(name) }
    }

    fn choose(name: &str) -> Action {
        Action::ChooseCardDef { def_id: id(name) }
    }

    #[derive(Default)]
    struct Zones<'a> {
        deck_top: &'a [&'a str],
        hand: &'a [&'a str],
        discard: &'a [&'a str],
        opp_hand: &'a [&'a str],
        flags: [u8; 2],
    }

    struct Game {
        spec: MatchSpec,
        state: MatchState,
    }

    impl Game {
        /// Settled turn-3 Main phase for P0 with explicit board and zones; decks are padded
        /// with Psychic Energy below the listed top cards.
        fn new(board: &[SettledBoardSlot<'_>; MAX_BOARD_SLOTS], zones: &Zones<'_>) -> Self {
            let filler = card("Psychic Energy");
            let prizes = [filler; 6];
            let hands = [cards(zones.hand), cards(zones.opp_hand)];
            let discards = [cards(zones.discard), Vec::new()];
            let tops = [cards(zones.deck_top), Vec::new()];
            let build = |seat: usize, slots: &[SettledBoardSlot<'_>]| {
                let in_play = slots
                    .iter()
                    .flat_map(|slot| {
                        slot.root
                            .iter()
                            .chain(slot.under_evolutions)
                            .chain(slot.attached_energy)
                            .chain(slot.attached_tools)
                    })
                    .copied()
                    .collect::<Vec<_>>();
                let mut pile = tops[seat].clone();
                pile.resize(
                    60 - in_play.len() - prizes.len() - hands[seat].len() - discards[seat].len(),
                    filler,
                );
                let defs = in_play
                    .iter()
                    .chain(&prizes)
                    .chain(&hands[seat])
                    .chain(&discards[seat])
                    .chain(&pile)
                    .map(|&(def, _)| def)
                    .collect::<Vec<_>>();
                (defs, pile)
            };
            let (p0, pile0) = build(0, &board[..OPP_ACTIVE]);
            let (p1, pile1) = build(1, &board[OPP_ACTIVE..]);
            let pool = compile_standard_card_pool().unwrap();
            let spec = MatchSpec::with_programs(
                FormatConfig::STANDARD_2026_02,
                pool.card_defs,
                pool.programs,
                &p0,
                &p1,
            )
            .unwrap();
            let snapshot = SettledMainSnapshot {
                run_seed: 17,
                episode_id: 0,
                turn: 3,
                first_seat: Seat::P0,
                active_seat: Seat::P0,
                flags: zones.flags,
                bench_limit: [5; 2],
                ability_group_used: [0; 2],
                effects: &[],
                stadium: None,
                stadium_partner: None,
                second_attack_only: false,
                board_slots: board,
                hand: [&hands[0], &hands[1]],
                discard: [&discards[0], &discards[1]],
                lost: [&[]; 2],
                deck: [&pile0, &pile1],
                prizes: [&prizes, &prizes],
            };
            let (state, _) = MatchState::from_settled_main_snapshot(&spec, &snapshot).unwrap();
            Self { spec, state }
        }

        fn view(&self) -> PlayerView {
            self.state.player_view(&self.spec, Seat::P0)
        }

        fn opp_view(&self) -> PlayerView {
            self.state.player_view(&self.spec, Seat::P1)
        }

        fn legal(&self, action: Action) -> bool {
            self.state.legal_actions(&self.spec).contains(&action)
        }

        fn act(&mut self, action: Action) {
            self.state
                .apply_action(&self.spec, action)
                .unwrap_or_else(|err| panic!("{action:?}: {err:?}"));
            self.state.verify_invariants().unwrap();
        }

        /// Resolve every pending chance node: single-outcome nodes (shuffles) take outcome 0,
        /// two-outcome coin flips consume `coins` in order (`1` = heads, `0` = tails).
        fn resolve(&mut self, coins: &[u16]) {
            let mut coins = coins.iter().copied();
            while self.state.phase() == Phase::AwaitChance {
                let is_coin = self.state.snapshot().apply_chance(&self.spec, 1).is_ok();
                let outcome = if is_coin {
                    coins.next().expect("unexpected coin flip")
                } else {
                    0
                };
                self.state.apply_chance(&self.spec, outcome).unwrap();
                self.state.verify_invariants().unwrap();
            }
            assert_eq!(coins.next(), None, "unused coin outcomes");
        }

        fn damage(&self, slot: usize) -> u16 {
            self.view().board[slot].as_ref().unwrap().damage
        }
    }

    fn board_with(
        active: &'static str,
        opp_active: &'static str,
    ) -> [SettledBoardSlot<'static>; MAX_BOARD_SLOTS] {
        let mut board = [SettledBoardSlot::default(); MAX_BOARD_SLOTS];
        board[0] = basic(active);
        board[OPP_ACTIVE] = basic(opp_active);
        board
    }

    #[test]
    fn every_printing_is_verified_compiles_renders_and_resolves_aliases() {
        let pool = compile_standard_card_pool().unwrap();
        let rellors = [id("Rellor"); 60];
        let spec = MatchSpec::with_programs(
            FormatConfig::STANDARD_2026_02,
            pool.card_defs.clone(),
            pool.programs.clone(),
            &rellors,
            &rellors,
        )
        .unwrap();
        assert_eq!(ENTRIES.len(), 9);
        for entry in ENTRIES {
            assert_eq!(entry.provenance.status, CardVerificationStatus::Verified);
            verify_ruling_ref(&entry.provenance.ruling).unwrap();
            assert_eq!(
                entry.provenance.ruling.source,
                format!(
                    "https://limitlesstcg.com/cards/{}/{}",
                    entry.canonical_set, entry.canonical_number
                )
            );
            let idx = resolve_printing(&PrintingId::new(
                entry.canonical_set,
                entry.canonical_number,
            ))
            .unwrap();
            assert_eq!(id(entry.canonical_name).0 as usize, idx);
            let def = spec.def(CardDefId(idx as u16));
            let text = render_card_text(entry, def, spec.programs());
            assert_eq!(text, pool.card_text[idx]);
            assert!(
                !text.trim().is_empty() && !text.contains("No effect."),
                "{text}"
            );
            let programs = def
                .attacks
                .iter()
                .flatten()
                .map(|a| a.program.unwrap())
                .chain(def.trainer_program)
                .chain(def.trigger.map(|t| t.program))
                .collect::<Vec<_>>();
            assert!(!programs.is_empty(), "{}", entry.canonical_name);
            for pid in programs {
                verify_program(spec.program(pid)).unwrap();
                assert!(!render_program_text(spec.program(pid)).trim().is_empty());
            }
        }
        for a in PRINTING_ALIASES {
            let canonical =
                resolve_printing(&PrintingId::new(a.canonical_set, a.canonical_number)).unwrap();
            assert_eq!(
                resolve_printing(&PrintingId::new(a.set, a.number)),
                Some(canonical)
            );
        }
        let deck = parse_and_validate_standard_deck(
            "2 Rellor TEF 23\n1 Pokémon Catcher POR 82\n1 Pokémon Catcher SVI 187\n1 Hassel TWM 205\n1 Lucian TWM 208\n1 Mega Signal ASC 193\n1 Mega Signal MEG 171\n1 Miracle Headset SSP 183\n51 Grass Energy MEE 9",
        )
        .unwrap();
        let deck = resolved_deck_def_ids(&deck);
        assert_eq!(deck[2], deck[3]);
        assert_eq!(deck[6], id("Mega Signal"));
        assert_eq!(deck[7], id("Mega Signal"));
    }

    #[test]
    fn compiled_faces_match_the_printings() {
        let pool = compile_standard_card_pool().unwrap();
        let rellor = &pool.card_defs[id("Rellor").0 as usize];
        assert_eq!(rellor.supertype, Supertype::Creature);
        assert_eq!(rellor.stage, Some(Stage::Basic));
        assert_eq!(rellor.element, Element::Grass);
        assert_eq!(
            (
                rellor.hp,
                rellor.weakness,
                rellor.resistance,
                rellor.retreat_cost
            ),
            (50, Some(Element::Fire), None, 1)
        );
        let atk = rellor.attacks[0].unwrap();
        assert_eq!((atk.cost, atk.base_damage), (EnergyCost::colorless(1), 30));
        assert!(rellor.attacks[1].is_none() && rellor.ability.is_none());

        for (name, kind, ace) in [
            ("Miracle Headset", CoreTrainerKind::Item, true),
            ("Brilliant Blender", CoreTrainerKind::Item, true),
            ("Pokémon Catcher", CoreTrainerKind::Item, false),
            ("Hassel", CoreTrainerKind::Supporter, false),
            ("Lucian", CoreTrainerKind::Supporter, false),
            ("Mega Signal", CoreTrainerKind::Item, false),
            ("Roto-Stick", CoreTrainerKind::Item, false),
            ("Repel", CoreTrainerKind::Item, false),
        ] {
            let def = &pool.card_defs[id(name).0 as usize];
            assert_eq!(def.supertype, Supertype::Trainer, "{name}");
            assert_eq!(def.trainer_kind, Some(kind), "{name}");
            assert_eq!(def.is_ace_spec, ace, "{name}");
            assert!(def.trainer_program.is_some());
        }
    }

    #[test]
    fn rellor_hits_for_thirty_and_takes_ten_recoil() {
        let energy = [card("Grass Energy")];
        let mut board = board_with("Rellor", "Dhelmise");
        board[0].attached_energy = &energy;
        let mut g = Game::new(&board, &Zones::default());
        g.act(Action::Attack { attack_idx: 0 });
        assert_eq!(g.damage(OPP_ACTIVE), 30);
        assert_eq!(g.damage(0), 10);
    }

    #[test]
    fn miracle_headset_needs_a_discarded_supporter_and_returns_at_most_two() {
        let board = board_with("Rellor", "Dhelmise");
        let no_target = Game::new(
            &board,
            &Zones {
                hand: &["Miracle Headset"],
                discard: &["Mega Signal", "Grass Energy"],
                ..Zones::default()
            },
        );
        assert!(!no_target.legal(play("Miracle Headset")));

        let mut g = Game::new(
            &board,
            &Zones {
                hand: &["Miracle Headset"],
                discard: &["Hassel", "Lucian", "Hassel", "Mega Signal"],
                ..Zones::default()
            },
        );
        g.act(play("Miracle Headset"));
        assert!(!g.legal(Action::Done));
        assert!(!g.legal(choose("Mega Signal")));
        g.act(choose("Hassel"));
        assert!(g.legal(Action::Done));
        g.act(choose("Lucian"));
        let v = g.view();
        assert_eq!(v.phase, Phase::Main);
        assert_eq!(v.own_hand.len(), 2);
        assert!(v.own_hand.contains(&id("Hassel")) && v.own_hand.contains(&id("Lucian")));
        let mut discard = v.own_discard.clone();
        discard.sort();
        let mut expected = vec![id("Hassel"), id("Mega Signal"), id("Miracle Headset")];
        expected.sort();
        assert_eq!(discard, expected);
    }

    #[test]
    fn brilliant_blender_discards_one_to_five_searched_cards_then_shuffles() {
        let board = board_with("Rellor", "Dhelmise");
        let top = [
            "Hassel",
            "Lucian",
            "Rellor",
            "Pokémon Catcher",
            "Grass Energy",
            "Mega Signal",
        ];
        let mut g = Game::new(
            &board,
            &Zones {
                hand: &["Brilliant Blender"],
                deck_top: &top,
                ..Zones::default()
            },
        );
        let deck_before = g.view().own_deck_len;
        g.act(play("Brilliant Blender"));
        assert!(!g.legal(Action::Done), "unrestricted search requires at least 1 discard");
        for name in &top[..5] {
            g.act(choose(name));
        }
        g.resolve(&[]);
        let v = g.view();
        assert_eq!(v.phase, Phase::Main);
        assert_eq!(v.own_deck_len, deck_before - 5);
        assert_eq!(v.own_discard.len(), 6);
        for name in top[..5].iter().chain(&["Brilliant Blender"]) {
            assert!(v.own_discard.contains(&id(name)), "{name}");
            assert!(g.opp_view().opp_discard.contains(&id(name)), "{name}");
        }
        assert!(!v.own_discard.contains(&id("Mega Signal")));
    }

    #[test]
    fn pokemon_catcher_needs_an_opposing_bench_and_switches_only_on_heads() {
        let board = board_with("Rellor", "Dhelmise");
        let zones = Zones {
            hand: &["Pokémon Catcher"],
            ..Zones::default()
        };
        assert!(!Game::new(&board, &zones).legal(play("Pokémon Catcher")));

        let mut board = board;
        board[OPP_BENCH] = basic("Yveltal");
        board[OPP_BENCH + 1] = basic("Rellor");
        for (coin, expected_active) in [(1, "Rellor"), (0, "Dhelmise")] {
            let mut g = Game::new(&board, &zones);
            g.act(play("Pokémon Catcher"));
            g.resolve(&[coin]);
            if coin == 1 {
                assert_eq!(
                    g.view().legal_actions,
                    [
                        Action::ChooseSlot {
                            slot: OPP_BENCH as u8
                        },
                        Action::ChooseSlot {
                            slot: OPP_BENCH as u8 + 1
                        },
                    ]
                );
                g.act(Action::ChooseSlot {
                    slot: OPP_BENCH as u8 + 1,
                });
            }
            let v = g.view();
            assert_eq!(v.phase, Phase::Main);
            assert_eq!(
                v.board[OPP_ACTIVE].as_ref().unwrap().root_def,
                Some(id(expected_active))
            );
            assert_eq!(v.own_discard, [id("Pokémon Catcher")]);
        }
    }

    #[test]
    fn hassel_requires_a_knock_out_last_turn_and_keeps_up_to_three_of_eight() {
        let board = board_with("Rellor", "Dhelmise");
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
        let zones = |flags| Zones {
            hand: &["Hassel"],
            deck_top: &top,
            flags,
            ..Zones::default()
        };
        assert!(!Game::new(&board, &zones([0, 0])).legal(play("Hassel")));
        assert!(
            !Game::new(&board, &zones([0, SEAT_FLAG_KO_DURING_OPP_LAST_TURN]))
                .legal(play("Hassel"))
        );

        let mut g = Game::new(&board, &zones([SEAT_FLAG_KO_DURING_OPP_LAST_TURN, 0]));
        let deck_before = g.view().own_deck_len;
        g.act(play("Hassel"));
        assert_eq!(g.view().own_revealed.len(), 8);
        assert!(!g.legal(Action::Done), "unrestricted top-8 pick requires at least 1");
        assert!(!g.legal(choose("Miracle Headset")));
        for name in ["Brilliant Blender", "Rellor", "Ultra Ball"] {
            g.act(choose(name));
        }
        g.resolve(&[]);
        let v = g.view();
        assert_eq!(v.phase, Phase::Main);
        assert_eq!(v.own_hand.len(), 3);
        for name in ["Brilliant Blender", "Rellor", "Ultra Ball"] {
            assert!(v.own_hand.contains(&id(name)));
        }
        assert_eq!(v.own_deck_len, deck_before - 3);
        assert!(v.public_events.is_empty());
        assert_eq!(g.opp_view().opp_hand_len, 3);
    }

    #[test]
    fn lucian_bottoms_both_hands_and_draws_by_each_coin() {
        let board = board_with("Rellor", "Dhelmise");
        // Both hands non-empty: P0 heads draws six, P1 tails draws three.
        let mut g = Game::new(
            &board,
            &Zones {
                hand: &["Lucian", "Hassel", "Rellor"],
                opp_hand: &["Grass Energy", "Pokémon Catcher", "Hassel", "Rellor"],
                ..Zones::default()
            },
        );
        let (own_deck, opp_deck) = (g.view().own_deck_len, g.view().opp_deck_len);
        g.act(play("Lucian"));
        g.resolve(&[1, 0]);
        let v = g.view();
        assert_eq!(v.phase, Phase::Main);
        assert_eq!((v.own_hand.len(), v.opp_hand_len), (6, 3));
        assert_eq!(v.own_deck_len, own_deck + 2 - 6);
        assert_eq!(v.opp_deck_len, opp_deck + 4 - 3);
        assert_eq!(v.own_discard, [id("Lucian")]);

        // Only the opponent had cards: both seats still flip (P0 tails, P1 heads).
        let mut g = Game::new(
            &board,
            &Zones {
                hand: &["Lucian"],
                opp_hand: &["Grass Energy"],
                ..Zones::default()
            },
        );
        g.act(play("Lucian"));
        g.resolve(&[0, 1]);
        let v = g.view();
        assert_eq!((v.own_hand.len(), v.opp_hand_len), (3, 6));

        // Neither hand held another card: Lucian cannot be played for zero effect.
        let g = Game::new(
            &board,
            &Zones {
                hand: &["Lucian"],
                ..Zones::default()
            },
        );
        assert!(!g.legal(play("Lucian")));
    }

    #[test]
    fn mega_signal_finds_only_a_mega_ex_and_reveals_it() {
        let board = board_with("Rellor", "Dhelmise");
        let mut g = Game::new(
            &board,
            &Zones {
                hand: &["Mega Signal"],
                deck_top: &["Rellor", "Mega Lucario ex", "Hassel"],
                ..Zones::default()
            },
        );
        g.act(play("Mega Signal"));
        assert!(g.legal(Action::Done));
        assert!(!g.legal(choose("Rellor")));
        assert!(!g.legal(choose("Hassel")));
        g.act(choose("Mega Lucario ex"));
        g.resolve(&[]);
        let v = g.view();
        assert_eq!(v.own_hand, [id("Mega Lucario ex")]);
        assert!(v.public_events.contains(&PublicEvent::SearchReveal {
            seat: Seat::P0,
            def_id: id("Mega Lucario ex")
        }));
        assert!(g.spec.def(id("Mega Lucario ex")).trait_mask & TRAIT_MEGA != 0);
    }

    #[test]
    fn roto_stick_exposes_only_selected_supporters_and_shuffles_once() {
        let board = board_with("Rellor", "Dhelmise");
        for take in 0..=4 {
            let mut g = Game::new(
                &board,
                &Zones {
                    hand: &["Roto-Stick"],
                    deck_top: &["Hassel", "Lucian", "Hassel", "Lucian", "Boss's Orders"],
                    ..Zones::default()
                },
            );
            let before = g.view().own_deck_len;
            g.act(play("Roto-Stick"));
            let window = ["Hassel", "Lucian", "Hassel", "Lucian"];
            let mut inspected = window.map(id);
            inspected.sort_unstable();
            assert_eq!(g.view().own_revealed, inspected);
            assert!(!g.legal(choose("Boss's Orders")));
            assert!(g.opp_view().public_events.is_empty());
            for name in &window[..take] {
                g.act(choose(name));
            }
            if take < 4 {
                g.act(Action::Done);
            }
            assert_eq!(g.state.phase(), Phase::AwaitChance);
            g.state.apply_chance(&g.spec, 0).unwrap();
            g.state.verify_invariants().unwrap();
            let v = g.view();
            assert_eq!(v.phase, Phase::Main);
            assert_eq!(v.own_deck_len, before - take as u8);
            let mut picked: Vec<_> = window[..take].iter().map(|name| id(name)).collect();
            let reveals: Vec<_> = picked
                .iter()
                .map(|&def_id| PublicEvent::SearchReveal { seat: Seat::P0, def_id })
                .collect();
            picked.sort_unstable();
            assert_eq!(v.own_hand, picked);
            assert_eq!(g.opp_view().opp_revealed_hand, picked);
            assert_eq!(g.opp_view().public_events, reveals);
        }
    }

    #[test]
    fn roto_stick_handles_short_decks_and_filters_non_supporters() {
        let board = board_with("Rellor", "Dhelmise");
        let mut g = Game::new(
            &board,
            &Zones {
                hand: &["Roto-Stick"],
                deck_top: &["Repel", "Lucian"],
                discard: &["Psychic Energy"; 50],
                ..Zones::default()
            },
        );
        g.act(play("Roto-Stick"));
        let mut inspected = [id("Repel"), id("Lucian")];
        inspected.sort_unstable();
        assert_eq!(g.view().own_revealed, inspected);
        assert!(!g.legal(choose("Repel")));
        g.act(choose("Lucian"));
        g.act(Action::Done);
        g.resolve(&[]);
        assert_eq!(g.view().own_hand, [id("Lucian")]);
        assert_eq!(g.view().own_deck_len, 1);
    }

    #[test]
    fn repel_requires_an_opposing_bench_and_gives_that_player_the_choice() {
        let mut board = board_with("Rellor", "Dhelmise");
        board[1] = basic("Yveltal");
        let zones = Zones { hand: &["Repel"], ..Zones::default() };
        assert!(!Game::new(&board, &zones).legal(play("Repel")));
        board[OPP_BENCH] = basic("Yveltal");
        board[OPP_BENCH + 1] = basic("Rellor");
        let mut g = Game::new(&board, &zones);
        g.act(play("Repel"));
        let slots = [OPP_BENCH, OPP_BENCH + 1].map(|slot| Action::ChooseSlot { slot: slot as u8 });
        assert_eq!(g.state.chooser(), Seat::P1);
        assert!(g.view().legal_actions.is_empty());
        assert_eq!(g.opp_view().legal_actions, slots);
        g.act(slots[1]);
        let v = g.view();
        assert_eq!((v.phase, v.chooser), (Phase::Main, Seat::P0));
        for (slot, name) in [(OPP_ACTIVE, "Rellor"), (OPP_BENCH, "Yveltal"), (OPP_BENCH + 1, "Dhelmise")] {
            assert_eq!(v.board[slot].as_ref().unwrap().root_def, Some(id(name)));
        }
        assert_eq!(v.own_discard, [id("Repel")]);
    }

    #[test]
    fn deck_dependent_trainers_are_unplayable_on_an_empty_deck() {
        let board = board_with("Rellor", "Dhelmise");
        let hand = ["Brilliant Blender", "Mega Signal", "Hassel", "Roto-Stick"];
        let discard = vec!["Psychic Energy"; 60 - 1 - 6 - hand.len()];
        let g = Game::new(
            &board,
            &Zones {
                hand: &hand,
                discard: &discard,
                flags: [SEAT_FLAG_KO_DURING_OPP_LAST_TURN, 0],
                ..Zones::default()
            },
        );
        assert_eq!(g.view().own_deck_len, 0);
        for name in hand {
            assert!(!g.legal(play(name)), "{name}");
        }
    }
}
