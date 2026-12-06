//! Independently verified Standard printings for the Darkness shard.

use crate::{
    CardProvenance, CardVerificationStatus, PrintingAlias, StandardCardEntry,
    author::{CardDraft, attack, pick, plain_attack},
    traits::TRAIT_N,
};
use prizeline_core::{
    COND_POISONED, CardFilter, Condition, Element, EnergyCost, PassiveEffect, PickDest, PickZone,
    RelSeat::Actor, bytecode::DamageScale,
};
use prizeline_dsl::{
    BuildError, CardSupertype, CreatureStage, EffectCategory as Effect, ElementType, RulingRef,
    TrainerKind,
};

const fn verified(source: &'static str, note: &'static str) -> CardProvenance {
    CardProvenance {
        status: CardVerificationStatus::Verified,
        ruling: RulingRef { source, note },
    }
}

pub const ENTRIES: &[StandardCardEntry] = &[
    StandardCardEntry {
        canonical_name: "N's Reshiram",
        canonical_set: "JTG",
        canonical_number: "116",
        supertype: CardSupertype::Creature,
        stage: Some(CreatureStage::Basic),
        trainer_kind: None,
        energy_kind: None,
        element: Some(ElementType::Dragon),
        hp: 130,
        prize_value: 1,
        trait_mask: TRAIT_N,
        has_rule_box: false,
        is_ace_spec: false,
        is_tera: false,
        categories: &[Effect::ActiveAttackDamage],
        provenance: verified(
            "https://limitlesstcg.com/cards/JTG/116",
            "The first attack converts each damage counter on the attacker into 20 base damage. The second hits for a fixed 170.",
        ),
    },
    StandardCardEntry {
        canonical_name: "Binding Mochi",
        canonical_set: "PRE",
        canonical_number: "95",
        supertype: CardSupertype::Trainer,
        stage: None,
        trainer_kind: Some(TrainerKind::Tool),
        energy_kind: None,
        element: None,
        hp: 0,
        prize_value: 1,
        trait_mask: 0,
        has_rule_box: false,
        is_ace_spec: false,
        is_tera: false,
        categories: &[Effect::ContinuousStatModifier],
        provenance: verified(
            "https://limitlesstcg.com/cards/PRE/95",
            "Poison on the holder adds 40 to its attack damage against the defending Active before type modifiers. The SFA/55 printing has the same effect (https://limitlesstcg.com/cards/SFA/55).",
        ),
    },
    StandardCardEntry {
        canonical_name: "Toxel",
        canonical_set: "PFL",
        canonical_number: "67",
        supertype: CardSupertype::Creature,
        stage: Some(CreatureStage::Basic),
        trainer_kind: None,
        energy_kind: None,
        element: Some(ElementType::Darkness),
        hp: 70,
        prize_value: 1,
        trait_mask: 0,
        has_rule_box: false,
        is_ace_spec: false,
        is_tera: false,
        categories: &[Effect::DeckSearchAndShuffle, Effect::ActiveAttackDamage],
        provenance: verified(
            "https://limitlesstcg.com/cards/PFL/67",
            "Recruit zero to two Basics from the deck to available Bench slots and randomize the deck after the search. A full Bench ends the attack before the search (https://asia.pokemon-card.com/my/wp-content/uploads/sites/6/2025/10/EN_advanced_manual-2025.pdf#page=31). The other attack hits for 20.",
        ),
    },
];

pub const PRINTING_ALIASES: &[PrintingAlias] = &[PrintingAlias {
    set: "SFA",
    number: "55",
    canonical_set: "PRE",
    canonical_number: "95",
}];

pub fn author_card(entry: &StandardCardEntry) -> Option<Result<CardDraft, BuildError>> {
    use Element::{Darkness, Fighting, Fire, Lightning};

    let build = || -> Result<Option<CardDraft>, BuildError> {
        let draft = match (entry.canonical_set, entry.canonical_number) {
            ("JTG", "116") => CardDraft {
                retreat: 2,
                attacks: vec![
                    attack(EnergyCost::dual(Fire, 1, Lightning, 1, 0), 0, |b| {
                        b.deal_scaled_damage(0, 20, DamageScale::HostDamageCounters, false);
                    })?,
                    plain_attack(EnergyCost::dual(Fire, 2, Lightning, 1, 1), 170)?,
                ],
                ..CardDraft::default()
            },
            ("PRE", "95") => CardDraft {
                passive: PassiveEffect::ActiveDamageBoostWhileCondition {
                    cond: Condition::HostHasCondition(COND_POISONED),
                    amount: 40,
                },
                ..CardDraft::default()
            },
            ("PFL", "67") => CardDraft {
                weakness: Some(Fighting),
                retreat: 1,
                attacks: vec![
                    attack(EnergyCost::single(Darkness, 1, 0), 0, |b| {
                        b.when(Condition::HasBenchSpace(Actor), |b| {
                            pick(
                                b,
                                PickZone::Deck,
                                CardFilter::BasicCreature { max_hp: None },
                                0,
                                2,
                                PickDest::ActorBench,
                                false,
                            );
                            b.shuffle_deck(Actor);
                        });
                    })?,
                    plain_attack(EnergyCost::single(Darkness, 1, 1), 20)?,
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
        DecklistError, PrintingId, compile_standard_card_pool, parse_and_validate_standard_deck,
        resolve_printing,
        worlds_2026::{card_def_id, resolved_deck_def_ids},
    };
    use prizeline_core::{
        Action, COND_BURNED, CardDefId, FormatConfig, MAX_BOARD_SLOTS, MatchSpec, MatchState,
        Phase, PlayerView, Seat, SettledBoardSlot, SettledMainSnapshot, Stage, Supertype,
        TrainerKind as CoreTrainerKind, active_slot,
    };
    use prizeline_dsl::verify_ruling_ref;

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

    struct Game {
        spec: MatchSpec,
        state: MatchState,
    }

    impl Game {
        fn new(
            board: &[SettledBoardSlot<'_>; MAX_BOARD_SLOTS],
            deck_top: &[(CardDefId, i32)],
        ) -> Self {
            let filler = card("Psychic Energy");
            let prizes = [filler; 6];
            let deck = |slots: &[SettledBoardSlot<'_>], top: &[(CardDefId, i32)]| {
                let in_play = slots
                    .iter()
                    .flat_map(|slot| {
                        slot.root
                            .iter()
                            .chain(slot.attached_energy)
                            .chain(slot.attached_tools)
                    })
                    .copied()
                    .collect::<Vec<_>>();
                let mut pile = top.to_vec();
                pile.resize(60 - in_play.len() - prizes.len(), filler);
                let defs = in_play
                    .iter()
                    .chain(&prizes)
                    .chain(&pile)
                    .map(|&(def, _)| def)
                    .collect::<Vec<_>>();
                (defs, pile)
            };
            let (p0, pile0) = deck(&board[..OPP_ACTIVE], deck_top);
            let (p1, pile1) = deck(&board[OPP_ACTIVE..], &[]);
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
                board_slots: board,
                hand: [&[]; 2],
                discard: [&[]; 2],
                lost: [&[]; 2],
                deck: [&pile0, &pile1],
                prizes: [&prizes; 2],
            };
            let (state, _) = MatchState::from_settled_main_snapshot(&spec, &snapshot).unwrap();
            Self { spec, state }
        }

        fn view(&self) -> PlayerView {
            self.state.player_view(&self.spec, Seat::P0)
        }

        fn act(&mut self, action: Action) {
            self.state.apply_action(&self.spec, action).unwrap();
            self.state.verify_invariants().unwrap();
        }

        fn shuffle(&mut self) {
            assert_eq!(self.state.phase(), Phase::AwaitChance);
            self.state.apply_chance(&self.spec, 0).unwrap();
            self.state.verify_invariants().unwrap();
        }
    }

    #[test]
    fn verified_printings_and_alias_enter_a_standard_deck() {
        let deck = parse_and_validate_standard_deck(
            "1 N's Reshiram JTG 116\n1 Binding Mochi PRE 95\n1 Binding Mochi SFA 55\n1 Toxel PFL 67\n56 Darkness Energy MEE 15",
        )
        .unwrap();
        let deck = resolved_deck_def_ids(&deck);
        assert_eq!(
            deck[..4],
            [
                id("N's Reshiram"),
                id("Binding Mochi"),
                id("Binding Mochi"),
                id("Toxel"),
            ],
        );
        let pool = compile_standard_card_pool().unwrap();
        MatchSpec::with_programs(
            FormatConfig::STANDARD_2026_02,
            pool.card_defs,
            pool.programs,
            &deck,
            &deck,
        )
        .unwrap();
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
        }
        assert_eq!(
            parse_and_validate_standard_deck(
                "1 Toxel PFL 67\n3 Binding Mochi PRE 95\n2 Binding Mochi SFA 55\n54 Darkness Energy MEE 15",
            ),
            Err(DecklistError::TooManyCopies {
                card_name: "Binding Mochi".into(),
                count: 5,
            })
        );
        assert_eq!(
            resolve_printing(&PrintingId::new("SFA", "61")),
            Some(id("Night Stretcher").0 as usize)
        );
    }

    #[test]
    fn compiled_stats_and_attack_costs_match_the_printings() {
        use Element::{Darkness, Dragon, Fighting, Fire, Lightning};

        let pool = compile_standard_card_pool().unwrap();
        for (name, element, hp, weakness, retreat_cost, trait_mask, attacks) in [
            (
                "N's Reshiram",
                Dragon,
                130,
                None,
                2,
                TRAIT_N,
                [
                    (EnergyCost::dual(Fire, 1, Lightning, 1, 0), 0),
                    (EnergyCost::dual(Fire, 2, Lightning, 1, 1), 170),
                ],
            ),
            (
                "Toxel",
                Darkness,
                70,
                Some(Fighting),
                1,
                0,
                [
                    (EnergyCost::single(Darkness, 1, 0), 0),
                    (EnergyCost::single(Darkness, 1, 1), 20),
                ],
            ),
        ] {
            let def = &pool.card_defs[id(name).0 as usize];
            assert_eq!(def.supertype, Supertype::Creature);
            assert_eq!(def.stage, Some(Stage::Basic));
            assert_eq!(def.element, element);
            assert_eq!(def.hp, hp);
            assert_eq!(def.weakness, weakness);
            assert_eq!(def.resistance, None);
            assert_eq!(def.retreat_cost, retreat_cost);
            assert_eq!(def.trait_mask, trait_mask);
            assert_eq!(def.prize_value, 1);
            assert!(!def.has_rule_box && !def.is_tera && !def.is_ace_spec);
            assert!(def.ability.is_none() && def.evolves_from_species.is_none());
            assert_eq!(
                def.attacks.map(|attack| {
                    let attack = attack.unwrap();
                    assert!(attack.program.is_some());
                    (attack.cost, attack.base_damage)
                }),
                attacks,
            );
        }
        let mochi = &pool.card_defs[id("Binding Mochi").0 as usize];
        assert_eq!(mochi.supertype, Supertype::Trainer);
        assert_eq!(mochi.trainer_kind, Some(CoreTrainerKind::Tool));
        assert!(mochi.trainer_program.is_none());
    }

    #[test]
    fn reshiram_counts_only_the_attackers_damage_for_powerful_rage() {
        let energy = [card("Fire Energy"), card("Lightning Energy")];
        let mut board = [SettledBoardSlot::default(); MAX_BOARD_SLOTS];
        board[0] = SettledBoardSlot {
            attached_energy: &energy,
            ..basic("N's Reshiram")
        };
        board[1] = SettledBoardSlot {
            damage: 30,
            ..basic("Toxel")
        };
        board[OPP_ACTIVE] = SettledBoardSlot {
            damage: 10,
            ..basic("Dhelmise")
        };
        for (damage, expected) in [(0, 10), (20, 50), (50, 110)] {
            board[0].damage = damage;
            let mut game = Game::new(&board, &[]);
            assert!(
                !game
                    .view()
                    .legal_actions
                    .contains(&Action::Attack { attack_idx: 1 })
            );
            game.act(Action::Attack { attack_idx: 0 });
            assert_eq!(
                game.view().board[OPP_ACTIVE].as_ref().unwrap().damage,
                expected
            );
        }

        let energy = [
            card("Fire Energy"),
            card("Lightning Energy"),
            card("Fire Energy"),
            card("Darkness Energy"),
        ];
        board[0].attached_energy = &energy;
        board[OPP_ACTIVE] = basic("Latias ex");
        let mut game = Game::new(&board, &[]);
        game.act(Action::Attack { attack_idx: 1 });
        assert_eq!(game.view().board[OPP_ACTIVE].as_ref().unwrap().damage, 170);
    }

    #[test]
    fn binding_mochi_requires_an_attached_tool_and_poison_before_weakness() {
        let energy = [card("Darkness Energy")];
        let mochi = [card("Binding Mochi")];
        let mut board = [SettledBoardSlot::default(); MAX_BOARD_SLOTS];
        board[0] = SettledBoardSlot {
            attached_energy: &energy,
            ..basic("N's Zorua")
        };
        board[OPP_ACTIVE] = basic("Dhelmise");
        for (tool, condition, expected) in [
            (&mochi[..], 0, 40),
            (&mochi[..], COND_BURNED, 40),
            (&[][..], COND_POISONED, 40),
            (&mochi[..], COND_POISONED, 120),
        ] {
            board[0].attached_tools = tool;
            board[0].special_conditions = condition;
            let mut game = Game::new(&board, &[]);
            game.act(Action::Attack { attack_idx: 0 });
            assert_eq!(
                game.view().board[OPP_ACTIVE].as_ref().unwrap().damage,
                expected
            );
        }
    }

    #[test]
    fn toxel_searches_for_basic_creatures_within_bench_capacity() {
        let energy = [card("Darkness Energy")];
        let mut board = [SettledBoardSlot::default(); MAX_BOARD_SLOTS];
        board[0] = SettledBoardSlot {
            attached_energy: &energy,
            ..basic("Toxel")
        };
        board[OPP_ACTIVE] = basic("Dhelmise");
        let top = [card("N's Reshiram"), card("Drakloak"), card("N's Zorua")];
        let recruit = Action::Attack { attack_idx: 0 };
        let reshiram = Action::ChooseCardDef {
            def_id: id("N's Reshiram"),
        };
        let zorua = Action::ChooseCardDef {
            def_id: id("N's Zorua"),
        };

        let mut game = Game::new(&board, &top);
        let deck_size = game.view().own_deck_len;
        game.act(recruit);
        let legal = game.view().legal_actions;
        assert_eq!(legal.len(), 3);
        assert!(
            legal.contains(&Action::Done) && legal.contains(&reshiram) && legal.contains(&zorua)
        );
        let mut declined = Game {
            spec: game.spec.clone(),
            state: game.state.snapshot(),
        };
        declined.act(Action::Done);
        declined.shuffle();
        assert_eq!(declined.view().own_deck_len, deck_size);
        game.act(reshiram);
        game.act(zorua);
        game.shuffle();
        let view = game.view();
        assert_eq!(view.own_deck_len, deck_size - 2);
        assert_eq!(
            view.board[1].as_ref().unwrap().root_def,
            Some(id("N's Reshiram"))
        );
        assert_eq!(
            view.board[2].as_ref().unwrap().root_def,
            Some(id("N's Zorua"))
        );
        assert_eq!(view.board[OPP_ACTIVE].as_ref().unwrap().damage, 0);

        board[1..5].fill(basic("Dreepy"));
        let mut game = Game::new(&board, &top);
        game.act(recruit);
        game.act(reshiram);
        game.shuffle();
        assert_eq!(
            game.view().board[5].as_ref().unwrap().root_def,
            Some(id("N's Reshiram"))
        );

        board[5] = basic("N's Zorua");
        let mut game = Game::new(&board, &top);
        game.act(recruit);
        let view = game.view();
        assert_eq!(view.phase, Phase::Main);
        assert_eq!(view.active_seat, Seat::P1);
        assert!(view.own_deck_known_multiset.is_empty());

        let energy = [card("Darkness Energy"), card("Psychic Energy")];
        board[0].attached_energy = &energy;
        let mut game = Game::new(&board, &top);
        game.act(Action::Attack { attack_idx: 1 });
        assert_eq!(game.view().board[OPP_ACTIVE].as_ref().unwrap().damage, 40);
    }
}
