//! Independently verified Standard printings for the Darkness shard.

use crate::{
    CardProvenance, CardVerificationStatus, PrintingAlias, StandardCardEntry,
    author::{CardDraft, ability, attack, pick, plain_attack, prog},
    traits::{TRAIT_MEGA, TRAIT_N},
};
use prizeline_core::{
    BoardFilter, COND_POISONED, CardFilter, Condition, Element, EnergyCost, PassiveEffect,
    PickDest, PickZone,
    RelSeat::{Actor, Opponent},
    bytecode::{DamageScale, TopDeckRest},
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
    item(
        "N's PP Up",
        "JTG",
        "153",
        &[Effect::DiscardRecovery],
        verified(
            "https://limitlesstcg.com/cards/JTG/153",
            "Move one Basic Energy from your discard pile to a Pokémon with the N trait on your Bench. Equivalent printings: https://limitlesstcg.com/cards/ASC/195 and https://limitlesstcg.com/cards/ASC/262.",
        ),
    ),
    StandardCardEntry {
        canonical_name: "Pecharunt ex",
        canonical_set: "SFA",
        canonical_number: "39",
        supertype: CardSupertype::Creature,
        stage: Some(CreatureStage::Basic),
        trainer_kind: None,
        energy_kind: None,
        element: Some(ElementType::Darkness),
        hp: 190,
        prize_value: 2,
        trait_mask: 0,
        has_rule_box: true,
        is_ace_spec: false,
        is_tera: false,
        categories: &[
            Effect::SwitchActive,
            Effect::ApplySpecialCondition,
            Effect::ActiveAttackDamage,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/SFA/39",
            "Promote a Benched Darkness Pokémon of a different name and Poison it. All copies share one use per turn. The attack scales by 60 per Prize taken by the opponent. Equivalent printings: https://limitlesstcg.com/cards/SFA/85, https://limitlesstcg.com/cards/SFA/93, https://limitlesstcg.com/cards/SFA/95, and https://limitlesstcg.com/cards/PRE/163.",
        ),
    },
    item(
        "Tool Scrapper",
        "ASC",
        "212",
        &[],
        verified(
            "https://limitlesstcg.com/cards/ASC/212",
            "Discard one or two attached Tools across either player's board. The minimum of one is confirmed by the card-specific example in rule D-05 (https://trainers-asia.portal-pokemon.com/sg/wp-content/uploads/sites/6/2025/10/EN_advanced_manual-2025.pdf#page=41). Equivalent printings: https://limitlesstcg.com/cards/DRX/116, https://limitlesstcg.com/cards/RCL/168, https://limitlesstcg.com/cards/RCL/208, https://limitlesstcg.com/cards/WHT/85, and https://limitlesstcg.com/cards/CRI/115.",
        ),
    ),
    StandardCardEntry {
        canonical_name: "Carvanha",
        canonical_set: "PFL",
        canonical_number: "60",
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
        categories: &[Effect::ActiveAttackDamage],
        provenance: verified(
            "https://limitlesstcg.com/cards/PFL/60",
            "The attack deals 30 damage to the defending Active and 10 recoil damage to the attacker.",
        ),
    },
    StandardCardEntry {
        canonical_name: "Mega Sharpedo ex",
        canonical_set: "PFL",
        canonical_number: "61",
        supertype: CardSupertype::Creature,
        stage: Some(CreatureStage::Stage1),
        trainer_kind: None,
        energy_kind: None,
        element: Some(ElementType::Darkness),
        hp: 330,
        prize_value: 3,
        trait_mask: TRAIT_MEGA,
        has_rule_box: true,
        is_ace_spec: false,
        is_tera: false,
        categories: &[Effect::ActiveAttackDamage, Effect::DrawCards],
        provenance: verified(
            "https://limitlesstcg.com/cards/PFL/61",
            "Evolves from Carvanha and gives up three Prizes. The first attack hits for 70 and draws two cards. The second hits for 120, with a flat 150 bonus when the attacker has damage counters. Equivalent printings: https://limitlesstcg.com/cards/PFL/113 and https://limitlesstcg.com/cards/PFL/127.",
        ),
    },
    StandardCardEntry {
        canonical_name: "Tatsugiri",
        canonical_set: "TWM",
        canonical_number: "131",
        supertype: CardSupertype::Creature,
        stage: Some(CreatureStage::Basic),
        trainer_kind: None,
        energy_kind: None,
        element: Some(ElementType::Dragon),
        hp: 70,
        prize_value: 1,
        trait_mask: 0,
        has_rule_box: false,
        is_ace_spec: false,
        is_tera: false,
        categories: &[Effect::DeckSearchAndShuffle, Effect::ActiveAttackDamage],
        provenance: verified(
            "https://limitlesstcg.com/cards/TWM/131",
            "Only while Active, privately inspect up to the first six cards, show at most one Supporter taken into hand, and shuffle the rest into the deck. The attack hits for 50. Equivalent printings: https://limitlesstcg.com/cards/TWM/186 and https://limitlesstcg.com/cards/SVP/118.",
        ),
    },
];

const fn item(
    name: &'static str,
    set: &'static str,
    number: &'static str,
    categories: &'static [Effect],
    provenance: CardProvenance,
) -> StandardCardEntry {
    StandardCardEntry {
        canonical_name: name,
        canonical_set: set,
        canonical_number: number,
        supertype: CardSupertype::Trainer,
        stage: None,
        trainer_kind: Some(TrainerKind::Item),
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
    alias("SFA", "55", "PRE", "95"),
    alias("ASC", "195", "JTG", "153"),
    alias("ASC", "262", "JTG", "153"),
    alias("SFA", "85", "SFA", "39"),
    alias("SFA", "93", "SFA", "39"),
    alias("SFA", "95", "SFA", "39"),
    alias("PRE", "163", "SFA", "39"),
    alias("DRX", "116", "ASC", "212"),
    alias("RCL", "168", "ASC", "212"),
    alias("RCL", "208", "ASC", "212"),
    alias("WHT", "85", "ASC", "212"),
    alias("CRI", "115", "ASC", "212"),
    alias("PFL", "113", "PFL", "61"),
    alias("PFL", "127", "PFL", "61"),
    alias("TWM", "186", "TWM", "131"),
    alias("SVP", "118", "TWM", "131"),
];

pub fn author_card(entry: &StandardCardEntry) -> Option<Result<CardDraft, BuildError>> {
    use Element::{Darkness, Fighting, Fire, Grass, Lightning, Water};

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
            ("JTG", "153") => CardDraft {
                trainer: Some(prog(|b| {
                    let bench = BoardFilter::BenchWithTrait(TRAIT_N);
                    b.preconditions([
                        Condition::HasZoneMatching {
                            seat: Actor,
                            zone: PickZone::Discard,
                            filter: CardFilter::BasicEnergy,
                            min: 1,
                        },
                        Condition::HasBoardMatching {
                            seat: Actor,
                            filter: bench,
                        },
                    ]);
                    pick(
                        b,
                        PickZone::Discard,
                        CardFilter::BasicEnergy,
                        1,
                        1,
                        PickDest::AttachToMatchingActorSlots(bench),
                        false,
                    );
                })?),
                ..CardDraft::default()
            },
            ("SFA", "39") => CardDraft {
                weakness: Some(Fighting),
                retreat: 1,
                ability: Some(ability(Some(10), false, |b| {
                    let bench = BoardFilter::BenchOfElementExcludingSourceSpecies(Darkness);
                    b.precondition(Condition::HasBoardMatching {
                        seat: Actor,
                        filter: bench,
                    })
                    .switch_own_matching_bench_to_active(bench, true);
                })?),
                attacks: vec![attack(EnergyCost::single(Darkness, 2, 0), 0, |b| {
                    b.deal_scaled_damage(0, 60, DamageScale::OppPrizesTaken, false);
                })?],
                ..CardDraft::default()
            },
            ("ASC", "212") => CardDraft {
                trainer: Some(prog(|b| {
                    b.any_preconditions([Actor, Opponent].map(|seat| {
                        Condition::HasBoardMatching {
                            seat,
                            filter: BoardFilter::HasTool,
                        }
                    }))
                    .discard_tools_range(Opponent, true, 1, 2);
                })?),
                ..CardDraft::default()
            },
            ("PFL", "60") => CardDraft {
                weakness: Some(Grass),
                retreat: 1,
                attacks: vec![attack(EnergyCost::single(Darkness, 1, 0), 30, |b| {
                    b.deal_active_damage(30).self_attack_damage(10);
                })?],
                ..CardDraft::default()
            },
            ("PFL", "61") => CardDraft {
                weakness: Some(Grass),
                evolves_from: Some("Carvanha"),
                attacks: vec![
                    attack(EnergyCost::single(Darkness, 1, 0), 70, |b| {
                        b.deal_active_damage(70).draw(Actor, 2);
                    })?,
                    attack(EnergyCost::single(Darkness, 2, 0), 120, |b| {
                        b.if_else(
                            Condition::HostDamaged,
                            |b| {
                                b.deal_active_damage(270);
                            },
                            |b| {
                                b.deal_active_damage(120);
                            },
                        );
                    })?,
                ],
                ..CardDraft::default()
            },
            ("TWM", "131") => CardDraft {
                retreat: 1,
                ability: Some(ability(None, false, |b| {
                    b.preconditions([Condition::HostIsActive, Condition::DeckNonEmpty(Actor)])
                        .top_deck_pick_revealed(
                            6,
                            0,
                            1,
                            CardFilter::Supporter,
                            TopDeckRest::ShuffleIntoDeck,
                        );
                })?),
                attacks: vec![plain_attack(EnergyCost::dual(Fire, 1, Water, 1, 0), 50)?],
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
        Phase, PlayerView, PublicEvent, Seat, SettledBoardSlot, SettledMainSnapshot, Stage,
        Supertype, TrainerKind as CoreTrainerKind, active_slot,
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
            Self::with_zones(board, deck_top, &[], &[], 0)
        }

        fn with_zones(
            board: &[SettledBoardSlot<'_>; MAX_BOARD_SLOTS],
            deck_top: &[(CardDefId, i32)],
            hand: &[(CardDefId, i32)],
            discard: &[(CardDefId, i32)],
            opp_prizes_taken: usize,
        ) -> Self {
            let filler = card("Psychic Energy");
            let prize_cards = [filler; 6];
            let (opp_taken, opp_prizes) = prize_cards.split_at(opp_prizes_taken);
            let hands = [hand, opp_taken];
            let discards = [discard, &[]];
            let prizes = [&prize_cards[..], opp_prizes];
            let deck = |seat: Seat, slots: &[SettledBoardSlot<'_>], top: &[(CardDefId, i32)]| {
                let seat = seat as usize;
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
                    60 - in_play.len()
                        - prizes[seat].len()
                        - hands[seat].len()
                        - discards[seat].len(),
                    filler,
                );
                let defs = in_play
                    .iter()
                    .chain(prizes[seat])
                    .chain(hands[seat])
                    .chain(discards[seat])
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
                hand: hands,
                discard: discards,
                lost: [&[]; 2],
                deck: [&pile0, &pile1],
                prizes,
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

    #[test]
    fn wave_two_printings_share_verified_definitions_with_their_aliases() {
        for (name, set, number, aliases) in [
            (
                "N's PP Up",
                "JTG",
                "153",
                &[("ASC", "195"), ("ASC", "262")][..],
            ),
            (
                "Pecharunt ex",
                "SFA",
                "39",
                &[("SFA", "85"), ("SFA", "93"), ("SFA", "95"), ("PRE", "163")],
            ),
            (
                "Tool Scrapper",
                "ASC",
                "212",
                &[
                    ("DRX", "116"),
                    ("RCL", "168"),
                    ("RCL", "208"),
                    ("WHT", "85"),
                    ("CRI", "115"),
                ],
            ),
            ("Carvanha", "PFL", "60", &[]),
            (
                "Mega Sharpedo ex",
                "PFL",
                "61",
                &[("PFL", "113"), ("PFL", "127")],
            ),
            ("Tatsugiri", "TWM", "131", &[("TWM", "186"), ("SVP", "118")]),
        ] {
            let entry = ENTRIES
                .iter()
                .find(|entry| entry.canonical_name == name)
                .unwrap();
            assert_eq!((entry.canonical_set, entry.canonical_number), (set, number));
            for (set, number) in [(set, number)].into_iter().chain(aliases.iter().copied()) {
                let deck = parse_and_validate_standard_deck(&format!(
                    "1 Carvanha PFL 60\n1 {name} {set} {number}\n58 Darkness Energy MEE 15"
                ))
                .unwrap();
                assert_eq!(resolved_deck_def_ids(&deck)[1], id(name));
            }
            for (set, number) in aliases {
                assert!(
                    entry
                        .provenance
                        .ruling
                        .note
                        .contains(&format!("https://limitlesstcg.com/cards/{set}/{number}"))
                );
            }
        }
        assert_ne!(
            resolve_printing(&PrintingId::new("BLK", "85")),
            Some(id("Tool Scrapper").0 as usize)
        );
    }

    #[test]
    fn wave_two_compiled_card_stats_and_costs_match_the_printings() {
        use Element::{Darkness, Dragon, Fighting, Fire, Grass, Water};

        let pool = compile_standard_card_pool().unwrap();
        let def = |name| &pool.card_defs[id(name).0 as usize];
        let dark = EnergyCost::single(Darkness, 1, 0);
        let double_dark = EnergyCost::single(Darkness, 2, 0);
        for (name, stage, element, hp, weakness, retreat, prizes, traits, attacks) in [
            (
                "Pecharunt ex",
                Stage::Basic,
                Darkness,
                190,
                Some(Fighting),
                1,
                2,
                0,
                [Some((double_dark, 0)), None],
            ),
            (
                "Carvanha",
                Stage::Basic,
                Darkness,
                70,
                Some(Grass),
                1,
                1,
                0,
                [Some((dark, 30)), None],
            ),
            (
                "Mega Sharpedo ex",
                Stage::Stage1,
                Darkness,
                330,
                Some(Grass),
                0,
                3,
                TRAIT_MEGA,
                [Some((dark, 70)), Some((double_dark, 120))],
            ),
            (
                "Tatsugiri",
                Stage::Basic,
                Dragon,
                70,
                None,
                1,
                1,
                0,
                [Some((EnergyCost::dual(Fire, 1, Water, 1, 0), 50)), None],
            ),
        ] {
            let def = def(name);
            assert_eq!(def.supertype, Supertype::Creature);
            assert_eq!(def.stage, Some(stage));
            assert_eq!(def.element, element);
            assert_eq!(def.hp, hp);
            assert_eq!(def.weakness, weakness);
            assert_eq!(def.resistance, None);
            assert_eq!(def.retreat_cost, retreat);
            assert_eq!(def.prize_value, prizes);
            assert_eq!(def.trait_mask, traits);
            assert_eq!(def.has_rule_box, prizes > 1);
            assert!(!def.is_tera && !def.is_ace_spec);
            assert_eq!(
                def.attacks
                    .map(|attack| attack.map(|a| (a.cost, a.base_damage))),
                attacks
            );
        }
        assert_eq!(
            def("Pecharunt ex").ability.unwrap().named_group_bit,
            Some(10)
        );
        assert_eq!(def("Tatsugiri").ability.unwrap().named_group_bit, None);
        assert_eq!(
            def("Mega Sharpedo ex").evolves_from_species,
            Some(def("Carvanha").species_id)
        );
        for name in ["N's PP Up", "Tool Scrapper"] {
            let def = def(name);
            assert_eq!(def.supertype, Supertype::Trainer);
            assert_eq!(def.trainer_kind, Some(CoreTrainerKind::Item));
            assert!(def.trainer_program.is_some());
        }
    }

    #[test]
    fn pp_up_requires_discarded_basic_energy_and_only_attaches_to_own_benched_n_pokemon() {
        let hand = [card("N's PP Up")];
        let discard = [
            card("Ignition Energy"),
            card("Darkness Energy"),
            card("Fire Energy"),
        ];
        let mut board = [SettledBoardSlot::default(); MAX_BOARD_SLOTS];
        board[0] = basic("N's Zorua");
        board[1] = basic("Carvanha");
        board[OPP_ACTIVE] = basic("Toxel");
        board[OPP_ACTIVE + 1] = basic("N's Reshiram");
        let play = Action::PlayTrainer {
            def_id: id("N's PP Up"),
        };
        let game = Game::with_zones(&board, &[], &hand, &discard, 0);
        assert!(!game.view().legal_actions.contains(&play));

        board[2] = basic("N's Reshiram");
        let game = Game::with_zones(&board, &[], &hand, &discard[..1], 0);
        assert!(!game.view().legal_actions.contains(&play));

        let mut game = Game::with_zones(&board, &[], &hand, &discard, 0);
        game.act(play);
        let fire = Action::ChooseCardDef {
            def_id: id("Fire Energy"),
        };
        let dark = Action::ChooseCardDef {
            def_id: id("Darkness Energy"),
        };
        let legal = game.view().legal_actions;
        assert_eq!(legal.len(), 2);
        assert!(legal.contains(&dark) && legal.contains(&fire));
        game.act(fire);
        let target = Action::ChooseSlot { slot: 2 };
        assert_eq!(game.view().legal_actions, [target]);
        game.act(target);
        let view = game.view();
        assert_eq!(
            view.board[2].as_ref().unwrap().attached_energy,
            [id("Fire Energy")]
        );
        assert!(!view.own_discard.contains(&id("Fire Energy")));
        for name in ["Ignition Energy", "Darkness Energy", "N's PP Up"] {
            assert!(view.own_discard.contains(&id(name)));
        }
    }

    #[test]
    fn subjugating_chains_excludes_pecharunt_and_poisons_its_target_once_per_turn() {
        let energy = [card("Darkness Energy")];
        let tool = [card("Binding Mochi")];
        let alias_def = CardDefId(resolve_printing(&PrintingId::new("SFA", "93")).unwrap() as u16);
        let mut board = [SettledBoardSlot::default(); MAX_BOARD_SLOTS];
        board[0] = basic("Toxel");
        board[1] = basic("Pecharunt ex");
        board[2] = SettledBoardSlot {
            root: Some((alias_def, 0)),
            ..basic("Pecharunt ex")
        };
        board[3] = basic("Tatsugiri");
        board[OPP_ACTIVE] = basic("Mega Kangaskhan ex");
        let use_chains = Action::UseAbility { slot: 1 };
        let second_copy = Action::UseAbility { slot: 2 };
        let game = Game::new(&board, &[]);
        assert!(!game.view().legal_actions.contains(&use_chains));

        board[4] = SettledBoardSlot {
            attached_energy: &energy,
            attached_tools: &tool,
            ..basic("Carvanha")
        };
        let mut game = Game::new(&board, &[]);
        assert!(game.view().legal_actions.contains(&second_copy));
        game.act(use_chains);
        let target = Action::ChooseSlot { slot: 4 };
        assert_eq!(game.view().legal_actions, [target]);
        game.act(target);
        let view = game.view();
        let active = view.board[0].as_ref().unwrap();
        assert_eq!(active.root_def, Some(id("Carvanha")));
        assert_eq!(active.special_conditions, COND_POISONED);
        let former_active = view.board[4].as_ref().unwrap();
        assert_eq!(former_active.root_def, Some(id("Toxel")));
        assert_eq!(former_active.special_conditions, 0);
        assert!(!view.legal_actions.contains(&use_chains));
        assert!(!view.legal_actions.contains(&second_copy));
        game.act(Action::Attack { attack_idx: 0 });
        assert_eq!(
            game.view().board[OPP_ACTIVE].as_ref().unwrap().damage,
            30 + 40
        );
    }

    #[test]
    fn irritated_outburst_scales_with_opponents_prizes_taken() {
        let energy = [card("Darkness Energy"); 2];
        let mut board = [SettledBoardSlot::default(); MAX_BOARD_SLOTS];
        board[0] = SettledBoardSlot {
            attached_energy: &energy,
            ..basic("Pecharunt ex")
        };
        board[OPP_ACTIVE] = basic("Mega Kangaskhan ex");
        for taken in [0, 1, 4] {
            let mut game = Game::with_zones(&board, &[], &[], &[], taken);
            game.act(Action::Attack { attack_idx: 0 });
            assert_eq!(
                game.view().board[OPP_ACTIVE].as_ref().unwrap().damage,
                60 * taken as u16
            );
        }
    }

    #[test]
    fn tool_scrapper_requires_a_target_and_discards_one_or_two_tools_across_both_boards() {
        let hand = [card("Tool Scrapper")];
        let mochi = [card("Binding Mochi")];
        let balloon = [card("Air Balloon")];
        let mut board = [SettledBoardSlot::default(); MAX_BOARD_SLOTS];
        board[0] = basic("Carvanha");
        board[1] = basic("Tatsugiri");
        board[OPP_ACTIVE] = basic("Toxel");
        let play = Action::PlayTrainer {
            def_id: id("Tool Scrapper"),
        };
        let game = Game::with_zones(&board, &[], &hand, &[], 0);
        assert!(!game.view().legal_actions.contains(&play));
        for slot in [0, OPP_ACTIVE] {
            board[slot].attached_tools = &mochi;
            let mut game = Game::with_zones(&board, &[], &hand, &[], 0);
            game.act(play);
            let target = Action::ChooseSlot { slot: slot as u8 };
            assert_eq!(game.view().legal_actions, [target]);
            game.act(target);
            assert_eq!(game.view().phase, Phase::Main);
            assert!(
                game.view().board[slot]
                    .as_ref()
                    .unwrap()
                    .attached_tools
                    .is_empty()
            );
            board[slot].attached_tools = &[];
        }

        board[0].attached_tools = &mochi;
        board[1].attached_tools = &balloon;
        board[OPP_ACTIVE].attached_tools = &balloon;
        let own = Action::ChooseSlot { slot: 0 };
        let opp = Action::ChooseSlot {
            slot: OPP_ACTIVE as u8,
        };
        let mut game = Game::with_zones(&board, &[], &hand, &[], 0);
        game.act(play);
        let legal = game.view().legal_actions;
        assert_eq!(legal.len(), 3);
        assert!(legal.contains(&own) && legal.contains(&opp));
        assert!(!legal.contains(&Action::Done));
        assert!(game.state.apply_action(&game.spec, Action::Done).is_err());
        game.act(opp);
        assert!(game.view().legal_actions.contains(&Action::Done));
        let mut stop_after_one = Game {
            spec: game.spec.clone(),
            state: game.state.snapshot(),
        };
        stop_after_one.act(Action::Done);
        let stopped = stop_after_one.view();
        assert_eq!(
            stopped.board[0].as_ref().unwrap().attached_tools,
            [id("Binding Mochi")]
        );
        assert_eq!(stopped.opp_discard, [id("Air Balloon")]);

        game.act(own);
        let view = game.view();
        assert_eq!(view.phase, Phase::Main);
        assert!(view.board[0].as_ref().unwrap().attached_tools.is_empty());
        assert!(
            view.board[OPP_ACTIVE]
                .as_ref()
                .unwrap()
                .attached_tools
                .is_empty()
        );
        assert_eq!(
            view.board[1].as_ref().unwrap().attached_tools,
            [id("Air Balloon")]
        );
        assert_eq!(view.opp_discard, [id("Air Balloon")]);
        assert!(view.own_discard.contains(&id("Binding Mochi")));
        assert!(view.own_discard.contains(&id("Tool Scrapper")));
    }

    #[test]
    fn reckless_charge_applies_recoil_alongside_attack_damage() {
        let energy = [card("Darkness Energy")];
        let mut board = [SettledBoardSlot::default(); MAX_BOARD_SLOTS];
        board[0] = SettledBoardSlot {
            attached_energy: &energy,
            ..basic("Carvanha")
        };
        board[1] = basic("Toxel");
        board[OPP_ACTIVE] = basic("Mega Kangaskhan ex");
        let mut game = Game::new(&board, &[]);
        game.act(Action::Attack { attack_idx: 0 });
        let view = game.view();
        assert_eq!(view.board[0].as_ref().unwrap().damage, 10);
        assert_eq!(view.board[OPP_ACTIVE].as_ref().unwrap().damage, 30);

        board[0].damage = 60;
        let mut game = Game::new(&board, &[]);
        game.act(Action::Attack { attack_idx: 0 });
        let view = game.view();
        assert!(view.own_discard.contains(&id("Carvanha")));
        assert_eq!(view.board[OPP_ACTIVE].as_ref().unwrap().damage, 30);
        assert_eq!(view.opp_prizes_len, 5);
        game.act(Action::ChooseSlot { slot: 1 });
        let view = game.view();
        assert_eq!(view.board[0].as_ref().unwrap().root_def, Some(id("Toxel")));
    }

    #[test]
    fn sharpedo_evolves_from_carvanha_and_its_damage_bonus_is_flat() {
        let energy = [card("Darkness Energy"); 2];
        let hand = [card("Mega Sharpedo ex")];
        let mut board = [SettledBoardSlot::default(); MAX_BOARD_SLOTS];
        board[0] = SettledBoardSlot {
            attached_energy: &energy,
            ..basic("Carvanha")
        };
        board[1] = basic("Toxel");
        board[OPP_ACTIVE] = basic("Mega Kangaskhan ex");
        let evolve = Action::Evolve {
            def_id: id("Mega Sharpedo ex"),
            slot: 0,
        };
        for (damage, expected) in [(0, 120), (10, 270), (60, 270)] {
            board[0].damage = damage;
            let mut game = Game::with_zones(&board, &[], &hand, &[], 0);
            assert!(!game.view().legal_actions.contains(&Action::Evolve {
                def_id: id("Mega Sharpedo ex"),
                slot: 1
            }));
            game.act(evolve);
            let active = game.view().board[0].clone().unwrap();
            assert_eq!(active.root_def, Some(id("Mega Sharpedo ex")));
            assert_eq!(active.under_evolutions, [id("Carvanha")]);
            assert_eq!(active.damage, damage);
            game.act(Action::Attack { attack_idx: 1 });
            assert_eq!(
                game.view().board[OPP_ACTIVE].as_ref().unwrap().damage,
                expected
            );
        }

        board[0].attached_energy = &energy[..1];
        let top = [
            card("Fire Energy"),
            card("Psychic Energy"),
            card("Water Energy"),
        ];
        let mut game = Game::with_zones(&board, &top, &hand, &[], 0);
        game.act(evolve);
        assert!(
            !game
                .view()
                .legal_actions
                .contains(&Action::Attack { attack_idx: 1 })
        );
        game.act(Action::Attack { attack_idx: 0 });
        let view = game.view();
        assert_eq!(view.board[OPP_ACTIVE].as_ref().unwrap().damage, 70);
        assert_eq!(view.own_hand.len(), 2);
        assert!(view.own_hand.contains(&id("Fire Energy")));
        assert!(view.own_hand.contains(&id("Psychic Energy")));
    }

    #[test]
    fn attract_customers_privately_looks_at_six_and_reveals_only_the_picked_supporter() {
        let energy = [card("Fire Energy"), card("Water Energy")];
        let top = [
            card("Darkness Energy"),
            card("Carvanha"),
            card("Tool Scrapper"),
            card("Fire Energy"),
            card("Psychic Energy"),
            card("Boss's Orders"),
            card("Lillie's Determination"),
        ];
        let mut board = [SettledBoardSlot::default(); MAX_BOARD_SLOTS];
        board[0] = basic("Carvanha");
        board[1] = SettledBoardSlot {
            attached_energy: &energy,
            ..basic("Tatsugiri")
        };
        board[OPP_ACTIVE] = basic("Mega Kangaskhan ex");
        let game = Game::new(&board, &top);
        assert!(
            !game
                .view()
                .legal_actions
                .contains(&Action::UseAbility { slot: 1 })
        );

        board.swap(0, 1);
        let ability = Action::UseAbility { slot: 0 };
        let boss = id("Boss's Orders");
        let mut game = Game::new(&board, &top);
        let deck_size = game.view().own_deck_len;
        game.act(ability);
        let view = game.view();
        assert_eq!(view.own_revealed.len(), 6);
        assert_eq!(
            view.legal_actions,
            [Action::Done, Action::ChooseCardDef { def_id: boss }]
        );
        let opp = game.state.player_view(&game.spec, Seat::P1);
        assert!(opp.own_revealed.is_empty() && opp.opp_revealed_hand.is_empty());
        assert!(opp.legal_actions.is_empty() && opp.public_events.is_empty());

        let mut declined = Game {
            spec: game.spec.clone(),
            state: game.state.snapshot(),
        };
        declined.act(Action::Done);
        declined.shuffle();
        assert_eq!(declined.view().own_deck_len, deck_size);
        assert!(declined.view().public_events.is_empty());
        assert!(!declined.view().legal_actions.contains(&ability));

        game.act(Action::ChooseCardDef { def_id: boss });
        game.shuffle();
        let opp = game.state.player_view(&game.spec, Seat::P1);
        assert_eq!(
            opp.public_events,
            [PublicEvent::SearchReveal {
                seat: Seat::P0,
                def_id: boss
            }]
        );
        assert_eq!(opp.opp_revealed_hand, [boss]);
        let view = game.view();
        assert_eq!(view.own_hand, [boss]);
        assert_eq!(view.own_deck_len, deck_size - 1);
        assert!(view.own_deck_known_top.is_empty());
        assert!(!view.legal_actions.contains(&ability));
        game.act(Action::Attack { attack_idx: 0 });
        assert_eq!(game.view().board[OPP_ACTIVE].as_ref().unwrap().damage, 50);
    }
}
