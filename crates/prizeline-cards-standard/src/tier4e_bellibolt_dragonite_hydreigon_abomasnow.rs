//! Verified Wave 4e Standard printings.

use crate::{
    CardProvenance, CardVerificationStatus, PrintingAlias, StandardCardEntry,
    author::{CardDraft, ability, attack, pick, plain_attack},
    traits::TRAIT_IONO,
};
use prizeline_core::{
    CardFilter, Condition, Element, EnergyCost, PickDest, PickZone,
    RelSeat::{Actor, Opponent},
};
use prizeline_dsl::{
    BuildError, CardSupertype, CreatureStage, EffectCategory, ElementType, RulingRef, TrainerKind,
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
    categories: &[EffectCategory::ActiveAttackDamage],
    provenance: verified("", ""),
};

pub const ENTRIES: &[StandardCardEntry] = &[
    StandardCardEntry {
        canonical_name: "Levincia",
        canonical_set: "JTG",
        canonical_number: "150",
        supertype: CardSupertype::Trainer,
        trainer_kind: Some(TrainerKind::Stadium),
        stage: None,
        categories: &[EffectCategory::DiscardRecovery],
        provenance: verified(
            "https://limitlesstcg.com/cards/JTG/150",
            "The turn player can activate the Stadium once to recover one or two discarded Basic Lightning cards into hand.",
        ),
        ..BASIC
    },
    StandardCardEntry {
        canonical_name: "Iono's Tadbulb",
        canonical_set: "JTG",
        canonical_number: "52",
        element: Some(ElementType::Lightning),
        hp: 60,
        trait_mask: TRAIT_IONO,
        provenance: verified(
            "https://limitlesstcg.com/cards/JTG/52",
            "Tiny Charge hits for 30 and costs one Lightning plus one Colorless.",
        ),
        ..BASIC
    },
    StandardCardEntry {
        canonical_name: "Dratini",
        canonical_set: "ASC",
        canonical_number: "150",
        element: Some(ElementType::Dragon),
        hp: 80,
        provenance: verified(
            "https://limitlesstcg.com/cards/ASC/150",
            "Headbutt hits for 30 with one Water and one Lightning.",
        ),
        ..BASIC
    },
    StandardCardEntry {
        canonical_name: "Dragonair",
        canonical_set: "ASC",
        canonical_number: "151",
        stage: Some(CreatureStage::Stage1),
        element: Some(ElementType::Dragon),
        hp: 100,
        categories: &[
            EffectCategory::DeckSearchAndShuffle,
            EffectCategory::ActiveAttackDamage,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/ASC/151",
            "Each energized copy can search once per turn, showing the Evolution it takes into hand before shuffling. Tail Snap hits for 60.",
        ),
        ..BASIC
    },
    StandardCardEntry {
        canonical_name: "Zekrom",
        canonical_set: "30C",
        canonical_number: "56",
        element: Some(ElementType::Lightning),
        hp: 130,
        provenance: verified(
            "https://limitlesstcg.com/cards/30C/56",
            "Slash deals 50. Nitro Thunder hits for 80, rising to 160 when its user has Fire Energy.",
        ),
        ..BASIC
    },
    StandardCardEntry {
        canonical_name: "Deino",
        canonical_set: "SSP",
        canonical_number: "117",
        element: Some(ElementType::Darkness),
        hp: 70,
        provenance: verified(
            "https://limitlesstcg.com/cards/SSP/117",
            "Stomp Off mills one opposing card. Bite hits for 20.",
        ),
        ..BASIC
    },
    StandardCardEntry {
        canonical_name: "Zweilous",
        canonical_set: "SSP",
        canonical_number: "118",
        stage: Some(CreatureStage::Stage1),
        element: Some(ElementType::Darkness),
        hp: 100,
        provenance: verified(
            "https://limitlesstcg.com/cards/SSP/118",
            "Stomp Off mills two opposing cards. Darkness Fang hits for 60.",
        ),
        ..BASIC
    },
    StandardCardEntry {
        canonical_name: "Snover",
        canonical_set: "MEG",
        canonical_number: "35",
        element: Some(ElementType::Water),
        hp: 90,
        provenance: verified(
            "https://limitlesstcg.com/cards/MEG/35",
            "Beat hits for 10 with one Water. Icy Snow hits for 30 with two Water.",
        ),
        ..BASIC
    },
    StandardCardEntry {
        canonical_name: "Electrike",
        canonical_set: "PBL",
        canonical_number: "23",
        element: Some(ElementType::Lightning),
        hp: 70,
        categories: &[
            EffectCategory::DrawCards,
            EffectCategory::ActiveAttackDamage,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/PBL/23",
            "Collect draws one for a Lightning. Tackle hits for 30 with two Lightning.",
        ),
        ..BASIC
    },
];

pub const PRINTING_ALIASES: &[PrintingAlias] = &[];

pub fn author_card(entry: &StandardCardEntry) -> Option<Result<CardDraft, BuildError>> {
    use Element::{Colorless, Darkness, Fighting, Fire, Grass, Lightning, Metal, Water};
    const BASIC_LIGHTNING: CardFilter = CardFilter::BasicEnergyOfElement(Element::Lightning);
    let dragon_cost = EnergyCost::dual(Water, 1, Lightning, 1, 0);

    let build = || -> Result<Option<CardDraft>, BuildError> {
        Ok(Some(match (entry.canonical_set, entry.canonical_number) {
            ("JTG", "150") => CardDraft {
                stadium_ability: Some(ability(None, false, |b| {
                    b.precondition(Condition::HasZoneMatching {
                        seat: Actor,
                        zone: PickZone::Discard,
                        filter: BASIC_LIGHTNING,
                        min: 1,
                    });
                    pick(
                        b,
                        PickZone::Discard,
                        BASIC_LIGHTNING,
                        1,
                        2,
                        PickDest::ActorHand,
                        true,
                    );
                })?),
                ..CardDraft::default()
            },
            ("JTG", "52") => CardDraft {
                weakness: Some(Fighting),
                retreat: 2,
                attacks: vec![plain_attack(EnergyCost::single(Lightning, 1, 1), 30)?],
                ..CardDraft::default()
            },
            ("ASC", "150") => CardDraft {
                retreat: 2,
                attacks: vec![plain_attack(dragon_cost, 30)?],
                ..CardDraft::default()
            },
            ("ASC", "151") => CardDraft {
                retreat: 2,
                evolves_from: Some("Dratini"),
                ability: Some(ability(None, false, |b| {
                    b.precondition(Condition::HostHasEnergy(Colorless))
                        .precondition(Condition::DeckNonEmpty(Actor));
                    pick(
                        b,
                        PickZone::Deck,
                        CardFilter::EvolutionCreature,
                        0,
                        1,
                        PickDest::ActorHand,
                        true,
                    );
                    b.shuffle_deck(Actor);
                })?),
                attacks: vec![plain_attack(dragon_cost, 60)?],
                ..CardDraft::default()
            },
            ("30C", "56") => CardDraft {
                weakness: Some(Fighting),
                retreat: 2,
                attacks: vec![
                    plain_attack(EnergyCost::single(Lightning, 1, 1), 50)?,
                    attack(EnergyCost::single(Lightning, 1, 2), 80, |b| {
                        b.if_else(
                            Condition::HostHasEnergy(Fire),
                            |b| {
                                b.deal_active_damage(160);
                            },
                            |b| {
                                b.deal_active_damage(80);
                            },
                        );
                    })?,
                ],
                ..CardDraft::default()
            },
            ("SSP", number @ ("117" | "118")) => {
                let (retreat, base, mill, colorless, damage) = if number == "117" {
                    (1, None, 1, 1, 20)
                } else {
                    (2, Some("Deino"), 2, 2, 60)
                };
                CardDraft {
                    weakness: Some(Grass),
                    retreat,
                    evolves_from: base,
                    attacks: vec![
                        attack(EnergyCost::single(Darkness, 1, 0), 0, |b| {
                            b.discard_top_deck(Opponent, mill);
                        })?,
                        plain_attack(EnergyCost::single(Darkness, 1, colorless), damage)?,
                    ],
                    ..CardDraft::default()
                }
            }
            ("MEG", "35") => CardDraft {
                weakness: Some(Metal),
                retreat: 3,
                attacks: vec![
                    plain_attack(EnergyCost::single(Water, 1, 0), 10)?,
                    plain_attack(EnergyCost::single(Water, 2, 0), 30)?,
                ],
                ..CardDraft::default()
            },
            ("PBL", "23") => CardDraft {
                weakness: Some(Fighting),
                retreat: 1,
                attacks: vec![
                    attack(EnergyCost::single(Lightning, 1, 0), 0, |b| {
                        b.draw(Actor, 1);
                    })?,
                    plain_attack(EnergyCost::single(Lightning, 2, 0), 30)?,
                ],
                ..CardDraft::default()
            },
            _ => return Ok(None),
        }))
    };
    build().transpose()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        PrintingId, compile_standard_card_pool, resolve_printing, worlds_2026::card_def_id,
    };
    use prizeline_core::{
        Action, CardDefId, FormatConfig, MAX_BOARD_SLOTS, MatchSpec, MatchState, Phase, PlayerView,
        Seat, SettledBoardSlot, SettledMainSnapshot, Stage, active_slot,
    };

    type Card = (CardDefId, i32);
    const OPP: usize = active_slot(Seat::P1);

    fn printing(set: &str, number: &str) -> Card {
        (
            CardDefId(resolve_printing(&PrintingId::new(set, number)).unwrap() as u16),
            0,
        )
    }

    fn card(name: &str) -> Card {
        (card_def_id(name).unwrap(), 0)
    }

    #[derive(Default)]
    struct Setup<'a> {
        energy: &'a [Card],
        base: &'a [Card],
        bench_energy: &'a [Card],
        deck: [&'a [Card]; 2],
        discard: [&'a [Card]; 2],
        stadium: Option<Card>,
    }

    struct Game {
        spec: MatchSpec,
        state: MatchState,
    }

    impl Game {
        fn new(active: Card, setup: Setup<'_>) -> Self {
            let mut board = [SettledBoardSlot::default(); MAX_BOARD_SLOTS];
            board[0] = SettledBoardSlot {
                root: Some(active),
                attached_energy: setup.energy,
                under_evolutions: setup.base,
                turn_entered: 1,
                ..Default::default()
            };
            board[1].root = Some(card("Dratini"));
            board[1].attached_energy = setup.bench_energy;
            board[OPP].root = Some(card("Mega Kangaskhan ex"));
            let pool = compile_standard_card_pool().unwrap();
            let filler = card("Water Energy");
            let prizes = [filler; 6];
            let mut decks = [Vec::new(), Vec::new()];
            let mut lost = [Vec::new(), Vec::new()];
            for (seat, side) in board.chunks(OPP).enumerate() {
                let in_play = side.iter().flat_map(|s| {
                    s.root
                        .iter()
                        .chain(s.attached_energy)
                        .chain(s.under_evolutions)
                });
                decks[seat].extend(
                    in_play
                        .chain(&prizes)
                        .chain(setup.deck[seat])
                        .chain(setup.discard[seat])
                        .map(|c| c.0),
                );
                if seat == 0
                    && let Some((id, _)) = setup.stadium
                {
                    decks[seat].push(id);
                }
                lost[seat].resize(60 - decks[seat].len(), filler);
                decks[seat].resize(60, filler.0);
            }
            let spec = MatchSpec::with_programs(
                FormatConfig::STANDARD_2026_02,
                pool.card_defs,
                pool.programs,
                &decks[0],
                &decks[1],
            )
            .unwrap();
            let snapshot = SettledMainSnapshot {
                turn: 3,
                run_seed: 0,
                episode_id: 0,
                first_seat: Seat::P0,
                active_seat: Seat::P0,
                flags: [0; 2],
                ability_group_used: [0; 2],
                bench_limit: [5; 2],
                effects: &[],
                stadium: setup.stadium.map(|(id, ext)| (id, ext, Seat::P0)),
                stadium_partner: None,
                second_attack_only: false,
                board_slots: &board,
                hand: [&[]; 2],
                prizes: [&prizes; 2],
                lost: [&lost[0], &lost[1]],
                deck: setup.deck,
                discard: setup.discard,
            };
            let (state, _) = MatchState::from_settled_main_snapshot(&spec, &snapshot).unwrap();
            Self { spec, state }
        }

        fn act(&mut self, action: Action) {
            assert!(
                self.state
                    .player_view(&self.spec, self.state.active_seat())
                    .legal_actions
                    .contains(&action),
                "{action:?}"
            );
            self.state.apply_action(&self.spec, action).unwrap();
            self.state.verify_invariants().unwrap();
        }

        fn view(&self) -> PlayerView {
            self.state.player_view(&self.spec, Seat::P0)
        }
    }

    #[test]
    fn compiled_printings_preserve_sources_stats_evolution_and_costs() {
        use Element::{Darkness, Dragon, Fighting, Grass, Lightning, Metal, Water};
        let l = |n, c| EnergyCost::single(Lightning, n, c);
        let d = |n, c| EnergyCost::single(Darkness, n, c);
        let w = |n| EnergyCost::single(Water, n, 0);
        let wl = EnergyCost::dual(Water, 1, Lightning, 1, 0);
        let pool = compile_standard_card_pool().unwrap();
        assert_eq!(ENTRIES.len(), 9);
        for entry in ENTRIES {
            assert_eq!(entry.provenance.status, CardVerificationStatus::Verified);
            assert_eq!(
                entry.provenance.ruling.source,
                format!(
                    "https://limitlesstcg.com/cards/{}/{}",
                    entry.canonical_set, entry.canonical_number
                )
            );
            prizeline_dsl::verify_ruling_ref(&entry.provenance.ruling).unwrap();
        }
        let stadium = &pool.card_defs[printing("JTG", "150").0.0 as usize];
        assert_eq!(
            stadium.trainer_kind,
            Some(prizeline_core::TrainerKind::Stadium)
        );
        assert!(stadium.stadium_ability.is_some() && stadium.attacks == [None; 2]);

        for (set, num, name, element, hp, weakness, retreat, base, attacks) in [
            (
                "JTG",
                "52",
                "Iono's Tadbulb",
                Lightning,
                60,
                Some(Fighting),
                2,
                None,
                [Some((l(1, 1), 30)), None],
            ),
            (
                "ASC",
                "150",
                "Dratini",
                Dragon,
                80,
                None,
                2,
                None,
                [Some((wl, 30)), None],
            ),
            (
                "ASC",
                "151",
                "Dragonair",
                Dragon,
                100,
                None,
                2,
                Some("Dratini"),
                [Some((wl, 60)), None],
            ),
            (
                "30C",
                "56",
                "Zekrom",
                Lightning,
                130,
                Some(Fighting),
                2,
                None,
                [Some((l(1, 1), 50)), Some((l(1, 2), 80))],
            ),
            (
                "SSP",
                "117",
                "Deino",
                Darkness,
                70,
                Some(Grass),
                1,
                None,
                [Some((d(1, 0), 0)), Some((d(1, 1), 20))],
            ),
            (
                "SSP",
                "118",
                "Zweilous",
                Darkness,
                100,
                Some(Grass),
                2,
                Some("Deino"),
                [Some((d(1, 0), 0)), Some((d(1, 2), 60))],
            ),
            (
                "MEG",
                "35",
                "Snover",
                Water,
                90,
                Some(Metal),
                3,
                None,
                [Some((w(1), 10)), Some((w(2), 30))],
            ),
            (
                "PBL",
                "23",
                "Electrike",
                Lightning,
                70,
                Some(Fighting),
                1,
                None,
                [Some((l(1, 0), 0)), Some((l(2, 0), 30))],
            ),
        ] {
            let idx = printing(set, num).0.0 as usize;
            let def = &pool.card_defs[idx];
            assert_eq!(crate::all_standard_cards()[idx].canonical_name, name);
            assert_eq!(
                (
                    def.element,
                    def.hp,
                    def.weakness,
                    def.resistance,
                    def.retreat_cost
                ),
                (element, hp, weakness, None, retreat),
                "{name}"
            );
            assert_eq!(
                def.evolves_from_species,
                base.map(|s| pool.card_defs[card(s).0.0 as usize].species_id)
            );
            assert_eq!(
                def.stage,
                Some(if base.is_some() {
                    Stage::Stage1
                } else {
                    Stage::Basic
                })
            );
            assert_eq!(
                def.attacks.map(|a| a.map(|a| (a.cost, a.base_damage))),
                attacks,
                "{name}"
            );
            assert_eq!(
                def.trait_mask,
                if name == "Iono's Tadbulb" {
                    TRAIT_IONO
                } else {
                    0
                }
            );
            assert_eq!(def.prize_value, 1);
            assert!(!def.has_rule_box && !def.is_tera);
            assert_eq!(def.ability.is_some(), name == "Dragonair");
        }
        let old = &pool.card_defs[printing("MEG", "49").0.0 as usize];
        let new = &pool.card_defs[printing("PBL", "23").0.0 as usize];
        assert_ne!(old.id, new.id);
        assert_eq!(old.species_id, new.species_id);
    }

    #[test]
    fn attacks_resolve_against_a_neutral_defender() {
        let lightning = card("Lightning Energy");
        let water = card("Water Energy");
        let dark = card("Darkness Energy");
        let fire = card("Fire Energy");
        for (set, num, base, energy, attack_idx, damage) in [
            ("JTG", "52", None, vec![lightning, water], 0, 30),
            ("ASC", "150", None, vec![lightning, water], 0, 30),
            ("ASC", "151", Some("Dratini"), vec![lightning, water], 0, 60),
            ("30C", "56", None, vec![lightning, water], 0, 50),
            ("30C", "56", None, vec![lightning, water, water], 1, 80),
            ("30C", "56", None, vec![lightning, water, fire], 1, 160),
            ("SSP", "117", None, vec![dark, water], 1, 20),
            ("SSP", "118", Some("Deino"), vec![dark, water, water], 1, 60),
            ("MEG", "35", None, vec![water], 0, 10),
            ("MEG", "35", None, vec![water, water], 1, 30),
            ("PBL", "23", None, vec![lightning, lightning], 1, 30),
        ] {
            let mut game = Game::new(
                printing(set, num),
                Setup {
                    base: base.map(card).as_slice(),
                    energy: &energy,
                    deck: [&[], &[water]],
                    bench_energy: &[fire],
                    ..Setup::default()
                },
            );
            game.act(Action::Attack { attack_idx });
            assert_eq!(
                game.view().board[OPP].as_ref().unwrap().damage,
                damage,
                "{set}-{num} slot {attack_idx}"
            );
            assert_eq!(game.view().board[0].as_ref().unwrap().damage, 0);
        }
    }

    #[test]
    fn collect_draws_one_and_stomp_off_discards_only_the_available_opposing_top_cards() {
        let lightning = card("Lightning Energy");
        let dark = card("Darkness Energy");
        let cards = [card("Snover"), card("Dratini"), card("Zekrom"), dark];
        let mut game = Game::new(
            printing("PBL", "23"),
            Setup {
                energy: &[lightning],
                deck: [&cards, &cards],
                ..Setup::default()
            },
        );
        game.act(Action::Attack { attack_idx: 0 });
        assert_eq!(game.view().own_hand, [cards[0].0]);
        assert_eq!(game.view().own_deck_len, 3);

        for (name, base, mill) in [("Deino", None, 1), ("Zweilous", Some("Deino"), 2)] {
            for len in 0..=cards.len() {
                let mut game = Game::new(
                    card(name),
                    Setup {
                        base: base.map(card).as_slice(),
                        energy: &[dark],
                        deck: [&cards, &cards[..len]],
                        ..Setup::default()
                    },
                );
                game.act(Action::Attack { attack_idx: 0 });
                let mut expected: Vec<_> = cards[..len.min(mill)].iter().map(|c| c.0).collect();
                expected.sort();
                let mut actual = game.view().opp_discard;
                actual.sort();
                assert_eq!(actual, expected);
                assert_eq!(game.view().own_deck_len, 4);
                assert_eq!(game.view().board[OPP].as_ref().unwrap().damage, 0);
            }
        }
    }

    #[test]
    fn evolutionary_guidance_requires_an_energized_host_and_a_nonempty_deck() {
        let activate = Action::UseAbility { slot: 0 };
        let energy = [card("Water Energy")];
        let deck = [card("Zweilous"), card("Snover"), energy[0]];
        let base = [card("Dratini")];
        let setup = |energy, deck| Setup {
            base: &base,
            energy,
            deck: [deck, &[]],
            ..Setup::default()
        };
        for (host, pile) in [(&[][..], &deck[..]), (&energy, &[][..])] {
            let game = Game::new(
                card("Dragonair"),
                Setup {
                    bench_energy: &energy,
                    ..setup(host, pile)
                },
            );
            assert!(!game.view().legal_actions.contains(&activate));
        }
        for take in [true, false] {
            let mut game = Game::new(card("Dragonair"), setup(&energy, &deck));
            game.act(activate);
            let get = Action::ChooseCardDef { def_id: deck[0].0 };
            let legal = game.view().legal_actions;
            assert_eq!(legal.len(), 2);
            assert!(legal.contains(&Action::Done) && legal.contains(&get));
            game.act(if take { get } else { Action::Done });
            assert_eq!(game.state.phase(), Phase::AwaitChance);
            game.state.apply_chance(&game.spec, 0).unwrap();
            game.state.verify_invariants().unwrap();
            assert_eq!(game.view().own_hand.len(), usize::from(take));
            if take {
                assert_eq!(
                    game.state
                        .player_view(&game.spec, Seat::P1)
                        .opp_revealed_hand,
                    [deck[0].0]
                );
            }
            assert!(!game.view().legal_actions.contains(&activate));
        }
    }

    #[test]
    fn stadium_recovers_one_or_two_basic_lightning_for_either_player_once_per_turn() {
        let l = card("Lightning Energy");
        let w = card("Water Energy");
        let other = [w, card("Ignition Energy")];
        let discarded = [l, other[0], other[1], l, l];
        let activate = Action::USE_STADIUM_ABILITY;
        let get = Action::ChooseCardDef { def_id: l.0 };
        let make_game = |own| {
            Game::new(
                card("Dratini"),
                Setup {
                    stadium: Some(card("Levincia")),
                    discard: [own, &discarded],
                    deck: [&[w], &[w]],
                    ..Setup::default()
                },
            )
        };
        assert!(!make_game(&other).view().legal_actions.contains(&activate));
        let mut game = make_game(&discarded);
        for (seat, take) in [(Seat::P0, 1), (Seat::P1, 2)] {
            game.act(activate);
            assert_eq!(
                game.state.player_view(&game.spec, seat).legal_actions,
                [get]
            );
            game.act(get);
            game.act(if take == 1 { Action::Done } else { get });
            let view = game.state.player_view(&game.spec, seat);
            assert_eq!(view.own_hand.iter().filter(|&&c| c == l.0).count(), take);
            assert_eq!(view.own_discard.len(), 5 - take);
            assert!(!view.legal_actions.contains(&activate));
            game.act(Action::EndTurn);
        }
    }
}
