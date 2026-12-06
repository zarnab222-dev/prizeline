//! Independently verified Standard printings for Wave 4d (Chandelure / Noctowl / Eevee / Trainers).
//!
//! Assigned printings left out of `ENTRIES` because `prizeline-core` lacks an exact primitive
//! (or because their pre-evolution is itself blocked):
//! - Eevee (SSP/143): no self passive lets the host evolve on the first turn or the turn it was
//!   played while Active (`AllowSameTurnEvolution` is a Stadium passive keyed on element).
//! - Eevee ex (PRE/75): evolution legality matches `evolves_from_species` exactly; nothing lets
//!   a different species ("Eevee ex") accept any ex evolving from Eevee.
//! - Flareon ex (PRE/14): its first attack searches the deck and attaches up to two Basic Energy
//!   to one creature chosen after the search; `ChooseBoardSlot` must precede the pick (target
//!   fixed before the hidden search) and `AttachToChosenActorSlots` lets the cards split.
//! - Leafeon ex (PRE/6): no `DamageScale` counts Energy attached across the opponent's whole
//!   board, and `HealBoard` heals the Active too (the printing heals Benched creatures only).
//! - Sylveon ex (SSP/86): no lasting effect reduces the Defending creature's outgoing attack
//!   damage, no instruction shuffles chosen opposing Benched creatures into their deck, and no
//!   lock spans "any friendly creature used this attack last turn".
//! - Lillie's Ribombee (JTG/67): `PickDest::ActorBench` benches onto the actor's side; there is
//!   no destination that puts revealed opposing-hand Basics onto the opponent's Bench.
//! - Lampent (PBL/37): `PickDest::ActorBench` with `SameSpeciesAsSource` only admits Basic
//!   creatures, so a Stage 1 cannot be benched straight from the deck.
//! - Chandelure (TWM/38) and Mega Chandelure ex (PBL/38): pre-evolution Lampent is blocked;
//!   Mega Chandelure ex additionally needs a `DamageScale` over the opposing Active's Retreat
//!   Cost and an in-play (not Active-only) Retreat Cost increase.
//! - N's Plan (BLK/83): `MoveAttachedEnergy` moves between any two friendly slots; nothing
//!   restricts the source to the Bench, the destination to the Active, and the total to two.

use crate::{
    CardProvenance, CardVerificationStatus, PrintingAlias, StandardCardEntry,
    author::{CardDraft, attack, cost_c, cost_p, pick, plain_attack, prog, trigger},
    traits::{TRAIT_LILLIE, TRAIT_TERA},
};
use prizeline_core::{
    BoardFilter, CardFilter, Condition, Element, PickDest, PickZone,
    RelSeat::{Actor, Opponent},
    TriggerKind,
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

const BASIC: StandardCardEntry = StandardCardEntry {
    canonical_name: "",
    canonical_set: "",
    canonical_number: "",
    supertype: CardSupertype::Creature,
    stage: Some(CreatureStage::Basic),
    trainer_kind: None,
    energy_kind: None,
    element: None,
    hp: 0,
    prize_value: 1,
    trait_mask: 0,
    has_rule_box: false,
    is_ace_spec: false,
    is_tera: false,
    categories: &[],
    provenance: verified("", ""),
};

pub const ENTRIES: &[StandardCardEntry] = &[
    StandardCardEntry {
        canonical_name: "Hoothoot",
        canonical_set: "SCR",
        canonical_number: "114",
        element: Some(ElementType::Colorless),
        hp: 70,
        categories: &[Effect::CoinFlipChance, Effect::ActiveAttackDamage],
        provenance: verified(
            "https://limitlesstcg.com/cards/SCR/114",
            "Basic Colorless, 70 HP, Lightning weakness, Fighting resistance, retreat 1. One Colorless: three coins, ten damage per heads.",
        ),
        ..BASIC
    },
    StandardCardEntry {
        canonical_name: "Noctowl",
        canonical_set: "SCR",
        canonical_number: "115",
        stage: Some(CreatureStage::Stage1),
        element: Some(ElementType::Colorless),
        hp: 100,
        categories: &[
            Effect::ReactiveTrigger,
            Effect::DeckSearchAndShuffle,
            Effect::ActiveAttackDamage,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/SCR/115",
            "Stage 1 from Hoothoot, 100 HP, Lightning weakness, Fighting resistance, retreat 1. Optional evolve-from-hand trigger gated on a friendly Tera creature in play: find zero to two Trainers, show them, take them, randomize the deck. Two Colorless for 60.",
        ),
        ..BASIC
    },
    StandardCardEntry {
        canonical_name: "Tera Orb",
        canonical_set: "SSP",
        canonical_number: "189",
        supertype: CardSupertype::Trainer,
        stage: None,
        trainer_kind: Some(TrainerKind::Item),
        categories: &[Effect::DeckSearchAndShuffle],
        provenance: verified(
            "https://limitlesstcg.com/cards/SSP/189",
            "Item. Restricted search for at most one Tera creature, shown publicly and taken to hand, then the deck is randomized.",
        ),
        ..BASIC
    },
    StandardCardEntry {
        canonical_name: "Eevee",
        canonical_set: "SFA",
        canonical_number: "50",
        element: Some(ElementType::Colorless),
        hp: 70,
        categories: &[Effect::DeckSearchAndShuffle, Effect::ActiveAttackDamage],
        provenance: verified(
            "https://limitlesstcg.com/cards/SFA/50",
            "Basic Colorless, 70 HP, Fighting weakness, retreat 1. One Colorless: find zero to three Basic Energy with pairwise distinct types, show them, take them, randomize the deck. Two Colorless for 20.",
        ),
        ..BASIC
    },
    StandardCardEntry {
        canonical_name: "Lillie's Cutiefly",
        canonical_set: "JTG",
        canonical_number: "66",
        element: Some(ElementType::Psychic),
        hp: 30,
        trait_mask: TRAIT_LILLIE,
        categories: &[],
        provenance: verified(
            "https://limitlesstcg.com/cards/JTG/66",
            "Basic Psychic owner-trait creature, 30 HP, Metal weakness, free retreat. One Psychic removes 10 damage from the attacker; no damage dealt.",
        ),
        ..BASIC
    },
    StandardCardEntry {
        canonical_name: "Litwick",
        canonical_set: "PBL",
        canonical_number: "36",
        element: Some(ElementType::Psychic),
        hp: 70,
        categories: &[Effect::ActiveAttackDamage],
        provenance: verified(
            "https://limitlesstcg.com/cards/PBL/36",
            "Basic Psychic, 70 HP, Darkness weakness, Fighting resistance, retreat 1. One Psychic for 20.",
        ),
        ..BASIC
    },
    StandardCardEntry {
        canonical_name: "Comfey",
        canonical_set: "SCR",
        canonical_number: "63",
        element: Some(ElementType::Psychic),
        hp: 70,
        categories: &[
            Effect::DrawCards,
            Effect::CoinFlipChance,
            Effect::ActiveAttackDamage,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/SCR/63",
            "Basic Psychic, 70 HP, Metal weakness, retreat 1. One Psychic: both seats draw three. One Psychic: 20, or 40 on a heads flip.",
        ),
        ..BASIC
    },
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
    alias("PRE", "78", "SCR", "115"),
    alias("SVP", "141", "SCR", "115"),
];

/// Flip `coins_left` more coins, then deal `per_heads` for each heads seen (none on zero heads).
fn damage_per_heads(b: &mut ProgramBuilder, coins_left: u8, heads: u16, per_heads: u16) {
    if coins_left == 0 {
        if heads > 0 {
            b.deal_active_damage(heads * per_heads);
        }
        return;
    }
    b.coin_flip(
        |b| damage_per_heads(b, coins_left - 1, heads + 1, per_heads),
        |b| damage_per_heads(b, coins_left - 1, heads, per_heads),
    );
}

pub fn author_card(entry: &StandardCardEntry) -> Option<Result<CardDraft, BuildError>> {
    use Element::{Darkness, Fighting, Lightning, Metal};
    use PickDest::ActorHand;
    use PickZone::Deck;

    let build = || -> Result<Option<CardDraft>, BuildError> {
        let draft = match (entry.canonical_set, entry.canonical_number) {
            ("SCR", "114") => CardDraft {
                weakness: Some(Lightning),
                resistance: Some(Fighting),
                retreat: 1,
                attacks: vec![attack(cost_c(1), 0, |b| damage_per_heads(b, 3, 0, 10))?],
                ..CardDraft::default()
            },
            ("SCR", "115") => CardDraft {
                weakness: Some(Lightning),
                resistance: Some(Fighting),
                retreat: 1,
                evolves_from: Some("Hoothoot"),
                trigger: Some(trigger(TriggerKind::OnEvolveFromHand, true, None, |b| {
                    b.preconditions([
                        Condition::HasBoardMatching {
                            seat: Actor,
                            filter: BoardFilter::Tera,
                        },
                        Condition::DeckNonEmpty(Actor),
                    ]);
                    pick(b, Deck, CardFilter::AnyTrainer, 0, 2, ActorHand, true);
                    b.when(Condition::DeckNonEmpty(Actor), |b| {
                        b.shuffle_deck(Actor);
                    });
                })?),
                attacks: vec![plain_attack(cost_c(2), 60)?],
                ..CardDraft::default()
            },
            ("SSP", "189") => CardDraft {
                trainer: Some(prog(|b| {
                    b.precondition(Condition::DeckNonEmpty(Actor));
                    pick(
                        b,
                        Deck,
                        CardFilter::HasTrait(TRAIT_TERA),
                        0,
                        1,
                        ActorHand,
                        true,
                    );
                    b.when(Condition::DeckNonEmpty(Actor), |b| {
                        b.shuffle_deck(Actor);
                    });
                })?),
                ..CardDraft::default()
            },
            ("SFA", "50") => CardDraft {
                weakness: Some(Fighting),
                retreat: 1,
                attacks: vec![
                    attack(cost_c(1), 0, |b| {
                        b.when(Condition::DeckNonEmpty(Actor), |b| {
                            b.pick_from_zone(
                                Actor,
                                Deck,
                                CardFilter::BasicEnergy,
                                0,
                                3,
                                true,
                                ActorHand,
                                true,
                            );
                            b.when(Condition::DeckNonEmpty(Actor), |b| {
                                b.shuffle_deck(Actor);
                            });
                        });
                    })?,
                    plain_attack(cost_c(2), 20)?,
                ],
                ..CardDraft::default()
            },
            ("JTG", "66") => CardDraft {
                weakness: Some(Metal),
                retreat: 0,
                attacks: vec![attack(cost_p(), 0, |b| {
                    b.heal_active(10);
                })?],
                ..CardDraft::default()
            },
            ("PBL", "36") => CardDraft {
                weakness: Some(Darkness),
                resistance: Some(Fighting),
                retreat: 1,
                attacks: vec![plain_attack(cost_p(), 20)?],
                ..CardDraft::default()
            },
            ("SCR", "63") => CardDraft {
                weakness: Some(Metal),
                retreat: 1,
                attacks: vec![
                    attack(cost_p(), 0, |b| {
                        b.draw(Actor, 3).draw(Opponent, 3);
                    })?,
                    attack(cost_p(), 20, |b| {
                        b.coin_flip(
                            |b| {
                                b.deal_active_damage(40);
                            },
                            |b| {
                                b.deal_active_damage(20);
                            },
                        );
                    })?,
                ],
                ..CardDraft::default()
            },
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
        PrintingId, all_standard_cards, compile_standard_card_pool,
        parse_and_validate_standard_deck, resolve_printing,
        worlds_2026::{card_def_id, render_card_text, resolved_deck_def_ids},
    };
    use prizeline_core::{
        Action, CardDefId, EnergyCost, FormatConfig, Instr, MAX_BOARD_SLOTS, MatchSpec, MatchState,
        Phase, PlayerView, PromptKind, PublicEvent, Seat, SettledBoardSlot, SettledMainSnapshot,
        Stage, Supertype, TrainerKind as CoreTrainerKind, active_slot,
    };
    use prizeline_dsl::{render_program_text, verify_program, verify_ruling_ref};

    const OPP_ACTIVE: usize = active_slot(Seat::P1);
    const ATTACK_0: Action = Action::Attack { attack_idx: 0 };
    const ATTACK_1: Action = Action::Attack { attack_idx: 1 };
    const ACCEPT: Action = Action::ChooseCount { count: 1 };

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

    fn choose(name: &str) -> Action {
        Action::ChooseCardDef { def_id: id(name) }
    }

    #[derive(Default)]
    struct Zones<'a> {
        deck_top: &'a [&'a str],
        hand: &'a [&'a str],
        discard: &'a [&'a str],
        opp_hand: &'a [&'a str],
    }

    struct Game {
        spec: MatchSpec,
        state: MatchState,
    }

    impl Game {
        /// Settled turn-3 Main phase for P0; decks are padded with Psychic Energy below the
        /// listed top cards.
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

        /// Resolve every pending chance node: single-outcome nodes take outcome 0, coin flips
        /// consume `coins` in order (`1` = heads, `0` = tails). Returns how many shuffles ran.
        fn resolve(&mut self, coins: &[u16]) -> usize {
            let mut coins = coins.iter().copied();
            let mut shuffles = 0;
            while self.state.phase() == Phase::AwaitChance {
                let is_coin = self.state.snapshot().apply_chance(&self.spec, 1).is_ok();
                let outcome = if is_coin {
                    coins.next().expect("unexpected coin flip")
                } else {
                    shuffles += 1;
                    0
                };
                self.state.apply_chance(&self.spec, outcome).unwrap();
                self.state.verify_invariants().unwrap();
            }
            assert_eq!(coins.next(), None, "unused coin outcomes");
            shuffles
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
        let fillers = [id("Litwick"); 60];
        let spec = MatchSpec::with_programs(
            FormatConfig::STANDARD_2026_02,
            pool.card_defs.clone(),
            pool.programs.clone(),
            &fillers,
            &fillers,
        )
        .unwrap();
        assert_eq!(ENTRIES.len(), 7);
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
            "4 Hoothoot SCR 114\n2 Noctowl SCR 115\n1 Noctowl PRE 78\n1 Noctowl SVP 141\n4 Tera Orb SSP 189\n4 Eevee SFA 50\n4 Lillie's Cutiefly JTG 66\n4 Litwick PBL 36\n4 Comfey SCR 63\n32 Psychic Energy MEE 13",
        )
        .unwrap();
        let deck = resolved_deck_def_ids(&deck);
        assert_eq!(deck.len(), 60);
        assert_eq!(deck.iter().filter(|&&d| d == id("Noctowl")).count(), 4);
    }

    #[test]
    fn compiled_faces_match_the_printings() {
        use Element::{Colorless, Darkness, Fighting, Lightning, Metal, Psychic};
        let pool = compile_standard_card_pool().unwrap();
        let def = |name: &str| &pool.card_defs[id(name).0 as usize];
        #[allow(clippy::type_complexity)]
        let faces: [(
            &str,
            Stage,
            Element,
            u16,
            Option<Element>,
            Option<Element>,
            u8,
            &[(EnergyCost, u16)],
        ); 6] = [
            (
                "Hoothoot",
                Stage::Basic,
                Colorless,
                70,
                Some(Lightning),
                Some(Fighting),
                1,
                &[(cost_c(1), 0)],
            ),
            (
                "Noctowl",
                Stage::Stage1,
                Colorless,
                100,
                Some(Lightning),
                Some(Fighting),
                1,
                &[(cost_c(2), 60)],
            ),
            (
                "Eevee",
                Stage::Basic,
                Colorless,
                70,
                Some(Fighting),
                None,
                1,
                &[(cost_c(1), 0), (cost_c(2), 20)],
            ),
            (
                "Lillie's Cutiefly",
                Stage::Basic,
                Psychic,
                30,
                Some(Metal),
                None,
                0,
                &[(cost_p(), 0)],
            ),
            (
                "Litwick",
                Stage::Basic,
                Psychic,
                70,
                Some(Darkness),
                Some(Fighting),
                1,
                &[(cost_p(), 20)],
            ),
            (
                "Comfey",
                Stage::Basic,
                Psychic,
                70,
                Some(Metal),
                None,
                1,
                &[(cost_p(), 0), (cost_p(), 20)],
            ),
        ];
        for (name, stage, element, hp, weakness, resistance, retreat, attacks) in faces {
            let d = def(name);
            assert_eq!(d.supertype, Supertype::Creature, "{name}");
            assert_eq!(d.stage, Some(stage), "{name}");
            assert_eq!(d.element, element, "{name}");
            assert_eq!(
                (d.hp, d.weakness, d.resistance, d.retreat_cost),
                (hp, weakness, resistance, retreat),
                "{name}"
            );
            assert_eq!(d.prize_value, 1, "{name}");
            assert!(!d.has_rule_box && !d.is_tera && !d.is_ace_spec, "{name}");
            assert!(d.ability.is_none(), "{name}");
            let got = d
                .attacks
                .iter()
                .flatten()
                .map(|a| (a.cost, a.base_damage))
                .collect::<Vec<_>>();
            assert_eq!(got, attacks, "{name}");
        }
        assert_eq!(def("Lillie's Cutiefly").trait_mask, TRAIT_LILLIE);
        assert_eq!(
            def("Noctowl").evolves_from_species,
            Some(def("Hoothoot").species_id)
        );
        let jewel = def("Noctowl").trigger.unwrap();
        assert_eq!(
            (jewel.kind, jewel.optional, jewel.named_group_bit),
            (TriggerKind::OnEvolveFromHand, true, None)
        );
        for name in [
            "Hoothoot",
            "Eevee",
            "Lillie's Cutiefly",
            "Litwick",
            "Comfey",
        ] {
            assert!(def(name).trigger.is_none(), "{name}");
        }

        let orb = def("Tera Orb");
        assert_eq!(orb.supertype, Supertype::Trainer);
        assert_eq!(orb.trainer_kind, Some(CoreTrainerKind::Item));
        assert!(!orb.is_ace_spec && orb.trainer_program.is_some());
    }

    #[test]
    fn tera_orb_filter_covers_every_tera_printing_in_the_pool() {
        // Tera Orb filters on the Tera trait bit; every `is_tera` printing must carry it.
        for entry in all_standard_cards() {
            assert_eq!(
                entry.is_tera,
                entry.trait_mask & TRAIT_TERA != 0,
                "{} {}/{}",
                entry.canonical_name,
                entry.canonical_set,
                entry.canonical_number
            );
        }
    }

    #[test]
    fn hoothoot_deals_ten_per_heads_over_three_coins() {
        let energy = [card("Psychic Energy")];
        let mut board = board_with("Hoothoot", "Dhelmise");
        board[0].attached_energy = &energy;
        for (coins, expected) in [
            ([1, 1, 1], 30),
            ([1, 0, 1], 20),
            ([0, 0, 1], 10),
            ([0, 0, 0], 0),
        ] {
            let mut g = Game::new(&board, &Zones::default());
            g.act(ATTACK_0);
            g.resolve(&coins);
            assert_eq!(g.damage(OPP_ACTIVE), expected, "{coins:?}");
        }
    }

    fn noctowl_game(tera_on_bench: bool, top: &[&str]) -> Game {
        let mut board = board_with("Hoothoot", "Dhelmise");
        if tera_on_bench {
            board[1] = basic("Cornerstone Mask Ogerpon ex");
        }
        Game::new(
            &board,
            &Zones {
                hand: &["Noctowl"],
                deck_top: top,
                ..Zones::default()
            },
        )
    }

    const EVOLVE_NOCTOWL: fn() -> Action = || Action::Evolve {
        def_id: id("Noctowl"),
        slot: 0,
    };

    #[test]
    fn noctowl_searches_two_trainers_only_with_a_tera_creature_in_play() {
        let top = ["Tera Orb", "Litwick", "Ultra Ball", "Fire Energy", "Hassel"];

        // No friendly Tera creature: the trigger never offers itself.
        let mut g = noctowl_game(false, &top);
        g.act(EVOLVE_NOCTOWL());
        assert_eq!(g.view().phase, Phase::Main);
        assert_eq!(
            g.view().board[0].as_ref().unwrap().root_def,
            Some(id("Noctowl"))
        );

        // An opposing Tera creature does not satisfy "your" Tera condition.
        let mut board = board_with("Hoothoot", "Cornerstone Mask Ogerpon ex");
        board[1] = basic("Litwick");
        let mut g = Game::new(
            &board,
            &Zones {
                hand: &["Noctowl"],
                deck_top: &top,
                ..Zones::default()
            },
        );
        g.act(EVOLVE_NOCTOWL());
        assert_eq!(g.view().phase, Phase::Main);

        // Declining keeps the deck untouched.
        let mut g = noctowl_game(true, &top);
        let deck_before = g.view().own_deck_len;
        g.act(EVOLVE_NOCTOWL());
        assert_eq!(g.view().prompt_kind, PromptKind::VmConfirmTrigger);
        g.act(Action::ChooseCount { count: 0 });
        assert_eq!(g.resolve(&[]), 0);
        assert_eq!(g.view().phase, Phase::Main);
        assert_eq!(g.view().own_deck_len, deck_before);

        // Accepting: restricted search (Done allowed at once), Trainers only, at most two.
        let mut g = noctowl_game(true, &top);
        g.act(EVOLVE_NOCTOWL());
        g.act(ACCEPT);
        assert!(g.legal(Action::Done));
        assert!(!g.legal(choose("Litwick")));
        assert!(!g.legal(choose("Fire Energy")));
        g.act(choose("Tera Orb"));
        g.act(choose("Hassel"));
        assert_eq!(g.resolve(&[]), 1);
        let v = g.view();
        assert_eq!(v.phase, Phase::Main);
        let mut hand = v.own_hand.clone();
        hand.sort();
        let mut expected = vec![id("Tera Orb"), id("Hassel")];
        expected.sort();
        assert_eq!(hand, expected);
        assert_eq!(v.own_deck_len, deck_before - 2);
        for name in ["Tera Orb", "Hassel"] {
            assert!(v.public_events.contains(&PublicEvent::SearchReveal {
                seat: Seat::P0,
                def_id: id(name),
            }));
        }

        // Finding nothing still shuffles: the deck was searched.
        let mut g = noctowl_game(true, &top);
        g.act(EVOLVE_NOCTOWL());
        g.act(ACCEPT);
        g.act(Action::Done);
        assert_eq!(g.resolve(&[]), 1);
        assert!(g.view().own_hand.is_empty());
    }

    #[test]
    fn noctowl_trigger_is_skipped_on_an_empty_deck_and_speed_wing_hits_for_sixty() {
        let mut board = board_with("Hoothoot", "Dhelmise");
        board[1] = basic("Cornerstone Mask Ogerpon ex");
        // 2 in play + 6 Prizes + 1 in hand + 51 discarded = 60: the deck is empty.
        let discard = vec!["Psychic Energy"; 51];
        let mut g = Game::new(
            &board,
            &Zones {
                hand: &["Noctowl"],
                discard: &discard,
                ..Zones::default()
            },
        );
        assert_eq!(g.view().own_deck_len, 0);
        g.act(EVOLVE_NOCTOWL());
        assert_eq!(g.view().phase, Phase::Main);

        let energy = cards(&["Psychic Energy", "Psychic Energy"]);
        let under = [card("Hoothoot")];
        let mut board = board_with("Hoothoot", "Dhelmise");
        board[0] = SettledBoardSlot {
            root: Some(card("Noctowl")),
            under_evolutions: &under,
            attached_energy: &energy,
            turn_entered: 1,
            ..SettledBoardSlot::default()
        };
        let mut g = Game::new(&board, &Zones::default());
        g.act(ATTACK_0);
        assert_eq!(g.damage(OPP_ACTIVE), 60);
    }

    #[test]
    fn tera_orb_finds_at_most_one_tera_creature_and_reveals_it() {
        let board = board_with("Litwick", "Dhelmise");
        let top = [
            "Fezandipiti ex",
            "Litwick",
            "Cornerstone Mask Ogerpon ex",
            "Tera Orb",
        ];
        let zones = Zones {
            hand: &["Tera Orb"],
            deck_top: &top,
            ..Zones::default()
        };
        let mut g = Game::new(&board, &zones);
        let deck_before = g.view().own_deck_len;
        g.act(Action::PlayTrainer {
            def_id: id("Tera Orb"),
        });
        assert!(g.legal(Action::Done), "restricted search may find nothing");
        assert!(!g.legal(choose("Fezandipiti ex")), "rule box but not Tera");
        assert!(!g.legal(choose("Litwick")));
        assert!(!g.legal(choose("Tera Orb")));
        g.act(choose("Cornerstone Mask Ogerpon ex"));
        assert_eq!(g.resolve(&[]), 1);
        let v = g.view();
        assert_eq!(v.phase, Phase::Main);
        assert_eq!(v.own_hand, [id("Cornerstone Mask Ogerpon ex")]);
        assert_eq!(v.own_deck_len, deck_before - 1);
        assert_eq!(v.own_discard, [id("Tera Orb")]);
        assert!(v.public_events.contains(&PublicEvent::SearchReveal {
            seat: Seat::P0,
            def_id: id("Cornerstone Mask Ogerpon ex"),
        }));

        // Empty deck: unplayable for zero effect.
        let discard = vec!["Psychic Energy"; 52];
        let g = Game::new(
            &board,
            &Zones {
                hand: &["Tera Orb"],
                discard: &discard,
                ..Zones::default()
            },
        );
        assert_eq!(g.view().own_deck_len, 0);
        assert!(!g.legal(Action::PlayTrainer {
            def_id: id("Tera Orb")
        }));
    }

    #[test]
    fn eevee_takes_up_to_three_basic_energy_of_distinct_types() {
        let energy = [card("Psychic Energy")];
        let mut board = board_with("Eevee", "Dhelmise");
        board[0].attached_energy = &energy;
        let top = [
            "Fire Energy",
            "Fire Energy",
            "Water Energy",
            "Enriching Energy",
            "Grass Energy",
            "Lightning Energy",
            "Litwick",
        ];
        let zones = Zones {
            deck_top: &top,
            ..Zones::default()
        };
        let mut g = Game::new(&board, &zones);
        let deck_before = g.view().own_deck_len;
        g.act(ATTACK_0);
        assert!(g.legal(Action::Done), "restricted search may find nothing");
        assert!(!g.legal(choose("Enriching Energy")), "Special Energy");
        assert!(!g.legal(choose("Litwick")));
        g.act(choose("Fire Energy"));
        assert!(!g.legal(choose("Fire Energy")), "types must differ");
        g.act(choose("Water Energy"));
        g.act(choose("Grass Energy"));
        assert_eq!(g.resolve(&[]), 1);
        let v = g.view();
        let mut hand = v.own_hand.clone();
        hand.sort();
        let mut expected = vec![id("Fire Energy"), id("Water Energy"), id("Grass Energy")];
        expected.sort();
        assert_eq!(hand, expected);
        assert_eq!(v.own_deck_len, deck_before - 3);
        for name in ["Fire Energy", "Water Energy", "Grass Energy"] {
            assert!(v.public_events.contains(&PublicEvent::SearchReveal {
                seat: Seat::P0,
                def_id: id(name),
            }));
        }
        assert_eq!(g.damage(OPP_ACTIVE), 0);
    }

    #[test]
    fn eevee_search_on_an_empty_deck_neither_prompts_nor_shuffles_and_headbutt_hits() {
        let energy = cards(&["Psychic Energy", "Psychic Energy"]);
        let mut board = board_with("Eevee", "Dhelmise");
        board[0].attached_energy = &energy;
        // 1 in play + 2 attached + 6 Prizes + 51 discarded = 60: the deck is empty.
        let discard = vec!["Psychic Energy"; 51];
        let mut g = Game::new(
            &board,
            &Zones {
                discard: &discard,
                ..Zones::default()
            },
        );
        assert_eq!(g.view().own_deck_len, 0);
        let program = g.spec.def(id("Eevee")).attacks[0].unwrap().program.unwrap();
        assert!(g.spec.program(program).preconditions.is_empty());
        g.act(ATTACK_0);
        assert_eq!(g.resolve(&[]), 0);
        assert_eq!(g.damage(OPP_ACTIVE), 0);
        assert_ne!(
            g.view().active_seat,
            Seat::P0,
            "turn passed without a prompt"
        );

        let mut g = Game::new(&board, &Zones::default());
        g.act(ATTACK_1);
        assert_eq!(g.damage(OPP_ACTIVE), 20);
    }

    #[test]
    fn lillies_cutiefly_heals_ten_from_itself() {
        let energy = [card("Psychic Energy")];
        let mut board = board_with("Lillie's Cutiefly", "Dhelmise");
        board[0].attached_energy = &energy;
        board[0].damage = 20;
        let mut g = Game::new(&board, &Zones::default());
        g.act(ATTACK_0);
        assert_eq!(g.damage(0), 10);
        assert_eq!(g.damage(OPP_ACTIVE), 0);
        let program = g.spec.def(id("Lillie's Cutiefly")).attacks[0]
            .unwrap()
            .program
            .unwrap();
        assert_eq!(
            g.spec.program(program).instrs,
            [Instr::HealActive { amount: 10 }, Instr::Halt]
        );
    }

    #[test]
    fn litwick_hits_for_twenty() {
        let energy = [card("Psychic Energy")];
        let mut board = board_with("Litwick", "Dhelmise");
        board[0].attached_energy = &energy;
        let mut g = Game::new(&board, &Zones::default());
        g.act(ATTACK_0);
        assert_eq!(g.damage(OPP_ACTIVE), 20);
    }

    #[test]
    fn comfey_makes_both_seats_draw_three_and_play_rough_adds_twenty_on_heads() {
        let energy = [card("Psychic Energy")];
        let mut board = board_with("Comfey", "Dhelmise");
        board[0].attached_energy = &energy;
        let zones = Zones {
            hand: &["Litwick"],
            opp_hand: &["Litwick", "Comfey"],
            ..Zones::default()
        };
        let mut g = Game::new(&board, &zones);
        let (own_deck, opp_deck) = (g.view().own_deck_len, g.view().opp_deck_len);
        g.act(ATTACK_0);
        g.resolve(&[]);
        let v = g.view();
        assert_eq!(v.own_hand.len(), 1 + 3);
        assert_eq!(v.own_deck_len, own_deck - 3);
        // The opponent drew three from the attack, then one for its new turn.
        let opp = g.opp_view();
        assert_eq!((opp.active_seat, opp.turn), (Seat::P1, 4));
        assert_eq!(opp.own_deck_len, opp_deck - 3 - 1);
        assert_eq!(opp.own_hand.len(), 2 + 3 + 1);
        assert_eq!(g.damage(OPP_ACTIVE), 0);

        for (coin, expected) in [(1, 40), (0, 20)] {
            let mut g = Game::new(&board, &zones);
            g.act(ATTACK_1);
            g.resolve(&[coin]);
            assert_eq!(g.damage(OPP_ACTIVE), expected);
        }
    }
}
