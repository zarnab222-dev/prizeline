//! Standard printings for Mega Rayquaza ex and N's Zoroark ex decks.

use crate::{
    CardProvenance, CardVerificationStatus, PrintingAlias, StandardCardEntry,
    author::{CardDraft, ability, attack, pick, prog, trigger},
    traits::{TRAIT_MEGA, TRAIT_N},
};
use prizeline_core::{
    BoardFilter, CardFilter, Condition, Element, EnergyCost, PassiveEffect, PickDest, PickZone,
    RelSeat::{Actor, Opponent},
    TriggerKind,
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

const RAYQUAZA: StandardCardEntry = StandardCardEntry {
    canonical_name: "Mega Rayquaza ex",
    canonical_set: "DLR",
    canonical_number: "84",
    supertype: CardSupertype::Creature,
    stage: Some(CreatureStage::Basic),
    trainer_kind: None,
    energy_kind: None,
    element: Some(ElementType::Colorless),
    hp: 280,
    prize_value: 3,
    trait_mask: TRAIT_MEGA,
    has_rule_box: true,
    is_tera: false,
    is_ace_spec: false,
    categories: &[
        Effect::ReactiveTrigger,
        Effect::TopDeckSplit,
        Effect::ActiveAttackDamage,
    ],
    provenance: verified(
        "https://limitlesstcg.com/cards/DLR/84",
        "Benching from hand offers a private four-card look. Attach at most one Basic Energy to the new arrival and randomize the remainder at deck bottom. Count Fire and Lightning Energy across the attacking side at 50 per unit. Same mechanics: https://limitlesstcg.com/cards/DLR/138 and https://limitlesstcg.com/cards/DLR/141.",
    ),
};

const LEFT: StandardCardEntry = StandardCardEntry {
    canonical_name: "Legendary Pyroduct",
    canonical_set: "DLR",
    canonical_number: "94",
    supertype: CardSupertype::Trainer,
    stage: None,
    trainer_kind: Some(TrainerKind::Stadium),
    energy_kind: None,
    element: None,
    hp: 0,
    prize_value: 1,
    trait_mask: 0,
    has_rule_box: false,
    is_tera: false,
    is_ace_spec: false,
    categories: &[Effect::PlayRestrictionLock],
    provenance: verified(
        "https://limitlesstcg.com/cards/DLR/94",
        "The left half pairs with DLR 95 in hand. The assembled Stadium suppresses Abilities on both players' Evolution creatures.",
    ),
};

pub const ENTRIES: &[StandardCardEntry] = &[
    RAYQUAZA,
    LEFT,
    StandardCardEntry {
        canonical_number: "95",
        provenance: verified(
            "https://limitlesstcg.com/cards/DLR/95",
            "The right half pairs with DLR 94. They occupy one Stadium position and leave play together.",
        ),
        ..LEFT
    },
    StandardCardEntry {
        canonical_name: "Blowtorch",
        canonical_set: "PFL",
        canonical_number: "86",
        trainer_kind: Some(TrainerKind::Item),
        categories: &[Effect::EnergyRemoval],
        provenance: verified(
            "https://limitlesstcg.com/cards/PFL/86",
            "Pay one Basic Fire Energy from hand. Remove one opposing attached Tool or Special Energy, or the current Stadium. Same mechanics: https://limitlesstcg.com/cards/PFL/117.",
        ),
        ..LEFT
    },
    StandardCardEntry {
        canonical_name: "N's Zoroark ex",
        canonical_set: "JTG",
        canonical_number: "98",
        supertype: CardSupertype::Creature,
        stage: Some(CreatureStage::Stage1),
        trainer_kind: None,
        energy_kind: None,
        element: Some(ElementType::Darkness),
        hp: 280,
        prize_value: 2,
        trait_mask: TRAIT_N,
        has_rule_box: true,
        is_tera: false,
        is_ace_spec: false,
        categories: &[Effect::DrawCards, Effect::ActiveAttackDamage],
        provenance: verified(
            "https://limitlesstcg.com/cards/JTG/98",
            "Each copy can pay one hand card for two draws once per turn. The two-Darkness attack executes a printed attack of a friendly Benched N's creature with Zoroark as attacker. Reprints: https://limitlesstcg.com/cards/JTG/175 https://limitlesstcg.com/cards/JTG/185 https://limitlesstcg.com/cards/JTG/189 https://limitlesstcg.com/cards/ASC/137 https://limitlesstcg.com/cards/ASC/286.",
        ),
    },
    StandardCardEntry {
        canonical_name: "Custom Vest",
        canonical_number: "91",
        trainer_kind: Some(TrainerKind::Tool),
        categories: &[Effect::ContinuousStatModifier],
        provenance: verified(
            "https://limitlesstcg.com/cards/DLR/91",
            "Subtract 60 after type adjustments when an opposing Mega hits a non-Mega wearer. Same mechanics: https://limitlesstcg.com/cards/DLR/127.",
        ),
        ..LEFT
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
    alias("DLR", "138", "DLR", "84"),
    alias("DLR", "141", "DLR", "84"),
    alias("PFL", "117", "PFL", "86"),
    alias("JTG", "175", "JTG", "98"),
    alias("JTG", "185", "JTG", "98"),
    alias("JTG", "189", "JTG", "98"),
    alias("ASC", "137", "JTG", "98"),
    alias("ASC", "286", "JTG", "98"),
    alias("DLR", "127", "DLR", "91"),
];

pub fn author_card(entry: &StandardCardEntry) -> Option<Result<CardDraft, BuildError>> {
    use Element::{Darkness, Fighting, Fire, Grass, Lightning};

    let build = || -> Result<Option<CardDraft>, BuildError> {
        let draft = match (entry.canonical_set, entry.canonical_number) {
            ("DLR", "84") => CardDraft {
                weakness: Some(Lightning),
                resistance: Some(Fighting),
                retreat: 2,
                trigger: Some(trigger(TriggerKind::OnBenchFromHand, true, None, |b| {
                    b.precondition(Condition::DeckNonEmpty(Actor))
                        .top_deck_pick_to(
                            4,
                            0,
                            1,
                            CardFilter::BasicEnergy,
                            TopDeckRest::ShuffleToBottom,
                            true,
                            PickDest::AttachToHost,
                        );
                })?),
                attacks: vec![attack(
                    EnergyCost::dual(Fire, 1, Lightning, 1, 1),
                    0,
                    |b| {
                        b.deal_scaled_damage(
                            0,
                            50,
                            DamageScale::OwnBoardEnergyOfTwoElements(Fire, Lightning),
                            false,
                        );
                    },
                )?],
                ..CardDraft::default()
            },
            ("DLR", "94" | "95") => CardDraft {
                is_combined_stadium: true,
                passive: PassiveEffect::LockAbilitiesByFilter {
                    filter: BoardFilter::Evolution,
                },
                ..CardDraft::default()
            },
            ("PFL", "86") => CardDraft {
                trainer: Some(prog(|b| {
                    let fire = CardFilter::BasicEnergyOfElement(Fire);
                    let tool = Condition::HasBoardMatching {
                        seat: Opponent,
                        filter: BoardFilter::HasTool,
                    };
                    let special = Condition::HasBoardMatching {
                        seat: Opponent,
                        filter: BoardFilter::HasAttachedEnergy { special_only: true },
                    };
                    let stadium = Condition::StadiumInPlay;
                    b.precondition(Condition::HasZoneMatching {
                        seat: Actor,
                        zone: PickZone::Hand,
                        filter: fire,
                        min: 1,
                    })
                    .any_preconditions([tool, special, stadium]);
                    pick(b, PickZone::Hand, fire, 1, 1, PickDest::ActorDiscard, false);
                    let remove_tool = b.declare_label();
                    let remove_energy = b.declare_label();
                    let remove_stadium = b.declare_label();
                    b.choose_mode_to_when(&[
                        (Some(tool), remove_tool),
                        (Some(special), remove_energy),
                        (Some(stadium), remove_stadium),
                    ])
                    .bind_label(remove_tool)
                    .discard_tools_range(Opponent, false, 1, 1)
                    .halt()
                    .bind_label(remove_energy)
                    .discard_opp_energy(true)
                    .halt()
                    .bind_label(remove_stadium)
                    .discard_stadium();
                })?),
                ..CardDraft::default()
            },
            ("JTG", "98") => CardDraft {
                evolves_from: Some("N's Zorua"),
                weakness: Some(Grass),
                retreat: 2,
                ability: Some(ability(None, false, |b| {
                    b.preconditions([
                        Condition::HasHandDiscardable(1),
                        Condition::DeckNonEmpty(Actor),
                    ]);
                    pick(
                        b,
                        PickZone::Hand,
                        CardFilter::Any,
                        1,
                        1,
                        PickDest::ActorDiscard,
                        false,
                    );
                    b.draw(Actor, 2);
                })?),
                attacks: vec![attack(EnergyCost::single(Darkness, 2, 0), 0, |b| {
                    b.copy_bench_attack(BoardFilter::BenchWithTrait(TRAIT_N));
                })?],
                ..CardDraft::default()
            },
            ("DLR", "91") => CardDraft {
                passive: PassiveEffect::DamageReductionFromTraitIfHostWithoutTrait {
                    attacker_trait: TRAIT_MEGA,
                    excluded_host_trait: TRAIT_MEGA,
                    amount: 60,
                },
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
        resolve_printing, worlds_2026::card_def_id,
    };
    use prizeline_core::{
        Action, CardDefId, FormatConfig, MAX_BOARD_SLOTS, MatchSpec, MatchState, PlayerView, Seat,
        SettledBoardSlot, SettledMainSnapshot, active_slot,
    };
    use prizeline_dsl::{verify_program, verify_ruling_ref};

    type Card = (CardDefId, i32);
    const THEM: usize = active_slot(Seat::P1);
    fn id(name: &str) -> CardDefId {
        card_def_id(name).unwrap()
    }
    fn printing(set: &str, number: &str) -> CardDefId {
        CardDefId(resolve_printing(&PrintingId::new(set, number)).unwrap() as u16)
    }
    fn card(name: &str) -> Card {
        (id(name), 0)
    }
    fn slot(name: &str) -> SettledBoardSlot<'static> {
        SettledBoardSlot {
            root: Some(card(name)),
            turn_entered: 1,
            ..Default::default()
        }
    }
    fn board(active: &str, opposing: &str) -> [SettledBoardSlot<'static>; MAX_BOARD_SLOTS] {
        let mut board = [SettledBoardSlot::default(); MAX_BOARD_SLOTS];
        board[0] = slot(active);
        board[THEM] = slot(opposing);
        board
    }

    struct Game {
        spec: MatchSpec,
        state: MatchState,
    }
    impl Game {
        // Specify the exact deck top-first. The unused filler belongs in discard so
        // one-card draws, exhausted decks and the top-four boundary are observable.
        fn new(
            board: &[SettledBoardSlot<'_>; MAX_BOARD_SLOTS],
            hand: &[Card],
            deck: &[Card],
        ) -> Self {
            let filler = card("Psychic Energy");
            let prizes = [filler; 6];
            let opposing_deck = [filler; 6];
            let decks = [deck, &opposing_deck[..]];
            let hands = [hand, &[]];
            let mut lists = [Vec::new(), Vec::new()];
            let mut discards = [Vec::new(), Vec::new()];
            for (seat, slots) in [&board[..THEM], &board[THEM..]].into_iter().enumerate() {
                let list = &mut lists[seat];
                for slot in slots {
                    list.extend(
                        slot.root
                            .iter()
                            .chain(slot.under_evolutions)
                            .chain(slot.attached_energy)
                            .chain(slot.attached_tools)
                            .map(|card| card.0),
                    );
                }
                list.extend(
                    decks[seat]
                        .iter()
                        .chain(hands[seat])
                        .chain(&prizes)
                        .map(|card| card.0),
                );
                discards[seat].resize(60 - list.len(), filler);
                list.resize(60, filler.0);
            }
            let pool = compile_standard_card_pool().unwrap();
            let spec = MatchSpec::with_programs(
                FormatConfig::STANDARD_2026_02,
                pool.card_defs,
                pool.programs,
                &lists[0],
                &lists[1],
            )
            .unwrap();
            let snap = SettledMainSnapshot {
                run_seed: 24,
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
                discard: [&discards[0], &discards[1]],
                lost: [&[]; 2],
                deck: decks,
                prizes: [&prizes; 2],
            };
            let (state, _) = MatchState::from_settled_main_snapshot(&spec, &snap).unwrap();
            Self { spec, state }
        }
        fn view(&self) -> PlayerView {
            self.state.player_view(&self.spec, Seat::P0)
        }
        fn act(&mut self, action: Action) {
            self.state
                .apply_action(&self.spec, action)
                .unwrap_or_else(|e| panic!("{action:?}: {e:?}"));
            self.state.verify_invariants().unwrap();
        }
        fn legal(&self, action: Action) -> bool {
            self.state.legal_actions(&self.spec).contains(&action)
        }
        fn chance(&mut self) {
            self.state.apply_chance(&self.spec, 0).unwrap();
            self.state.verify_invariants().unwrap();
        }
    }

    #[test]
    fn verified_pool_renders_and_resolves_printings_with_correct_species_and_stats() {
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
            let idx = printing(entry.canonical_set, entry.canonical_number).0 as usize;
            let def = &pool.card_defs[idx];
            let rendering = &pool.card_text[idx];
            assert!(!rendering.is_empty());
            assert!(!rendering.contains(entry.canonical_name));
            for pid in def
                .attacks
                .iter()
                .flatten()
                .filter_map(|a| a.program)
                .chain(def.ability.and_then(|a| a.program))
                .chain(def.trigger.map(|t| t.program))
                .chain(def.trainer_program)
            {
                verify_program(&pool.programs[pid.0 as usize]).unwrap();
            }
        }
        for alias in PRINTING_ALIASES {
            assert_eq!(
                printing(alias.set, alias.number),
                printing(alias.canonical_set, alias.canonical_number)
            );
        }
        let def = |name| &pool.card_defs[id(name).0 as usize];
        let ray = def("Mega Rayquaza ex");
        assert_eq!(
            (
                ray.element,
                ray.hp,
                ray.retreat_cost,
                ray.prize_value,
                ray.trait_mask
            ),
            (Element::Colorless, 280, 2, 3, TRAIT_MEGA)
        );
        assert_eq!(
            (ray.weakness, ray.resistance),
            (Some(Element::Lightning), Some(Element::Fighting))
        );
        assert!(ray.has_rule_box && ray.is_basic_creature());
        assert_eq!(
            ray.attacks[0].unwrap().cost,
            EnergyCost::dual(Element::Fire, 1, Element::Lightning, 1, 1)
        );
        let z = def("N's Zoroark ex");
        assert_eq!(z.evolves_from_species, Some(def("N's Zorua").species_id));
        assert_eq!(
            (z.element, z.hp, z.retreat_cost, z.prize_value, z.trait_mask),
            (Element::Darkness, 280, 2, 2, TRAIT_N)
        );
        assert_eq!((z.weakness, z.resistance), (Some(Element::Grass), None));
        assert_eq!(
            z.attacks[0].unwrap().cost,
            EnergyCost::single(Element::Darkness, 2, 0)
        );
        assert!(z.has_rule_box);
        let left = printing("DLR", "94");
        let right = printing("DLR", "95");
        assert_ne!(left, right);
        assert_eq!(
            pool.card_defs[left.0 as usize].species_id,
            pool.card_defs[right.0 as usize].species_id
        );
        assert_eq!(
            parse_and_validate_standard_deck(
                "1 Mega Rayquaza ex DLR 84\n2 Legendary Pyroduct DLR 94\n3 Legendary Pyroduct DLR 95\n54 Fire Energy MEE 2"
            ),
            Err(DecklistError::TooManyCopies {
                card_name: "Legendary Pyroduct".into(),
                count: 5
            })
        );
    }

    #[test]
    fn roar_only_sees_four_cards_and_attaches_to_the_new_arrival() {
        let b = board("Toxel", "N's Zorua");
        let deck = [
            "Fire Energy",
            "Ignition Energy",
            "Blowtorch",
            "Darkness Energy",
            "Lightning Energy",
        ]
        .map(card);
        let hand = [card("Mega Rayquaza ex")];
        let mut game = Game::new(&b, &hand, &deck);
        let bench = Action::PlayBasicToBench { def_id: hand[0].0 };
        game.act(bench);
        game.act(Action::ChooseCount { count: 0 });
        assert_eq!(game.view().own_deck_len, 5);
        assert!(
            game.view().board[1]
                .as_ref()
                .unwrap()
                .attached_energy
                .is_empty()
        );
        let mut game = Game::new(&b, &hand, &deck);
        game.act(bench);
        game.act(Action::ChooseCount { count: 1 });
        assert_eq!(game.view().own_revealed.len(), 4);
        assert!(game.legal(Action::Done));
        let pick = |name| Action::ChooseCardDef { def_id: id(name) };
        assert!(game.legal(pick("Darkness Energy")));
        assert!(!game.legal(pick("Ignition Energy")));
        assert!(!game.legal(pick("Lightning Energy")));
        game.act(pick("Fire Energy"));
        game.chance();
        assert_eq!(
            game.view().board[1].as_ref().unwrap().attached_energy,
            [id("Fire Energy")]
        );
        assert_eq!(game.view().own_deck_len, 4);
        game.act(Action::EndTurn);
        game.act(Action::EndTurn);
        assert!(game.view().own_hand.contains(&id("Lightning Energy")));
    }

    #[test]
    fn storm_emerald_counts_only_friendly_fire_and_lightning_and_checks_vest_host() {
        let energy = ["Fire Energy", "Lightning Energy", "Darkness Energy"].map(card);
        let bench_energy = [card("Fire Energy")];
        let vest = [card("Custom Vest")];
        for (defender, wears_vest, expected) in [
            ("N's Zoroark ex", false, 150),
            ("N's Zoroark ex", true, 90),
            ("Mega Rayquaza ex", true, 150),
        ] {
            let zorua = [card("N's Zorua")];
            let mut b = board("Mega Rayquaza ex", defender);
            if defender == "N's Zoroark ex" {
                b[THEM].under_evolutions = &zorua;
            }
            b[0].attached_energy = &energy;
            b[1] = slot("Toxel");
            b[1].attached_energy = &bench_energy;
            b[THEM].attached_energy = &bench_energy;
            if wears_vest {
                b[THEM].attached_tools = &vest;
            }
            let mut game = Game::new(&b, &[], &[]);
            game.act(Action::Attack { attack_idx: 0 });
            assert_eq!(game.view().board[THEM].as_ref().unwrap().damage, expected);
        }
    }

    #[test]
    fn vest_reduces_mega_attack_damage_after_weakness() {
        let mut b = board("Mega Sharpedo ex", "Dhelmise");
        let carvanha = [card("Carvanha")];
        let energy = [card("Darkness Energy")];
        let tool = [card("Custom Vest")];
        b[0].under_evolutions = &carvanha;
        b[0].attached_energy = &energy;
        b[THEM].attached_tools = &tool;
        let mut game = Game::new(&b, &[], &[]);
        game.act(Action::Attack { attack_idx: 0 });
        assert_eq!(game.view().board[THEM].as_ref().unwrap().damage, 80);
    }

    #[test]
    fn trade_needs_a_discard_and_a_draw_and_tracks_each_copy_separately() {
        let mut b = board("N's Zoroark ex", "Toxel");
        b[1] = slot("N's Zoroark ex");
        let zorua = [card("N's Zorua")];
        b[0].under_evolutions = &zorua;
        b[1].under_evolutions = &zorua;
        let top = ["Fire Energy", "Darkness Energy", "Lightning Energy"].map(card);
        let hand = [card("Blowtorch")];
        let use_trade = Action::UseAbility { slot: 0 };
        assert!(!Game::new(&b, &[], &top).legal(use_trade));
        assert!(!Game::new(&b, &hand, &[]).legal(use_trade));
        let mut game = Game::new(&b, &hand, &top);
        game.act(use_trade);
        assert!(!game.legal(Action::Done));
        game.act(Action::ChooseCardDef { def_id: hand[0].0 });
        assert!(game.view().own_discard.contains(&hand[0].0));
        assert_eq!(game.view().own_hand.len(), 2);
        assert!(!game.legal(use_trade));
        game.act(Action::UseAbility { slot: 1 });
        game.act(Action::ChooseCardDef {
            def_id: id("Fire Energy"),
        });
        assert_eq!(game.view().own_deck_len, 0);
        assert_eq!(game.view().own_hand.len(), 2);
    }

    #[test]
    fn night_joker_uses_the_attackers_counters_and_type_and_only_friendly_n_bench() {
        let mut b = board("N's Zoroark ex", "Dhelmise");
        let zorua = [card("N's Zorua")];
        b[0].under_evolutions = &zorua;
        let dark = [card("Darkness Energy"); 2];
        let vest = [card("Custom Vest")];
        b[0].attached_energy = &dark;
        b[0].damage = 30;
        b[1] = slot("N's Reshiram");
        b[1].damage = 10;
        b[2] = slot("Toxel");
        b[THEM].attached_tools = &vest;
        b[THEM + 1] = slot("N's Reshiram");
        let mut game = Game::new(&b, &[], &[]);
        game.act(Action::Attack { attack_idx: 0 });
        assert_eq!(game.view().legal_actions, [Action::ChooseSlot { slot: 1 }]);
        game.act(Action::ChooseSlot { slot: 1 });
        game.act(Action::ChooseCount { count: 0 });
        // 3 counters on Zoroark x 20, doubled by Dhelmise's Darkness weakness.
        assert_eq!(game.view().board[THEM].as_ref().unwrap().damage, 120);
    }

    #[test]
    fn pyroduct_needs_different_halves_and_blowtorch_discards_both_to_restore_trade() {
        let mut b = board("N's Zoroark ex", "Mega Kangaskhan ex");
        let zorua = [card("N's Zorua")];
        b[0].under_evolutions = &zorua;
        b[THEM + 1] = slot("N's Zoroark ex");
        b[THEM + 1].under_evolutions = &zorua;
        let left = (printing("DLR", "94"), 0);
        let right = (printing("DLR", "95"), 0);
        let play_left = Action::PlayTrainer { def_id: left.0 };
        let play_right = Action::PlayTrainer { def_id: right.0 };
        let top = [card("Darkness Energy"); 2];
        for hand in [[left, left], [right, right]] {
            let g = Game::new(&b, &hand, &top);
            assert!(!g.legal(play_left) && !g.legal(play_right));
        }
        let hand = [
            right,
            left,
            card("Blowtorch"),
            card("Fire Energy"),
            card("Toxel"),
        ];
        let mut g = Game::new(&b, &hand, &top);
        assert!(!g.legal(play_right));
        assert!(g.legal(Action::UseAbility { slot: 0 }));
        g.act(play_left);
        assert_eq!(g.view().stadium, Some((left.0, Seat::P0)));
        assert_eq!(g.view().stadium_partner, Some(right.0));
        assert!(!g.legal(Action::UseAbility { slot: 0 }));
        g.act(Action::EndTurn);
        assert!(g.legal(Action::UseAbility { slot: THEM as u8 }));
        assert!(!g.legal(Action::UseAbility {
            slot: (THEM + 1) as u8
        }));
        g.act(Action::EndTurn);
        g.act(Action::PlayTrainer {
            def_id: id("Blowtorch"),
        });
        g.act(Action::ChooseCardDef {
            def_id: id("Fire Energy"),
        });
        assert!(g.view().stadium.is_none() && g.view().stadium_partner.is_none());
        assert!(g.view().own_discard.contains(&left.0) && g.view().own_discard.contains(&right.0));
        assert!(g.legal(Action::UseAbility { slot: 0 }));
    }

    #[test]
    fn blowtorch_requires_fire_and_an_opposing_target_and_removes_exactly_one_attachment() {
        let mut b = board("Toxel", "Toxel");
        let tool = [card("Custom Vest")];
        let energy = [card("Fire Energy"), card("Ignition Energy")];
        b[0].attached_tools = &tool;
        b[THEM].attached_energy = &energy[..1];
        let hand = [
            card("Blowtorch"),
            card("Fire Energy"),
            card("Darkness Energy"),
        ];
        let play = Action::PlayTrainer { def_id: hand[0].0 };
        assert!(!Game::new(&b, &hand, &[]).legal(play));
        b[THEM + 1] = slot("N's Zorua");
        b[THEM + 1].attached_tools = &tool;
        b[THEM].attached_energy = &energy;
        assert!(!Game::new(&b, &[hand[0], hand[2]], &[]).legal(play));
        for mode in [0, 1] {
            let mut game = Game::new(&b, &hand, &[]);
            game.act(play);
            assert_eq!(
                game.view().legal_actions,
                [Action::ChooseCardDef {
                    def_id: id("Fire Energy")
                }]
            );
            game.act(Action::ChooseCardDef {
                def_id: id("Fire Energy"),
            });
            assert_eq!(
                game.view().legal_actions,
                [
                    Action::ChooseCount { count: 0 },
                    Action::ChooseCount { count: 1 }
                ]
            );
            game.act(Action::ChooseCount { count: mode });
            let target = if mode == 0 { THEM + 1 } else { THEM };
            assert_eq!(
                game.view().legal_actions,
                [Action::ChooseSlot { slot: target as u8 }]
            );
            game.act(Action::ChooseSlot { slot: target as u8 });
            let v = game.view();
            assert!(
                v.opp_discard
                    .contains(&if mode == 0 { tool[0].0 } else { energy[1].0 })
            );
            assert_eq!(
                v.board[THEM].as_ref().unwrap().attached_energy.len(),
                if mode == 0 { 2 } else { 1 }
            );
            assert_eq!(
                v.board[THEM + 1].as_ref().unwrap().attached_tools.len(),
                usize::from(mode != 0)
            );
            assert_eq!(v.board[0].as_ref().unwrap().attached_tools, [tool[0].0]);
        }
    }
}
