//! Independently verified Standard printings for the Wave 3l shard (Mega & Misc Techs).
//!
//! Assigned printings whose effects need a core primitive that does not exist yet are left out
//! of `ENTRIES` instead of being approximated (see the shard report).

use crate::{
    CardProvenance, CardVerificationStatus, PrintingAlias, StandardCardEntry,
    author::{CardDraft, attack, cost_c, pick, prog},
    traits::TRAIT_MEGA,
};
use prizeline_core::{
    BoardFilter, CardFilter, Condition, Element, EnergyCost, PickDest, PickZone, RelSeat::Actor,
    bytecode::DamageScale,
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

const BASIC_CREATURE: StandardCardEntry = StandardCardEntry {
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

const SUPPORTER: StandardCardEntry = StandardCardEntry {
    supertype: CardSupertype::Trainer,
    stage: None,
    trainer_kind: Some(TrainerKind::Supporter),
    ..BASIC_CREATURE
};

pub const ENTRIES: &[StandardCardEntry] = &[
    StandardCardEntry {
        canonical_name: "Mega Audino ex",
        canonical_set: "ASC",
        canonical_number: "172",
        element: Some(ElementType::Colorless),
        hp: 270,
        prize_value: 3,
        trait_mask: TRAIT_MEGA,
        has_rule_box: true,
        categories: &[
            Effect::CoinFlipChance,
            Effect::DeckSearchAndShuffle,
            Effect::ActiveAttackDamage,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/ASC/172",
            "First attack: all three coins resolve before one hidden deck search for at most two basic Energy per heads, each attached to any friendly creature; the deck is randomized afterwards on every coin outcome. Second attack: 20 base plus 80 per Energy unit on the opposing Active. Mega rule box gives up three Prizes. Equivalent printing: https://limitlesstcg.com/cards/ASC/253.",
        ),
        ..BASIC_CREATURE
    },
    StandardCardEntry {
        canonical_name: "Azurill",
        canonical_set: "DLR",
        canonical_number: "80",
        element: Some(ElementType::Colorless),
        hp: 30,
        categories: &[Effect::DeckSearchAndShuffle],
        provenance: verified(
            "https://limitlesstcg.com/cards/DLR/80",
            "The free attack fetches at most one Energy card of any kind from the deck onto a friendly Benched creature, then randomizes the deck. With no Bench no search or shuffle occurs. Equivalent printing: https://limitlesstcg.com/cards/DLR/115.",
        ),
        ..BASIC_CREATURE
    },
    StandardCardEntry {
        canonical_name: "Canari",
        canonical_set: "ASC",
        canonical_number: "185",
        categories: &[Effect::DeckSearchAndShuffle],
        provenance: verified(
            "https://limitlesstcg.com/cards/ASC/185",
            "Playing it requires discarding one other hand card as a cost, paid first. Then publicly fetch zero to four Lightning creatures from the deck and randomize it. Equivalent printings: https://limitlesstcg.com/cards/ASC/257 and https://limitlesstcg.com/cards/ASC/291.",
        ),
        ..SUPPORTER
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
    alias("ASC", "253", "ASC", "172"),
    alias("DLR", "115", "DLR", "80"),
    alias("ASC", "257", "ASC", "185"),
    alias("ASC", "291", "ASC", "185"),
];

fn trainer(f: impl FnOnce(&mut ProgramBuilder)) -> Result<CardDraft, BuildError> {
    Ok(CardDraft {
        trainer: Some(prog(f)?),
        ..CardDraft::default()
    })
}

/// Three coins resolve first; a single search then takes up to two basic Energy per heads.
/// All tails performs neither search nor shuffle (official rulebook §E-19).
fn kaleidowaltz(b: &mut ProgramBuilder) {
    let [t, ht, tt, six, four, two, shuffle, done] = [(); 8].map(|()| b.declare_label());
    b.flip_coin_jump_to(t) // first coin
        .flip_coin_jump_to(ht)
        .flip_coin_jump_to(four) // H H T
        .jump_to(six) // H H H
        .bind_label(ht)
        .flip_coin_jump_to(two) // H T T
        .jump_to(four) // H T H
        .bind_label(t)
        .flip_coin_jump_to(tt)
        .flip_coin_jump_to(two) // T H T
        .jump_to(four) // T H H
        .bind_label(tt)
        .flip_coin_jump_to(done) // T T T: no search, no shuffle
        .jump_to(two); // T T H
    for (label, max) in [(six, 6), (four, 4), (two, 2)] {
        b.bind_label(label);
        pick(
            b,
            PickZone::Deck,
            CardFilter::BasicEnergy,
            0,
            max,
            PickDest::AttachToChosenActorSlots,
            false,
        );
        if max > 2 {
            b.jump_to(shuffle);
        }
    }
    b.bind_label(shuffle).shuffle_deck(Actor).bind_label(done);
}

pub fn author_card(entry: &StandardCardEntry) -> Option<Result<CardDraft, BuildError>> {
    use Element::{Fighting, Lightning};
    use PickDest::{ActorDiscard, ActorHand};
    use PickZone::{Deck, Hand};

    let build = || -> Result<Option<CardDraft>, BuildError> {
        let draft = match (entry.canonical_set, entry.canonical_number) {
            ("ASC", "172") => CardDraft {
                weakness: Some(Fighting),
                retreat: 1,
                attacks: vec![
                    attack(cost_c(1), 0, kaleidowaltz)?,
                    attack(cost_c(3), 20, |b| {
                        b.deal_scaled_damage(20, 80, DamageScale::OppActiveAttachedEnergy, false);
                    })?,
                ],
                ..CardDraft::default()
            },
            ("DLR", "80") => CardDraft {
                weakness: Some(Fighting),
                attacks: vec![attack(EnergyCost::FREE, 0, |b| {
                    let search = b.declare_label();
                    let done = b.declare_label();
                    b.jump_if_to(Condition::HasBenchCreature(Actor), search)
                        .jump_to(done)
                        .bind_label(search);
                    pick(
                        b,
                        Deck,
                        CardFilter::AnyEnergy,
                        0,
                        1,
                        PickDest::AttachToMatchingActorSlots(BoardFilter::BenchOnly),
                        false,
                    );
                    b.shuffle_deck(Actor).bind_label(done);
                })?],
                ..CardDraft::default()
            },
            ("ASC", "185") => trainer(|b| {
                b.preconditions([
                    Condition::HasHandDiscardable(1),
                    Condition::DeckNonEmpty(Actor),
                ]);
                pick(b, Hand, CardFilter::Any, 1, 1, ActorDiscard, false);
                pick(
                    b,
                    Deck,
                    CardFilter::CreatureOfElement(Lightning),
                    0,
                    4,
                    ActorHand,
                    true,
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
        Action, CardDefId, FormatConfig, MAX_BOARD_SLOTS, MatchSpec, MatchState, PassiveEffect,
        Phase, PlayerView, PublicEvent, Seat, SettledBoardSlot, SettledMainSnapshot, Stage,
        Supertype, TrainerKind as CoreTrainerKind, active_slot,
    };
    use prizeline_dsl::{render_program_text, verify_program, verify_ruling_ref};

    fn id(name: &str) -> CardDefId {
        card_def_id(name).unwrap()
    }

    fn card(name: &str) -> (CardDefId, i32) {
        (id(name), 0)
    }

    fn basic(name: &str) -> SettledBoardSlot<'static> {
        SettledBoardSlot {
            root: Some(card(name)),
            turn_entered: 1,
            ..SettledBoardSlot::default()
        }
    }

    const OPP_ACTIVE: usize = active_slot(Seat::P1);
    const HEADS: u16 = 1;
    const TAILS: u16 = 0;

    struct Game {
        spec: MatchSpec,
        state: MatchState,
    }

    impl Game {
        fn new(
            board: &[SettledBoardSlot<'_>; MAX_BOARD_SLOTS],
            deck_top: &[(CardDefId, i32)],
            hand: &[(CardDefId, i32)],
        ) -> Self {
            let filler = card("Psychic Energy");
            let prize_cards = [filler; 6];
            let hands = [hand, &[]];
            let deck = |seat: Seat, slots: &[SettledBoardSlot<'_>], top: &[(CardDefId, i32)]| {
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
                let mut pile = top.to_vec();
                pile.resize(
                    60 - in_play.len() - prize_cards.len() - hands[seat as usize].len(),
                    filler,
                );
                let defs = in_play
                    .iter()
                    .chain(&prize_cards)
                    .chain(hands[seat as usize])
                    .chain(&pile)
                    .map(|&(def, _)| def)
                    .collect::<Vec<_>>();
                (defs, pile)
            };
            let (p0, pile0) = deck(Seat::P0, &board[..OPP_ACTIVE], deck_top);
            let (p1, pile1) = deck(Seat::P1, &board[OPP_ACTIVE..], &[]);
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
                run_seed: 23,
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
                hand: hands,
                discard: [&[]; 2],
                lost: [&[]; 2],
                deck: [&pile0, &pile1],
                prizes: [&prize_cards[..]; 2],
            };
            let (state, _) = MatchState::from_settled_main_snapshot(&spec, &snapshot).unwrap();
            Self { spec, state }
        }

        fn view(&self) -> PlayerView {
            self.state.player_view(&self.spec, Seat::P0)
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

        fn chance(&mut self, outcome: u16) {
            assert_eq!(self.state.phase(), Phase::AwaitChance);
            self.state.apply_chance(&self.spec, outcome).unwrap();
            self.state.verify_invariants().unwrap();
        }

        fn pick(&mut self, name: &str) {
            self.act(Action::ChooseCardDef { def_id: id(name) });
        }

        fn energy_on(&self, slot: usize) -> usize {
            self.view().board[slot]
                .as_ref()
                .map_or(0, |s| s.attached_energy.len())
        }
    }

    #[test]
    fn verified_printings_and_aliases_compile_verify_render_and_import() {
        let pool = compile_standard_card_pool().unwrap();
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
            let def = &pool.card_defs[idx];
            let text = render_card_text(entry, def, &pool.programs);
            assert_eq!(text, pool.card_text[idx]);
            assert!(
                !text.trim().is_empty() && !text.contains("No effect."),
                "{text}"
            );
            assert!(ENTRIES.iter().all(|e| !text.contains(e.canonical_name)));
            let programs = def
                .attacks
                .iter()
                .flatten()
                .map(|a| a.program.unwrap())
                .chain(def.trainer_program)
                .collect::<Vec<_>>();
            assert!(!programs.is_empty() && def.passive == PassiveEffect::None);
            for pid in programs {
                let program = &pool.programs[pid.0 as usize];
                verify_program(program).unwrap();
                assert!(!render_program_text(program).trim().is_empty());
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
            "2 Mega Audino ex ASC 172\n1 Mega Audino ex ASC 253\n2 Azurill DLR 80\n1 Azurill DLR 115\n2 Canari ASC 185\n1 Canari ASC 257\n1 Canari ASC 291\n50 Psychic Energy MEE 13",
        )
        .unwrap();
        let deck = resolved_deck_def_ids(&deck);
        assert_eq!(deck.len(), 60);
        for (name, copies) in [("Mega Audino ex", 3), ("Azurill", 3), ("Canari", 4)] {
            assert_eq!(deck.iter().filter(|&&d| d == id(name)).count(), copies);
        }
        MatchSpec::with_programs(
            FormatConfig::STANDARD_2026_02,
            pool.card_defs,
            pool.programs,
            &deck,
            &deck,
        )
        .unwrap();
    }

    #[test]
    fn compiled_stats_and_attack_costs_match_the_printings() {
        let pool = compile_standard_card_pool().unwrap();
        let def = |name: &str| &pool.card_defs[id(name).0 as usize];
        for (name, hp, retreat, prize, rule_box, traits, attacks) in [
            (
                "Mega Audino ex",
                270,
                1,
                3,
                true,
                TRAIT_MEGA,
                vec![(cost_c(1), 0), (cost_c(3), 20)],
            ),
            ("Azurill", 30, 0, 1, false, 0, vec![(EnergyCost::FREE, 0)]),
        ] {
            let d = def(name);
            assert_eq!(d.supertype, Supertype::Creature);
            assert_eq!(d.stage, Some(Stage::Basic));
            assert_eq!(d.element, Element::Colorless);
            assert_eq!(d.hp, hp);
            assert_eq!(d.weakness, Some(Element::Fighting));
            assert_eq!(d.resistance, None);
            assert_eq!(d.retreat_cost, retreat);
            assert_eq!(d.prize_value, prize);
            assert_eq!(d.has_rule_box, rule_box);
            assert_eq!(d.trait_mask, traits);
            assert!(!d.is_tera && !d.is_ace_spec);
            assert!(d.ability.is_none() && d.evolves_from_species.is_none());
            let compiled = d
                .attacks
                .iter()
                .flatten()
                .map(|a| {
                    assert!(a.program.is_some());
                    (a.cost, a.base_damage)
                })
                .collect::<Vec<_>>();
            assert_eq!(compiled, attacks);
        }
        let d = def("Canari");
        assert_eq!(d.supertype, Supertype::Trainer);
        assert_eq!(d.trainer_kind, Some(CoreTrainerKind::Supporter));
        assert!(d.trainer_program.is_some() && !d.is_ace_spec);
    }

    /// Board with an Audino carrying one Energy, one friendly Bench creature, and a sturdy
    /// opposing Active.
    fn audino_board(
        audino_energy: &'static [(CardDefId, i32)],
        opp_energy: &'static [(CardDefId, i32)],
    ) -> [SettledBoardSlot<'static>; MAX_BOARD_SLOTS] {
        let mut board = [SettledBoardSlot::default(); MAX_BOARD_SLOTS];
        board[0] = SettledBoardSlot {
            attached_energy: audino_energy,
            ..basic("Mega Audino ex")
        };
        board[1] = basic("Azurill");
        board[OPP_ACTIVE] = SettledBoardSlot {
            attached_energy: opp_energy,
            ..basic("Dhelmise")
        };
        board
    }

    #[test]
    fn kaleidowaltz_flips_all_coins_before_one_search_capped_at_two_per_heads() {
        let one = Box::leak(Box::new([card("Psychic Energy")]));
        let top = [card("Darkness Energy"); 8];
        for coins in 0u8..8 {
            let flips =
                [coins & 4, coins & 2, coins & 1].map(|bit| if bit != 0 { HEADS } else { TAILS });
            let heads = flips.iter().filter(|&&f| f == HEADS).count();
            let mut g = Game::new(&audino_board(one, &[]), &top, &[]);
            g.act(Action::Attack { attack_idx: 0 });
            for flip in flips {
                g.chance(flip);
            }
            if heads == 0 {
                // No search and no shuffle on 0 heads.
                assert_eq!(g.state.phase(), Phase::Main, "0 heads skips shuffle");
            } else {
                for n in 0..2 * heads {
                    assert!(g.legal(Action::Done), "the search minimum is zero");
                    assert!(!g.legal(Action::ChooseCardDef {
                        def_id: id("Mega Audino ex")
                    }));
                    g.pick("Darkness Energy");
                    let slot = if n % 2 == 0 { 0 } else { 1 };
                    assert!(g.legal(Action::ChooseSlot { slot: 1 }));
                    g.act(Action::ChooseSlot { slot });
                }
                g.chance(0);
            }
            assert_eq!(g.state.phase(), Phase::Main, "{flips:?}");
            assert_eq!(g.energy_on(0) + g.energy_on(1), 1 + 2 * heads, "{flips:?}");
            assert_eq!(g.energy_on(1), heads, "{flips:?}");
        }
    }

    #[test]
    fn kaleidowaltz_search_may_stop_early_and_still_randomizes_the_deck() {
        let one = Box::leak(Box::new([card("Psychic Energy")]));
        let mut g = Game::new(&audino_board(one, &[]), &[card("Darkness Energy"); 6], &[]);
        let deck = g.view().own_deck_len;
        g.act(Action::Attack { attack_idx: 0 });
        for _ in 0..3 {
            g.chance(HEADS);
        }
        g.pick("Darkness Energy");
        g.act(Action::ChooseSlot { slot: 1 });
        g.act(Action::Done);
        g.chance(0);
        assert_eq!(g.state.phase(), Phase::Main);
        assert_eq!(g.view().own_deck_len, deck - 1);
        assert_eq!(g.energy_on(1), 1);
    }

    #[test]
    fn ear_force_adds_eighty_per_energy_unit_on_the_opposing_active() {
        let three = Box::leak(Box::new([card("Psychic Energy"); 3]));
        let opp: [&'static [(CardDefId, i32)]; 3] = [
            &[],
            Box::leak(Box::new([card("Darkness Energy")])),
            Box::leak(Box::new([card("Darkness Energy"), card("Fire Energy")])),
        ];
        for (energy, expected) in opp.into_iter().zip([20, 100, 180]) {
            let mut g = Game::new(&audino_board(three, energy), &[], &[]);
            g.spec.card_defs[id("Dhelmise").0 as usize].hp = 400;
            g.act(Action::Attack { attack_idx: 1 });
            assert_eq!(
                g.view().board[OPP_ACTIVE].as_ref().unwrap().damage,
                expected
            );
        }
    }

    #[test]
    fn azurill_attaches_one_energy_card_only_to_a_benched_creature() {
        let mut board = [SettledBoardSlot::default(); MAX_BOARD_SLOTS];
        board[0] = basic("Azurill");
        board[OPP_ACTIVE] = basic("Dhelmise");
        let top = [
            card("Enriching Energy"),
            card("Ultra Ball"),
            card("Dhelmise"),
        ];

        // Without a Bench there is no destination: neither search nor shuffle occurs.
        let mut lone = Game::new(&board, &top, &[]);
        let deck = lone.view().own_deck_len;
        lone.act(Action::Attack { attack_idx: 0 });
        assert_eq!(lone.state.phase(), Phase::Main);
        assert_eq!(lone.view().own_deck_len, deck);
        assert_eq!(lone.energy_on(0), 0);

        board[1] = basic("Mega Audino ex");
        board[2] = basic("Azurill");
        let mut g = Game::new(&board, &top, &[]);
        g.act(Action::Attack { attack_idx: 0 });
        assert!(g.legal(Action::Done));
        for not_energy in ["Ultra Ball", "Dhelmise"] {
            assert!(!g.legal(Action::ChooseCardDef {
                def_id: id(not_energy)
            }));
        }
        g.pick("Enriching Energy");
        let slots = g.view().legal_actions;
        assert_eq!(
            slots,
            [
                Action::ChooseSlot { slot: 1 },
                Action::ChooseSlot { slot: 2 }
            ]
        );
        g.act(Action::ChooseSlot { slot: 2 });
        g.chance(0);
        assert_eq!(g.state.phase(), Phase::Main);
        assert_eq!(
            g.view().board[2].as_ref().unwrap().attached_energy,
            [id("Enriching Energy")]
        );
        assert_eq!(g.view().own_deck_len, deck - 1 - 2);
        assert_eq!(g.view().own_hand.len(), 0, "a deck attach never draws");
    }

    fn trainer_board() -> [SettledBoardSlot<'static>; MAX_BOARD_SLOTS] {
        let mut board = [SettledBoardSlot::default(); MAX_BOARD_SLOTS];
        board[0] = basic("Azurill");
        board[OPP_ACTIVE] = basic("Dhelmise");
        board
    }

    #[test]
    fn canari_requires_and_pays_a_discard_before_fetching_lightning_creatures() {
        let top = [
            card("Iron Thorns ex"),
            card("Tapu Koko ex"),
            card("Dhelmise"),
            card("Lightning Energy"),
        ];
        let play = Action::PlayTrainer {
            def_id: id("Canari"),
        };
        let lone = Game::new(&trainer_board(), &top, &[card("Canari")]);
        assert!(
            !lone.legal(play),
            "the discard cost needs another hand card"
        );

        let mut g = Game::new(
            &trainer_board(),
            &top,
            &[card("Canari"), card("Ultra Ball")],
        );
        let deck = g.view().own_deck_len;
        g.act(play);
        assert_eq!(
            g.view().legal_actions,
            [Action::ChooseCardDef {
                def_id: id("Ultra Ball")
            }]
        );
        g.pick("Ultra Ball");
        assert!(g.legal(Action::Done));
        for wrong in ["Dhelmise", "Lightning Energy"] {
            assert!(!g.legal(Action::ChooseCardDef { def_id: id(wrong) }));
        }
        g.pick("Iron Thorns ex");
        g.pick("Tapu Koko ex");
        g.act(Action::Done);
        g.chance(0);
        let v = g.view();
        assert_eq!(v.own_hand, [id("Iron Thorns ex"), id("Tapu Koko ex")]);
        assert!(v.own_discard.contains(&id("Ultra Ball")) && v.own_discard.contains(&id("Canari")));
        assert_eq!(v.own_deck_len, deck - 2);
        for name in ["Iron Thorns ex", "Tapu Koko ex"] {
            assert!(v.public_events.contains(&PublicEvent::SearchReveal {
                seat: Seat::P0,
                def_id: id(name)
            }));
        }
    }

    #[test]
    fn canari_caps_the_search_at_four() {
        let top = [card("Iron Thorns ex"); 3]
            .into_iter()
            .chain([card("Tapu Koko ex"); 3])
            .collect::<Vec<_>>();
        let mut g = Game::new(
            &trainer_board(),
            &top,
            &[card("Canari"), card("Ultra Ball")],
        );
        g.act(Action::PlayTrainer {
            def_id: id("Canari"),
        });
        g.pick("Ultra Ball");
        for name in [
            "Iron Thorns ex",
            "Iron Thorns ex",
            "Tapu Koko ex",
            "Tapu Koko ex",
        ] {
            g.pick(name);
        }
        assert_eq!(g.state.phase(), Phase::AwaitChance);
        g.chance(0);
        assert_eq!(g.view().own_hand.len(), 4);
    }
}
