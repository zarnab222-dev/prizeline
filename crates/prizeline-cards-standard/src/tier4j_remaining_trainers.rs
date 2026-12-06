//! Independently verified Standard printings for Wave 4j (Remaining Trainers).
//!
//! Assigned printings skipped because `prizeline-core` lacks an exact primitive:
//! - Salvatore (TEF/160): no instruction searches the deck for an Ability-less evolution of a
//!   chosen friendly creature and evolves it in place while ignoring the first-turn and
//!   same-turn evolution restrictions (`CardFilter` has no "no Abilities" predicate either).
//! - Ruffian (JTG/157): `DiscardTools` and `DiscardOppEnergy` each pick their own opposing
//!   slot; nothing binds the Tool discard and the Special Energy discard to one chosen creature.
//! - AZ's Tranquility (CRI/76): no condition tests whether the Active is an ex creature, and no
//!   instruction heals the specific creature that a `SwitchActive` just moved to the Bench.
//! - Lively Stadium (SSP/180): no Stadium passive raises the max HP of every Basic creature in
//!   play (`Stage2HpModifierStadium` covers Stage 2 only; `MaxHpBonus` is host-scoped).
//! - Accompanying Flute (TWM/142): `TopDeckPick` reads only the actor's deck and places only on
//!   the actor's side; no op reveals the opponent's top cards and benches Basics for them.
//! - Acerola's Mischief (MEG/113): `ApplyHostLock` targets the program host only; a Trainer has
//!   no host, and no lock restricts prevention to attacks from opposing ex creatures.
//! - Repel (MEG/126): every VM prompt is answered by the actor; `SwitchActive { seat:
//!   Opponent }` lets the actor pick the replacement, but the printed choice is the opponent's.
//! - Tyme (SSP/190): no hidden-commitment/guess primitive (opponent names an HP value for a
//!   face-down hand card, then the outcome selects which seat draws).
//! - Scoop Up Cyclone (TWM/162): `BounceOrShuffleHost` returns only the program host; no op
//!   lets a Trainer choose any friendly creature and return it with attachments to hand.
//! - Amulet of Hope (SSP/162): no Tool trigger fires on the host's Knock Out by opposing attack
//!   damage (`OnActiveDamagedByOppAttack` fires on any Active damage, never on Bench KOs).
//! - Community Center (TWM/146): no `Condition` exposes "played a Supporter from hand this
//!   turn" to a Stadium ability program.

use crate::{
    CardProvenance, CardVerificationStatus, PrintingAlias, StandardCardEntry,
    author::{CardDraft, pick, prog},
};
use prizeline_core::{
    BoardFilter, CardFilter, Condition, Element, MAX_BOARD_SLOTS, PickDest, PickZone,
    RelSeat::{Actor, Opponent},
};
use prizeline_dsl::{
    BuildError, CardSupertype, EffectCategory as Effect, ProgramBuilder, RulingRef, TrainerKind,
};

/// `PickFromZone` bound that clamps to every eligible card (forced whole-hand discard).
/// Largest Bench a seat can ever hold (board slots per seat minus the Active slot).
const MAX_BENCH: u8 = (MAX_BOARD_SLOTS / 2 - 1) as u8;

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
        is_ace_spec: false,
        is_tera: false,
        categories,
        provenance,
    }
}

pub const ENTRIES: &[StandardCardEntry] = &[
    trainer(
        "Surfer",
        "SSP",
        "187",
        TrainerKind::Supporter,
        &[Effect::SwitchActive, Effect::DrawCards],
        verified(
            "https://limitlesstcg.com/cards/SSP/187",
            "Needs a friendly Benched creature. Swap the user's Active for a Benched creature they pick; only after that swap, draw until the hand holds five cards.",
        ),
    ),
    trainer(
        "Morty's Conviction",
        "TEF",
        "155",
        TrainerKind::Supporter,
        &[Effect::DrawCards],
        verified(
            "https://limitlesstcg.com/cards/TEF/155",
            "Cost: discard one other hand card. Then draw as many cards as the opponent has Benched creatures; unplayable when that count or the deck is zero.",
        ),
    ),
    // PRE-115 Larry's Skill (and PRE-139) deferred to M7b atomic multi-category search.
    trainer(
        "Great Haul Net",
        "CRI",
        "78",
        TrainerKind::Item,
        &[Effect::DiscardRecovery],
        verified(
            "https://limitlesstcg.com/cards/CRI/78",
            "Pick one or both modes: return up to three Water creatures and/or up to three Basic Water Energy from the discard into the deck (at least one card overall), then randomize the deck.",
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
    alias("SSP", "235", "SSP", "187"),
    alias("ASC", "200", "SSP", "187"),
    alias("ASC", "293", "SSP", "187"),
    alias("TEF", "201", "TEF", "155"),
    alias("TEF", "211", "TEF", "155"),
];

fn trainer_draft(f: impl FnOnce(&mut ProgramBuilder)) -> Result<CardDraft, BuildError> {
    Ok(CardDraft {
        trainer: Some(prog(f)?),
        ..CardDraft::default()
    })
}

const fn discarded(filter: CardFilter) -> Condition {
    Condition::HasZoneMatching {
        seat: Actor,
        zone: PickZone::Discard,
        filter,
        min: 1,
    }
}

const fn opp_bench_at_least(min: u8) -> Condition {
    Condition::BoardCountAtLeast {
        seat: Opponent,
        filter: BoardFilter::BenchOnly,
        min,
    }
}

pub fn author_card(entry: &StandardCardEntry) -> Option<Result<CardDraft, BuildError>> {
    use PickDest::{ActorDeck, ActorDiscard};
    use PickZone::{Discard, Hand};

    let build = || -> Result<Option<CardDraft>, BuildError> {
        let draft = match (entry.canonical_set, entry.canonical_number) {
            // Own-seat switches are never effect-shielded, so with a Benched creature the
            // swap always happens and the draw is never reached without it.
            ("SSP", "187") => trainer_draft(|b| {
                b.precondition(Condition::HasBenchCreature(Actor))
                    .switch_active(Actor)
                    .draw_until_hand_size(5);
            })?,
            ("TEF", "155") => trainer_draft(|b| {
                b.preconditions([
                    Condition::HasHandDiscardable(1),
                    Condition::DeckNonEmpty(Actor),
                    Condition::HasBenchCreature(Opponent),
                ]);
                pick(b, Hand, CardFilter::Any, 1, 1, ActorDiscard, false);
                // One draw of exactly the opposing Bench size (largest matching rung wins).
                let end = b.declare_label();
                for n in (1..=MAX_BENCH).rev() {
                    b.when(opp_bench_at_least(n), |b| {
                        b.draw(Actor, n).jump_to(end);
                    });
                }
                b.bind_label(end);
            })?,
            ("CRI", "78") => trainer_draft(|b| {
                let creatures = CardFilter::CreatureOfElement(Element::Water);
                let energy = CardFilter::BasicEnergyOfElement(Element::Water);
                b.any_preconditions([discarded(creatures), discarded(energy)]);
                // Every (creatures, energy) split with each side <= 3 and at least 1 card overall.
                b.if_else(
                    discarded(energy),
                    |b| {
                        pick(b, Discard, creatures, 0, 3, ActorDeck, true);
                        b.if_else(
                            Condition::LastCountPositive,
                            |b| pick(b, Discard, energy, 0, 3, ActorDeck, true),
                            |b| pick(b, Discard, energy, 1, 3, ActorDeck, true),
                        );
                    },
                    |b| pick(b, Discard, creatures, 1, 3, ActorDeck, true),
                );
                b.shuffle_deck(Actor);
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
    use prizeline_core::{
        Action, CardDefId, FormatConfig, Instr, MatchSpec, MatchState, Phase, PlayerView,
        Seat, SettledBoardSlot, SettledMainSnapshot, Supertype,
        TrainerKind as CoreTrainerKind, active_slot,
    };
    use prizeline_dsl::{render_program_text, verify_program, verify_ruling_ref};

    const OWN_BENCH: usize = active_slot(Seat::P0) + 1;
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

    fn sorted(mut v: Vec<CardDefId>) -> Vec<CardDefId> {
        v.sort();
        v
    }

    fn ids(names: &[&str]) -> Vec<CardDefId> {
        sorted(names.iter().map(|n| id(n)).collect())
    }

    #[derive(Default)]
    struct Zones<'a> {
        deck_top: &'a [&'a str],
        hand: &'a [&'a str],
        discard: &'a [&'a str],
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
            let hands = [cards(zones.hand), Vec::new()];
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
                flags: [0; 2],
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

        /// Resolve every pending single-outcome chance node (deck shuffles); returns how many.
        fn resolve_shuffles(&mut self) -> usize {
            let mut n = 0;
            while self.state.phase() == Phase::AwaitChance {
                self.state.apply_chance(&self.spec, 0).unwrap();
                self.state.verify_invariants().unwrap();
                n += 1;
            }
            n
        }

        fn active_root(&self, slot: usize) -> Option<CardDefId> {
            self.view().board[slot].as_ref().and_then(|s| s.root_def)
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
        assert_eq!(ENTRIES.len(), 3);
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
            let pid = def.trainer_program.expect("trainer program");
            verify_program(spec.program(pid)).unwrap();
            assert!(!render_program_text(spec.program(pid)).trim().is_empty());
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
            "4 Rellor TEF 23\n1 Surfer SSP 187\n1 Surfer SSP 235\n1 Surfer ASC 200\n1 Surfer ASC 293\n1 Morty's Conviction TEF 155\n1 Morty's Conviction TEF 201\n1 Morty's Conviction TEF 211\n1 Great Haul Net CRI 78\n48 Grass Energy MEE 9",
        )
        .unwrap();
        let deck = resolved_deck_def_ids(&deck);
        assert!(deck[4..8].iter().all(|&d| d == id("Surfer")));
        assert!(deck[8..11].iter().all(|&d| d == id("Morty's Conviction")));
        assert_eq!(deck[11], id("Great Haul Net"));
    }

    #[test]
    fn compiled_faces_match_the_printings() {
        let pool = compile_standard_card_pool().unwrap();
        for (name, kind) in [
            ("Surfer", CoreTrainerKind::Supporter),
            ("Morty's Conviction", CoreTrainerKind::Supporter),
            ("Great Haul Net", CoreTrainerKind::Item),
        ] {
            let def = &pool.card_defs[id(name).0 as usize];
            assert_eq!(def.supertype, Supertype::Trainer, "{name}");
            assert_eq!(def.trainer_kind, Some(kind), "{name}");
            assert!(!def.is_ace_spec && !def.has_rule_box, "{name}");
            assert!(def.trainer_program.is_some(), "{name}");
        }
        // Morty's Conviction draws once, sized to the opposing Bench, never one card at a time.
        let morty = &pool.programs[pool.card_defs[id("Morty's Conviction").0 as usize]
            .trainer_program
            .unwrap()
            .0 as usize];
        let draws = morty
            .instrs
            .iter()
            .filter_map(|i| match i {
                Instr::Draw { seat: Actor, count } => Some(*count),
                _ => None,
            })
            .collect::<Vec<_>>();
        assert_eq!(draws, (1..=MAX_BENCH).rev().collect::<Vec<_>>());
    }

    #[test]
    fn surfer_needs_a_bench_switches_then_draws_up_to_five() {
        let board = board_with("Rellor", "Dhelmise");
        let zones = Zones {
            hand: &["Surfer", "Hassel"],
            deck_top: &[
                "Lucian",
                "Rellor",
                "Grass Energy",
                "Mega Signal",
                "Ultra Ball",
            ],
            ..Zones::default()
        };
        assert!(!Game::new(&board, &zones).legal(play("Surfer")));

        let mut board = board;
        board[OWN_BENCH] = basic("Chien-Pao");
        board[OWN_BENCH + 1] = basic("Yveltal");
        let mut g = Game::new(&board, &zones);
        let deck_before = g.view().own_deck_len;
        g.act(play("Surfer"));
        assert_eq!(
            g.view().legal_actions,
            [
                Action::ChooseSlot {
                    slot: OWN_BENCH as u8
                },
                Action::ChooseSlot {
                    slot: OWN_BENCH as u8 + 1
                },
            ]
        );
        g.act(Action::ChooseSlot {
            slot: OWN_BENCH as u8 + 1,
        });
        let v = g.view();
        assert_eq!(v.phase, Phase::Main);
        assert_eq!(g.active_root(0), Some(id("Yveltal")));
        assert_eq!(g.active_root(OWN_BENCH + 1), Some(id("Rellor")));
        assert_eq!(v.own_hand.len(), 5);
        assert_eq!(
            sorted(v.own_hand.clone()),
            ids(&["Hassel", "Lucian", "Rellor", "Grass Energy", "Mega Signal"])
        );
        assert_eq!(v.own_deck_len, deck_before - 4);
        assert_eq!(v.own_discard, [id("Surfer")]);

        // Already holding five or more other cards: the switch still happens, nothing is drawn.
        let full = [
            "Surfer",
            "Hassel",
            "Lucian",
            "Rellor",
            "Grass Energy",
            "Mega Signal",
        ];
        let mut g = Game::new(
            &board,
            &Zones {
                hand: &full,
                ..Zones::default()
            },
        );
        let deck_before = g.view().own_deck_len;
        g.act(play("Surfer"));
        g.act(Action::ChooseSlot {
            slot: OWN_BENCH as u8,
        });
        let v = g.view();
        assert_eq!(v.phase, Phase::Main);
        assert_eq!(g.active_root(0), Some(id("Chien-Pao")));
        assert_eq!(v.own_hand.len(), 5);
        assert_eq!(v.own_deck_len, deck_before);
    }

    #[test]
    fn mortys_conviction_discards_one_then_draws_per_opposing_bench_creature() {
        let mut board = board_with("Rellor", "Dhelmise");
        let top = ["Lucian", "Rellor", "Grass Energy", "Mega Signal"];
        let zones = Zones {
            hand: &["Morty's Conviction", "Hassel", "Ultra Ball"],
            deck_top: &top,
            ..Zones::default()
        };
        // No opposing Bench: zero cards would be drawn.
        assert!(!Game::new(&board, &zones).legal(play("Morty's Conviction")));

        board[OPP_BENCH] = basic("Yveltal");
        board[OPP_BENCH + 1] = basic("Rellor");
        board[OPP_BENCH + 2] = basic("Chien-Pao");
        // No other hand card to pay the discard cost.
        let alone = Zones {
            hand: &["Morty's Conviction"],
            ..Zones::default()
        };
        assert!(!Game::new(&board, &alone).legal(play("Morty's Conviction")));

        let mut g = Game::new(&board, &zones);
        let deck_before = g.view().own_deck_len;
        g.act(play("Morty's Conviction"));
        assert!(!g.legal(Action::Done), "the discard cost is mandatory");
        assert!(!g.legal(choose("Morty's Conviction")));
        g.act(choose("Ultra Ball"));
        let v = g.view();
        assert_eq!(v.phase, Phase::Main);
        assert_eq!(
            sorted(v.own_hand.clone()),
            ids(&["Hassel", "Lucian", "Rellor", "Grass Energy"])
        );
        assert_eq!(v.own_deck_len, deck_before - 3);
        assert_eq!(
            sorted(v.own_discard.clone()),
            ids(&["Morty's Conviction", "Ultra Ball"])
        );
        assert!(g.opp_view().opp_discard.contains(&id("Ultra Ball")));
    }

    #[test]
    fn mortys_conviction_draws_one_for_a_single_benched_creature() {
        let mut board = board_with("Rellor", "Dhelmise");
        board[OPP_BENCH] = basic("Yveltal");
        let mut g = Game::new(
            &board,
            &Zones {
                hand: &["Morty's Conviction", "Hassel"],
                deck_top: &["Lucian", "Rellor"],
                ..Zones::default()
            },
        );
        g.act(play("Morty's Conviction"));
        g.act(choose("Hassel"));
        assert_eq!(g.view().own_hand, [id("Lucian")]);
    }

    #[test]
    fn great_haul_net_needs_a_water_target_in_the_discard() {
        let board = board_with("Rellor", "Dhelmise");
        let g = Game::new(
            &board,
            &Zones {
                hand: &["Great Haul Net"],
                discard: &["Rellor", "Grass Energy", "Psychic Energy", "Hassel"],
                ..Zones::default()
            },
        );
        assert!(!g.legal(play("Great Haul Net")));
    }

    #[test]
    fn great_haul_net_returns_up_to_three_of_each_water_kind_then_shuffles() {
        let board = board_with("Rellor", "Dhelmise");
        let discard = [
            "Chien-Pao",
            "Chien-Pao",
            "Chien-Pao",
            "Chien-Pao",
            "Water Energy",
            "Water Energy",
            "Water Energy",
            "Water Energy",
            "Rellor",
            "Grass Energy",
        ];
        let mut g = Game::new(
            &board,
            &Zones {
                hand: &["Great Haul Net"],
                discard: &discard,
                ..Zones::default()
            },
        );
        let deck_before = g.view().own_deck_len;
        g.act(play("Great Haul Net"));
        assert!(!g.legal(choose("Rellor")) && !g.legal(choose("Water Energy")));
        for _ in 0..3 {
            g.act(choose("Chien-Pao"));
        }
        // Creature cap reached; the energy step may now be declined.
        assert!(g.legal(Action::Done));
        assert!(!g.legal(choose("Grass Energy")) && !g.legal(choose("Chien-Pao")));
        for _ in 0..3 {
            g.act(choose("Water Energy"));
        }
        assert_eq!(g.resolve_shuffles(), 1);
        let v = g.view();
        assert_eq!(v.phase, Phase::Main);
        assert_eq!(v.own_deck_len, deck_before + 6);
        assert_eq!(
            sorted(v.own_discard.clone()),
            ids(&[
                "Chien-Pao",
                "Water Energy",
                "Rellor",
                "Grass Energy",
                "Great Haul Net"
            ])
        );
    }

    #[test]
    fn great_haul_net_energy_only_mode_requires_at_least_one_card() {
        let board = board_with("Rellor", "Dhelmise");
        let mut g = Game::new(
            &board,
            &Zones {
                hand: &["Great Haul Net"],
                discard: &["Chien-Pao", "Water Energy", "Water Energy"],
                ..Zones::default()
            },
        );
        let deck_before = g.view().own_deck_len;
        g.act(play("Great Haul Net"));
        // Declining creatures is fine, but then at least one Energy must go back.
        assert!(g.legal(Action::Done));
        g.act(Action::Done);
        assert!(!g.legal(Action::Done));
        g.act(choose("Water Energy"));
        assert!(g.legal(Action::Done));
        g.act(Action::Done);
        assert_eq!(g.resolve_shuffles(), 1);
        let v = g.view();
        assert_eq!(v.own_deck_len, deck_before + 1);
        assert_eq!(
            sorted(v.own_discard.clone()),
            ids(&["Chien-Pao", "Water Energy", "Great Haul Net"])
        );
    }

    #[test]
    fn great_haul_net_with_only_one_kind_present_forces_that_kind() {
        let board = board_with("Rellor", "Dhelmise");
        // Only Water creatures: at least one creature must be chosen.
        let mut g = Game::new(
            &board,
            &Zones {
                hand: &["Great Haul Net"],
                discard: &["Chien-Pao", "Grass Energy"],
                ..Zones::default()
            },
        );
        g.act(play("Great Haul Net"));
        assert!(!g.legal(Action::Done));
        g.act(choose("Chien-Pao"));
        assert_eq!(g.resolve_shuffles(), 1);
        assert_eq!(
            sorted(g.view().own_discard.clone()),
            ids(&["Grass Energy", "Great Haul Net"])
        );

        // Only Basic Water Energy: the empty creature step is skipped and one Energy is forced.
        let mut g = Game::new(
            &board,
            &Zones {
                hand: &["Great Haul Net"],
                discard: &["Water Energy", "Rellor"],
                ..Zones::default()
            },
        );
        g.act(play("Great Haul Net"));
        assert!(!g.legal(Action::Done));
        g.act(choose("Water Energy"));
        assert_eq!(g.resolve_shuffles(), 1);
        assert_eq!(
            sorted(g.view().own_discard.clone()),
            ids(&["Rellor", "Great Haul Net"])
        );
    }
}
