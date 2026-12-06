//! Standard printings for Mega Rayquaza ex and N's Zoroark ex decks.

use crate::{
    CardProvenance, CardVerificationStatus, PrintingAlias, StandardCardEntry,
    author::{CardDraft, ability, attack, pick, plain_attack, prog, trigger},
    traits::{TRAIT_ANCIENT, TRAIT_HIDE_N_SNEAK, TRAIT_MEGA, TRAIT_N},
};
use prizeline_core::{
    BoardFilter, COND_POISONED, CardFilter, Condition, Element, EnergyCost, PassiveEffect,
    PickDest, PickZone,
    RelSeat::{Actor, Opponent},
    TriggerKind,
    bytecode::{DamageScale, HostLockKind, TopDeckRest},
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

const PECHARUNT: StandardCardEntry = StandardCardEntry {
    canonical_name: "Pecharunt",
    canonical_set: "SVP",
    canonical_number: "149",
    supertype: CardSupertype::Creature,
    stage: Some(CreatureStage::Basic),
    trainer_kind: None,
    energy_kind: None,
    element: Some(ElementType::Darkness),
    hp: 80,
    prize_value: 1,
    trait_mask: 0,
    has_rule_box: false,
    is_tera: false,
    is_ace_spec: false,
    categories: &[
        Effect::ActiveAttackDamage,
        Effect::ApplySpecialCondition,
        Effect::PlaceDamageCounters,
        Effect::PlayRestrictionLock,
    ],
    provenance: verified(
        "https://limitlesstcg.com/cards/SVP/149",
        "While Active, increases the opposing Poison checkup by five counters. Its attack hits for 10, inflicts Poison and bars the defender from retreating on the following turn.",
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
    PECHARUNT,
    StandardCardEntry {
        canonical_name: "Toxtricity",
        canonical_set: "PFL",
        canonical_number: "68",
        stage: Some(CreatureStage::Stage1),
        hp: 140,
        categories: &[
            Effect::DeckSearchAndShuffle,
            Effect::PlaceDamageCounters,
            Effect::ActiveAttackDamage,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/PFL/68",
            "Once per turn per copy, search for a Basic Darkness Energy for a friendly Darkness bench occupant. Shuffle, then give the recipient two counters if an attachment succeeded. Its attack hits for 100.",
        ),
        ..PECHARUNT
    },
    StandardCardEntry {
        canonical_name: "N's Purrloin",
        canonical_set: "JTG",
        canonical_number: "96",
        hp: 70,
        trait_mask: TRAIT_N,
        categories: &[
            Effect::ActiveAttackDamage,
            Effect::OpponentHandRevealDiscard,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/JTG/96",
            "After dealing 30, reveal the opposing hand. The attacking player selects one card to place beneath the opponent's deck.",
        ),
        ..PECHARUNT
    },
    StandardCardEntry {
        canonical_name: "Brute Bonnet",
        canonical_set: "TWM",
        canonical_number: "118",
        hp: 120,
        trait_mask: TRAIT_ANCIENT,
        categories: &[Effect::ApplySpecialCondition, Effect::ActiveAttackDamage],
        provenance: verified(
            "https://limitlesstcg.com/cards/TWM/118",
            "The first attack inflicts Poison. The second starts at 50 and gains another 50 per existing counter on the defender.",
        ),
        ..PECHARUNT
    },
    StandardCardEntry {
        canonical_name: "Chi-Yu",
        canonical_set: "PBL",
        canonical_number: "59",
        hp: 90,
        categories: &[Effect::ActiveAttackDamage],
        provenance: verified(
            "https://limitlesstcg.com/cards/PBL/59",
            "Deal 20 below two counters on the attacker and 110 from two counters onward. Omit the Weakness adjustment and retain Resistance.",
        ),
        ..PECHARUNT
    },
    StandardCardEntry {
        canonical_name: "Spiritomb",
        canonical_set: "PBL",
        canonical_number: "35",
        element: Some(ElementType::Psychic),
        hp: 60,
        categories: &[Effect::PlaceDamageCounters],
        provenance: verified(
            "https://limitlesstcg.com/cards/PBL/35",
            "With at least thirteen Hide 'n' Sneak creatures in its owner's discard, select two distinct opposing creatures, or the sole target available. Bring each target's counter total to four times its previous value.",
        ),
        ..PECHARUNT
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
            ("PFL", "68") => CardDraft {
                evolves_from: Some("Toxel"),
                weakness: Some(Fighting),
                retreat: 2,
                ability: Some(ability(None, false, |b| {
                    let bench = BoardFilter::BenchOfElement(Darkness);
                    b.preconditions([
                        Condition::DeckNonEmpty(Actor),
                        Condition::HasBoardMatching {
                            seat: Actor,
                            filter: bench,
                        },
                    ]);
                    pick(
                        b,
                        PickZone::Deck,
                        CardFilter::BasicEnergyOfElement(Darkness),
                        0,
                        1,
                        PickDest::AttachToMatchingActorSlots(bench),
                        true,
                    );
                    b.shuffle_deck(Actor).place_counters_on_selected_slot(2);
                })?),
                attacks: vec![plain_attack(EnergyCost::single(Darkness, 2, 1), 100)?],
                ..CardDraft::default()
            },
            ("JTG", "96") => CardDraft {
                weakness: Some(Grass),
                retreat: 1,
                attacks: vec![attack(EnergyCost::single(Darkness, 1, 1), 30, |b| {
                    b.deal_active_damage(30).with_revealed_opp_hand(|b| {
                        b.pick_from_zone(
                            Opponent,
                            PickZone::Hand,
                            CardFilter::Any,
                            1,
                            1,
                            false,
                            PickDest::ZoneOwnerDeckBottom,
                            false,
                        );
                    });
                })?],
                ..CardDraft::default()
            },
            ("TWM", "118") => CardDraft {
                weakness: Some(Grass),
                retreat: 3,
                attacks: vec![
                    attack(EnergyCost::single(Darkness, 1, 0), 0, |b| {
                        b.apply_condition(Opponent, COND_POISONED);
                    })?,
                    attack(EnergyCost::single(Darkness, 3, 0), 50, |b| {
                        b.deal_scaled_damage(50, 50, DamageScale::OppActiveDamageCounters, false);
                    })?,
                ],
                ..CardDraft::default()
            },
            ("SVP", "149") => CardDraft {
                weakness: Some(Fighting),
                retreat: 1,
                passive: PassiveEffect::ExtraPoisonCheckupWhileActive { counters: 5 },
                attacks: vec![attack(EnergyCost::single(Darkness, 1, 1), 10, |b| {
                    b.deal_active_damage(10)
                        .apply_condition(Opponent, COND_POISONED)
                        .apply_host_lock(HostLockKind::CantRetreatOppActive, 2);
                })?],
                ..CardDraft::default()
            },
            ("PBL", "59") => CardDraft {
                weakness: Some(Grass),
                retreat: 1,
                attacks: vec![attack(EnergyCost::single(Darkness, 1, 0), 20, |b| {
                    b.if_else(
                        Condition::HostDamageCountersAtLeast(2),
                        |b| {
                            b.deal_active_damage_opts(110, false, true, false);
                        },
                        |b| {
                            b.deal_active_damage_opts(20, false, true, false);
                        },
                    );
                })?],
                ..CardDraft::default()
            },
            ("PBL", "35") => CardDraft {
                weakness: Some(Darkness),
                resistance: Some(Fighting),
                retreat: 1,
                attacks: vec![attack(
                    EnergyCost::single(Element::Psychic, 1, 0),
                    0,
                    |b| {
                        b.when(
                            Condition::HasZoneMatching {
                                seat: Actor,
                                zone: PickZone::Discard,
                                filter: CardFilter::CreatureWithTrait(TRAIT_HIDE_N_SNEAK),
                                min: 13,
                            },
                            |b| {
                                b.multiply_opp_counters_with_min(2, 2, 4);
                            },
                        );
                    },
                )?],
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
            Self::with_zones(board, [hand, &[]], deck, &[])
        }
        fn with_zones(
            board: &[SettledBoardSlot<'_>; MAX_BOARD_SLOTS],
            hands: [&[Card]; 2],
            deck: &[Card],
            own_discard: &[Card],
        ) -> Self {
            let filler = card("Psychic Energy");
            let prizes = [filler; 6];
            let opposing_deck = [filler; 6];
            let decks = [deck, &opposing_deck[..]];
            let mut lists = [Vec::new(), Vec::new()];
            let mut discards = [own_discard.to_vec(), Vec::new()];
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
                list.extend(discards[seat].iter().map(|card| card.0));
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
    fn sinister_surge_selects_energy_before_host_and_counts_only_successful_attachments() {
        let mut b = board("Toxtricity", "Mega Rayquaza ex");
        let toxin_base = [card("Toxel")];
        b[0].under_evolutions = &toxin_base;
        b[1] = slot("N's Reshiram");
        let deck = ["Darkness Energy", "Fire Energy", "Ignition Energy"].map(card);
        let surge = Action::UseAbility { slot: 0 };
        assert!(!Game::new(&b, &[], &deck).legal(surge));
        b[2] = slot("Toxel");
        b[3] = slot("Toxtricity");
        b[3].under_evolutions = &toxin_base;
        assert!(!Game::new(&b, &[], &[]).legal(surge));
        let mut g = Game::new(&b, &[], &deck);
        assert_eq!(
            g.spec.def(id("Toxtricity")).evolves_from_species,
            Some(g.spec.def(id("Toxel")).species_id)
        );
        g.act(surge);
        let pick_dark = Action::ChooseCardDef { def_id: deck[0].0 };
        assert!(g.legal(pick_dark) && g.legal(Action::Done));
        for other in &deck[1..] {
            assert!(!g.legal(Action::ChooseCardDef { def_id: other.0 }));
        }
        g.act(pick_dark);
        assert_eq!(
            g.view().legal_actions,
            [
                Action::ChooseSlot { slot: 2 },
                Action::ChooseSlot { slot: 3 }
            ]
        );
        g.act(Action::ChooseSlot { slot: 2 });
        assert_eq!(g.view().board[2].as_ref().unwrap().damage, 0);
        g.chance();
        let view = g.view();
        let recipient = view.board[2].as_ref().unwrap();
        assert_eq!(recipient.attached_energy, [deck[0].0]);
        assert_eq!(recipient.damage, 20);
        assert!(!g.legal(surge));
        g.act(Action::UseAbility { slot: 3 });
        assert_eq!(g.view().legal_actions, [Action::Done]);
        g.act(Action::Done);
        g.chance();
        assert_eq!(g.view().own_deck_len, 2);
        assert_eq!(g.view().board[2].as_ref().unwrap().damage, 20);
        assert_eq!(g.view().board[3].as_ref().unwrap().damage, 0);
        let energy = [
            card("Darkness Energy"),
            card("Darkness Energy"),
            card("Fire Energy"),
        ];
        b[0].attached_energy = &energy;
        let mut g = Game::new(&b, &[], &[]);
        g.act(Action::Attack { attack_idx: 0 });
        assert_eq!(g.view().board[THEM].as_ref().unwrap().damage, 100);
    }

    #[test]
    fn thieving_swipe_requires_one_revealed_card_and_preserves_its_known_bottom_position() {
        let mut b = board("N's Purrloin", "Mega Rayquaza ex");
        let energy = ["Darkness Energy", "Fire Energy"].map(card);
        b[0].attached_energy = &energy;
        let opp_hand = ["Blowtorch", "Custom Vest"].map(card);
        let mut g = Game::with_zones(&b, [&[], &opp_hand], &[], &[]);
        g.act(Action::Attack { attack_idx: 0 });
        let mut revealed = opp_hand.map(|c| c.0);
        revealed.sort();
        assert_eq!(g.view().opp_revealed_hand, revealed);
        assert!(!g.legal(Action::Done));
        g.act(Action::ChooseCardDef {
            def_id: opp_hand[0].0,
        });
        let v = g.view();
        assert_eq!(v.board[THEM].as_ref().unwrap().damage, 30);
        // The defender has since drawn one card to begin their turn.
        assert_eq!(v.opp_hand_len, 2);
        assert_eq!(
            v.opp_deck_known_bottom_groups,
            [(5, 1, vec![opp_hand[0].0])]
        );
        assert!(!v.opp_discard.contains(&opp_hand[0].0));
        let mut g = Game::new(&b, &[], &[]);
        g.act(Action::Attack { attack_idx: 0 });
        assert_eq!(g.view().opp_deck_len, 5);
        assert_eq!(g.view().board[THEM].as_ref().unwrap().damage, 30);
    }

    #[test]
    fn brute_bonnet_poisons_or_scales_from_the_defenders_existing_counters() {
        let mut b = board("Brute Bonnet", "Mega Rayquaza ex");
        let energy = [card("Darkness Energy"); 3];
        b[0].attached_energy = &energy[..1];
        b[0].damage = 30;
        let mut g = Game::new(&b, &[], &[]);
        assert!(!g.legal(Action::Attack { attack_idx: 1 }));
        g.act(Action::Attack { attack_idx: 0 });
        let v = g.view();
        let defender = v.board[THEM].as_ref().unwrap();
        assert_eq!(
            (defender.damage, defender.special_conditions),
            (10, COND_POISONED)
        );
        b[0].attached_energy = &energy;
        for (prior, total) in [(0, 50), (20, 170)] {
            b[THEM].damage = prior;
            let mut g = Game::new(&b, &[], &[]);
            g.act(Action::Attack { attack_idx: 1 });
            assert_eq!(g.view().board[THEM].as_ref().unwrap().damage, total);
        }
    }

    #[test]
    fn pecharunt_increases_only_opposing_poison_while_active_and_locks_one_turn_of_retreat() {
        let mut b = board("Pecharunt", "Mega Rayquaza ex");
        let energy = ["Darkness Energy", "Psychic Energy"].map(card);
        b[0].attached_energy = &energy;
        b[0].special_conditions = COND_POISONED;
        b[THEM].attached_energy = &energy;
        b[THEM + 1] = slot("Toxel");
        let retreat = Action::Retreat {
            bench_slot: (THEM + 1) as u8,
        };
        let mut g = Game::new(&b, &[], &energy);
        g.act(Action::Attack { attack_idx: 0 });
        let v = g.view();
        assert_eq!(v.board[0].as_ref().unwrap().damage, 10);
        let defender = v.board[THEM].as_ref().unwrap();
        assert_eq!(
            (defender.damage, defender.special_conditions),
            (70, COND_POISONED)
        );
        assert!(!g.legal(retreat));
        g.act(Action::EndTurn);
        g.act(Action::EndTurn);
        assert!(g.legal(retreat));
        b[1] = slot("Pecharunt");
        b[0] = slot("Brute Bonnet");
        b[THEM].special_conditions = COND_POISONED;
        let mut g = Game::new(&b, &[], &energy);
        g.act(Action::EndTurn);
        assert_eq!(g.view().board[THEM].as_ref().unwrap().damage, 10);
        assert!(g.legal(retreat));
    }

    #[test]
    fn chi_yu_shares_species_and_ignores_weakness_on_both_sides_of_its_threshold() {
        let mut b = board("Chi-Yu", "Dhelmise");
        let chi_yu = printing("PBL", "59");
        b[0].root = Some((chi_yu, 0));
        let energy = [card("Darkness Energy")];
        b[0].attached_energy = &energy;
        for (prior, expected) in [(0, 20), (10, 20), (20, 110), (30, 110)] {
            b[0].damage = prior;
            let mut g = Game::new(&b, &[], &[]);
            assert_eq!(
                g.spec.def(chi_yu).species_id,
                g.spec.def(printing("TWM", "39")).species_id
            );
            assert_eq!(g.spec.def(id("Dhelmise")).weakness, Some(Element::Darkness));
            g.act(Action::Attack { attack_idx: 0 });
            assert_eq!(g.view().board[THEM].as_ref().unwrap().damage, expected);
        }
        let mut g = Game::new(&b, &[], &[]);
        // Synthetic defender isolates Resistance, which the printed attack retains.
        g.spec.card_defs[id("Dhelmise").0 as usize].resistance = Some(Element::Darkness);
        g.act(Action::Attack { attack_idx: 0 });
        assert_eq!(g.view().board[THEM].as_ref().unwrap().damage, 80);
    }

    #[test]
    fn spiritomb_checks_the_discard_threshold_and_requires_distinct_targets() {
        let mut b = board("Spiritomb", "Mega Rayquaza ex");
        let energy = [card("Psychic Energy")];
        b[0].attached_energy = &energy;
        b[THEM].damage = 30;
        b[THEM + 1] = slot("Brute Bonnet");
        b[THEM + 1].damage = 20;
        b[THEM + 2] = slot("Toxel");
        let discard: Vec<_> = ["Shuppet", "Poltchageist", "Banette", "Sinistcha"]
            .into_iter()
            .cycle()
            .take(13)
            .map(card)
            .collect();
        let mut g = Game::with_zones(&b, [&[], &[]], &[], &discard[..12]);
        g.act(Action::Attack { attack_idx: 0 });
        assert_eq!(g.view().board[THEM].as_ref().unwrap().damage, 30);
        assert_eq!(g.view().opp_deck_len, 5);
        let mut g = Game::with_zones(&b, [&[], &[]], &[], &discard);
        g.act(Action::Attack { attack_idx: 0 });
        let active = Action::ChooseSlot { slot: THEM as u8 };
        assert!(!g.legal(Action::Done));
        g.act(active);
        assert!(!g.legal(active) && !g.legal(Action::Done));
        g.act(Action::ChooseSlot {
            slot: (THEM + 1) as u8,
        });
        let v = g.view();
        assert_eq!(v.board[THEM].as_ref().unwrap().damage, 120);
        assert_eq!(v.board[THEM + 1].as_ref().unwrap().damage, 80);
        assert_eq!(v.board[THEM + 2].as_ref().unwrap().damage, 0);
        b[THEM + 1] = SettledBoardSlot::default();
        b[THEM + 2] = SettledBoardSlot::default();
        let mut g = Game::with_zones(&b, [&[], &[]], &[], &discard);
        g.act(Action::Attack { attack_idx: 0 });
        g.act(active);
        assert_eq!(g.view().board[THEM].as_ref().unwrap().damage, 120);
        assert_eq!(g.view().opp_deck_len, 5);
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
