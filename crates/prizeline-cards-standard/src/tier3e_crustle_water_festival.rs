//! Standard Water, Festival Lead and Cornerstone Mask printings.

use crate::author::{CardDraft, ability, attack, cost_c, pick, plain_attack};
use crate::traits::{TRAIT_FESTIVAL, TRAIT_MEGA, TRAIT_TERA};
use crate::{CardProvenance, CardVerificationStatus, PrintingAlias, StandardCardEntry};
use prizeline_core::bytecode::{DamageScale, TopDeckRest};
use prizeline_core::{
    BoardFilter, COND_ASLEEP, CardFilter, Condition, Element, EnergyCost, PassiveEffect, PickDest,
    PickZone,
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

const BASE: StandardCardEntry = StandardCardEntry {
    canonical_name: "",
    canonical_set: "",
    canonical_number: "",
    supertype: CardSupertype::Creature,
    stage: None,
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
        canonical_name: "Cornerstone Mask Ogerpon ex",
        canonical_set: "TWM",
        canonical_number: "112",
        stage: Some(CreatureStage::Basic),
        element: Some(ElementType::Fighting),
        hp: 210,
        prize_value: 2,
        has_rule_box: true,
        is_tera: true,
        trait_mask: TRAIT_TERA,
        categories: &[
            EffectCategory::ActiveAttackDamage,
            EffectCategory::PreventBenchAttackDamage,
            EffectCategory::ContinuousStatModifier,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/TWM/112",
            "Opposing attackers with an Ability deal no damage to this host. Its 140 damage bypasses W/R and defensive effects.",
        ),
        ..BASE
    },
    StandardCardEntry {
        canonical_name: "Festival Grounds",
        canonical_set: "TWM",
        canonical_number: "149",
        supertype: CardSupertype::Trainer,
        trainer_kind: Some(TrainerKind::Stadium),
        categories: &[EffectCategory::ContinuousStatModifier],
        provenance: verified(
            "https://limitlesstcg.com/cards/TWM/149",
            "An attached Energy clears existing conditions and shields its host against new ones on either side.",
        ),
        ..BASE
    },
    StandardCardEntry {
        canonical_name: "Grookey",
        canonical_set: "TWM",
        canonical_number: "14",
        stage: Some(CreatureStage::Basic),
        element: Some(ElementType::Grass),
        hp: 70,
        categories: &[EffectCategory::ActiveAttackDamage],
        provenance: verified(
            "https://limitlesstcg.com/cards/TWM/14",
            "One Grass pays for 10 damage. Two Grass pay for 30.",
        ),
        ..BASE
    },
    StandardCardEntry {
        canonical_name: "Goldeen",
        canonical_set: "PBL",
        canonical_number: "13",
        stage: Some(CreatureStage::Basic),
        element: Some(ElementType::Water),
        hp: 70,
        categories: &[EffectCategory::ActiveAttackDamage],
        provenance: verified(
            "https://limitlesstcg.com/cards/PBL/13",
            "Two Colorless pay for a 30-damage attack.",
        ),
        ..BASE
    },
    StandardCardEntry {
        canonical_name: "Seaking",
        canonical_set: "PRE",
        canonical_number: "21",
        stage: Some(CreatureStage::Stage1),
        element: Some(ElementType::Water),
        hp: 110,
        trait_mask: TRAIT_FESTIVAL,
        categories: &[
            EffectCategory::ActiveAttackDamage,
            EffectCategory::DrawCards,
            EffectCategory::ContinuousStatModifier,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/PRE/21",
            "Deals 60 and draws two. Festival Grounds permits a second attack, including after a defending replacement.",
        ),
        ..BASE
    },
    StandardCardEntry {
        canonical_name: "Snorunt",
        canonical_set: "ASC",
        canonical_number: "46",
        stage: Some(CreatureStage::Basic),
        element: Some(ElementType::Water),
        hp: 70,
        categories: &[EffectCategory::ActiveAttackDamage],
        provenance: verified(
            "https://limitlesstcg.com/cards/ASC/46",
            "Deals 10 for one Water and has Metal weakness.",
        ),
        ..BASE
    },
    StandardCardEntry {
        canonical_name: "Staryu",
        canonical_set: "POR",
        canonical_number: "20",
        stage: Some(CreatureStage::Basic),
        element: Some(ElementType::Water),
        hp: 70,
        categories: &[EffectCategory::ActiveAttackDamage],
        provenance: verified(
            "https://limitlesstcg.com/cards/POR/20",
            "Deals 20 for one Water and has Lightning weakness.",
        ),
        ..BASE
    },
    StandardCardEntry {
        canonical_name: "Froakie",
        canonical_set: "TWM",
        canonical_number: "56",
        stage: Some(CreatureStage::Basic),
        element: Some(ElementType::Water),
        hp: 60,
        categories: &[
            EffectCategory::DeckSearchAndShuffle,
            EffectCategory::ActiveAttackDamage,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/TWM/56",
            "May recruit up to two Basics sharing its name from deck to open Bench slots. Its other attack deals 10.",
        ),
        ..BASE
    },
    StandardCardEntry {
        canonical_name: "Froakie",
        canonical_set: "CRI",
        canonical_number: "20",
        stage: Some(CreatureStage::Basic),
        element: Some(ElementType::Water),
        hp: 70,
        categories: &[
            EffectCategory::DrawCards,
            EffectCategory::ActiveAttackDamage,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/CRI/20",
            "Its Colorless attack draws one. Its Water attack deals 10.",
        ),
        ..BASE
    },
    StandardCardEntry {
        canonical_name: "Frogadier",
        canonical_set: "CRI",
        canonical_number: "21",
        stage: Some(CreatureStage::Stage1),
        element: Some(ElementType::Water),
        hp: 100,
        categories: &[
            EffectCategory::DeckSearchAndShuffle,
            EffectCategory::ActiveAttackDamage,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/CRI/21",
            "Searches for zero to three creatures, publicly identifies the picks, then shuffles. Its second attack deals 50.",
        ),
        ..BASE
    },
    StandardCardEntry {
        canonical_name: "Mega Greninja ex",
        canonical_set: "CRI",
        canonical_number: "22",
        stage: Some(CreatureStage::Stage2),
        element: Some(ElementType::Water),
        hp: 350,
        prize_value: 3,
        has_rule_box: true,
        trait_mask: TRAIT_MEGA,
        categories: &[
            EffectCategory::PlaceDamageCounters,
            EffectCategory::EnergyRemoval,
            EffectCategory::ActiveAttackDamage,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/CRI/22",
            "While Active, each copy may pay a Basic Water from hand to place six counters once per turn. Returning one attached Water adds 80 to its 120 damage.",
        ),
        ..BASE
    },
    StandardCardEntry {
        canonical_name: "Mega Froslass ex",
        canonical_set: "ASC",
        canonical_number: "47",
        stage: Some(CreatureStage::Stage1),
        element: Some(ElementType::Water),
        hp: 310,
        prize_value: 3,
        has_rule_box: true,
        trait_mask: TRAIT_MEGA,
        categories: &[
            EffectCategory::ActiveAttackDamage,
            EffectCategory::ApplySpecialCondition,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/ASC/47",
            "Scales by 50 per opposing hand card. Its other attack deals 150 and inflicts Sleep.",
        ),
        ..BASE
    },
    StandardCardEntry {
        canonical_name: "Mega Starmie ex",
        canonical_set: "POR",
        canonical_number: "21",
        stage: Some(CreatureStage::Stage1),
        element: Some(ElementType::Water),
        hp: 330,
        prize_value: 3,
        has_rule_box: true,
        trait_mask: TRAIT_MEGA,
        categories: &[
            EffectCategory::ActiveAttackDamage,
            EffectCategory::BenchSnipeDamage,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/POR/21",
            "Hits the Active for 120 and a single opposing Bench target for 50. Its 210 damage bypasses defensive effects, weakness and resistance.",
        ),
        ..BASE
    },
    StandardCardEntry {
        canonical_name: "Greninja ex",
        canonical_set: "TWM",
        canonical_number: "106",
        stage: Some(CreatureStage::Stage2),
        element: Some(ElementType::Fighting),
        hp: 310,
        prize_value: 2,
        has_rule_box: true,
        is_tera: true,
        trait_mask: TRAIT_TERA,
        categories: &[
            EffectCategory::ActiveAttackDamage,
            EffectCategory::DeckSearchAndShuffle,
            EffectCategory::EnergyRemoval,
            EffectCategory::BenchSnipeDamage,
            EffectCategory::PreventBenchAttackDamage,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/TWM/106",
            "After 170 damage, the attacker may privately fetch one card and shuffle. The other attack hits two distinct opposing targets for 120 apiece (one if alone) before discarding two attached Energy units.",
        ),
        ..BASE
    },
    StandardCardEntry {
        canonical_name: "Surfing Beach",
        canonical_set: "MEG",
        canonical_number: "129",
        supertype: CardSupertype::Trainer,
        trainer_kind: Some(TrainerKind::Stadium),
        categories: &[EffectCategory::SwitchActive],
        provenance: verified(
            "https://limitlesstcg.com/cards/MEG/129",
            "On their own turn, either player can use the Stadium once to exchange a Water Active with a Water reserve.",
        ),
        ..BASE
    },
    StandardCardEntry {
        canonical_name: "Kyogre",
        canonical_set: "MEG",
        canonical_number: "34",
        stage: Some(CreatureStage::Basic),
        element: Some(ElementType::Water),
        hp: 150,
        categories: &[
            EffectCategory::ActiveAttackDamage,
            EffectCategory::DiscardRecovery,
            EffectCategory::EnergyRemoval,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/MEG/34",
            "Counts discarded Basic Water cards for 20 damage each and recycles every counted card into the deck. Its 130-damage attack sheds two attached Energy units.",
        ),
        ..BASE
    },
    StandardCardEntry {
        canonical_name: "Lapras ex",
        canonical_set: "SCR",
        canonical_number: "32",
        stage: Some(CreatureStage::Basic),
        element: Some(ElementType::Water),
        hp: 220,
        prize_value: 2,
        has_rule_box: true,
        is_tera: true,
        trait_mask: TRAIT_TERA,
        categories: &[
            EffectCategory::ActiveAttackDamage,
            EffectCategory::TopDeckSplit,
            EffectCategory::PreventBenchAttackDamage,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/SCR/32",
            "Each Energy unit on the attacker contributes 40 damage. Its other attack inspects up to twenty cards, distributes chosen Energy among friendly creatures and shuffles the remainder back.",
        ),
        ..BASE
    },
];

pub const PRINTING_ALIASES: &[PrintingAlias] = &[
    PrintingAlias {
        set: "PRE",
        number: "58",
        canonical_set: "TWM",
        canonical_number: "112",
    },
    PrintingAlias {
        set: "PRE",
        number: "108",
        canonical_set: "TWM",
        canonical_number: "149",
    },
];

pub fn author_card(entry: &StandardCardEntry) -> Option<Result<CardDraft, BuildError>> {
    build(entry).transpose()
}

fn build(entry: &StandardCardEntry) -> Result<Option<CardDraft>, BuildError> {
    use Element::{Fighting, Fire, Grass, Lightning, Metal, Psychic, Water};
    let water = EnergyCost::single(Water, 1, 0);
    let two_water = EnergyCost::single(Water, 2, 0);
    let draft = match (entry.canonical_set, entry.canonical_number) {
        ("TWM", "112") => CardDraft {
            weakness: Some(Grass),
            retreat: 1,
            passive: PassiveEffect::PreventDamageFromOppWithAbility,
            attacks: vec![attack(EnergyCost::single(Fighting, 1, 2), 140, |b| {
                b.deal_raw_active_damage(140, true);
            })?],
            ..CardDraft::default()
        },
        ("TWM", "149") => CardDraft {
            passive: PassiveEffect::ClearAndPreventConditionsWithEnergyStadium,
            ..CardDraft::default()
        },
        ("TWM", "14") => CardDraft {
            weakness: Some(Fire),
            retreat: 1,
            attacks: vec![
                plain_attack(EnergyCost::single(Grass, 1, 0), 10)?,
                plain_attack(EnergyCost::single(Grass, 2, 0), 30)?,
            ],
            ..CardDraft::default()
        },
        ("PBL", "13") => CardDraft {
            weakness: Some(Lightning),
            retreat: 1,
            attacks: vec![plain_attack(cost_c(2), 30)?],
            ..CardDraft::default()
        },
        ("PRE", "21") => CardDraft {
            evolves_from: Some("Goldeen"),
            weakness: Some(Lightning),
            retreat: 1,
            passive: PassiveEffect::AllowSecondAttackWhileConditionShieldStadium,
            attacks: vec![attack(cost_c(1), 60, |b| {
                b.deal_active_damage(60).draw(Actor, 2);
            })?],
            ..CardDraft::default()
        },
        ("ASC", "46") => CardDraft {
            weakness: Some(Metal),
            retreat: 1,
            attacks: vec![plain_attack(water, 10)?],
            ..CardDraft::default()
        },
        ("POR", "20") => CardDraft {
            weakness: Some(Lightning),
            retreat: 1,
            attacks: vec![plain_attack(water, 20)?],
            ..CardDraft::default()
        },
        ("TWM", "56") => CardDraft {
            weakness: Some(Lightning),
            retreat: 1,
            attacks: vec![
                attack(water, 0, |b| {
                    b.when(Condition::HasBenchSpace(Actor), |b| {
                        pick(
                            b,
                            PickZone::Deck,
                            CardFilter::SameSpeciesAsSource,
                            0,
                            2,
                            PickDest::ActorBench,
                            false,
                        );
                        b.shuffle_deck(Actor);
                    });
                })?,
                plain_attack(water, 10)?,
            ],
            ..CardDraft::default()
        },
        ("CRI", "20") => CardDraft {
            weakness: Some(Lightning),
            retreat: 1,
            attacks: vec![
                attack(cost_c(1), 0, |b| {
                    b.draw(Actor, 1);
                })?,
                plain_attack(water, 10)?,
            ],
            ..CardDraft::default()
        },
        ("CRI", "21") => CardDraft {
            evolves_from: Some("Froakie"),
            weakness: Some(Lightning),
            retreat: 1,
            attacks: vec![
                attack(water, 0, |b| {
                    pick(
                        b,
                        PickZone::Deck,
                        CardFilter::AnyCreature,
                        0,
                        3,
                        PickDest::ActorHand,
                        true,
                    );
                    b.shuffle_deck(Actor);
                })?,
                plain_attack(two_water, 50)?,
            ],
            ..CardDraft::default()
        },
        ("CRI", "22") => CardDraft {
            evolves_from: Some("Frogadier"),
            weakness: Some(Lightning),
            retreat: 1,
            ability: Some(ability(None, false, |b| {
                let cost = CardFilter::BasicEnergyOfElement(Water);
                b.preconditions([
                    Condition::HostIsActive,
                    Condition::HasZoneMatching {
                        seat: Actor,
                        zone: PickZone::Hand,
                        filter: cost,
                        min: 1,
                    },
                ]);
                pick(b, PickZone::Hand, cost, 1, 1, PickDest::ActorDiscard, false);
                b.place_counters_on_chosen_opp_slot(6);
            })?),
            attacks: vec![attack(two_water, 120, |b| {
                b.move_host_energy(0, 1, CardFilter::EnergyProviding(Water), true, false)
                    .deal_scaled_damage(120, 80, DamageScale::LastCount, false);
            })?],
            ..CardDraft::default()
        },
        ("ASC", "47") => CardDraft {
            evolves_from: Some("Snorunt"),
            weakness: Some(Metal),
            retreat: 1,
            attacks: vec![
                attack(water, 0, |b| {
                    b.deal_scaled_damage(0, 50, DamageScale::HandSize(Opponent), false);
                })?,
                attack(EnergyCost::single(Water, 1, 2), 150, |b| {
                    b.deal_active_damage(150)
                        .apply_condition(Opponent, COND_ASLEEP);
                })?,
            ],
            ..CardDraft::default()
        },
        ("POR", "21") => CardDraft {
            evolves_from: Some("Staryu"),
            weakness: Some(Lightning),
            retreat: 2,
            attacks: vec![
                attack(water, 120, |b| {
                    b.deal_active_damage(120).bench_snipe_filtered(
                        50,
                        BoardFilter::BenchOnly,
                        false,
                        1,
                    );
                })?,
                attack(cost_c(3), 210, |b| {
                    b.deal_raw_active_damage(210, true);
                })?,
            ],
            ..CardDraft::default()
        },
        ("TWM", "106") => CardDraft {
            evolves_from: Some("Frogadier"),
            weakness: Some(Psychic),
            retreat: 1,
            attacks: vec![
                attack(water, 170, |b| {
                    b.deal_active_damage(170);
                    b.when(Condition::DeckNonEmpty(Actor), |b| {
                        let skip = b.declare_label();
                        let search = b.declare_label();
                        b.choose_mode_to(&[skip, search]).bind_label(search);
                        pick(
                            b,
                            PickZone::Deck,
                            CardFilter::Any,
                            1,
                            1,
                            PickDest::ActorHand,
                            false,
                        );
                        b.shuffle_deck(Actor).bind_label(skip);
                    });
                })?,
                attack(EnergyCost::single(Water, 1, 2), 0, |b| {
                    // Attached Energy modifiers still apply during damage calculation.
                    // https://www.pokemon-card.com/rules/faq/search.php?freeword=ぶんしんれんだ&regulation_faq_main_item1=all
                    b.bench_snipe_filtered(120, BoardFilter::Any, false, 2)
                        .discard_host_energy_by_units(2);
                })?,
            ],
            ..CardDraft::default()
        },
        ("MEG", "129") => CardDraft {
            stadium_ability: Some(ability(None, false, |b| {
                let reserve = BoardFilter::BenchOfElement(Water);
                b.preconditions([
                    Condition::OwnActiveMatches(BoardFilter::HasElement(Water)),
                    Condition::HasBoardMatching {
                        seat: Actor,
                        filter: reserve,
                    },
                ])
                .switch_active_filtered(Actor, Actor, reserve);
            })?),
            ..CardDraft::default()
        },
        ("MEG", "34") => CardDraft {
            weakness: Some(Lightning),
            retreat: 3,
            attacks: vec![
                attack(water, 0, |b| {
                    let basic_water = CardFilter::BasicEnergyOfElement(Water);
                    b.deal_scaled_damage(
                        0,
                        20,
                        DamageScale::ZoneCount(Actor, PickZone::Discard, basic_water),
                        false,
                    );
                    // The public discard pick clamps its mandatory quota to all available matches.
                    pick(
                        b,
                        PickZone::Discard,
                        basic_water,
                        u8::MAX,
                        u8::MAX,
                        PickDest::ActorDeck,
                        true,
                    );
                    b.when(Condition::LastCountPositive, |b| {
                        b.shuffle_deck(Actor);
                    });
                })?,
                attack(EnergyCost::single(Water, 2, 1), 130, |b| {
                    b.deal_active_damage(130).discard_host_energy_by_units(2);
                })?,
            ],
            ..CardDraft::default()
        },
        ("SCR", "32") => CardDraft {
            weakness: Some(Metal),
            retreat: 2,
            attacks: vec![
                attack(water, 0, |b| {
                    b.deal_scaled_damage(0, 40, DamageScale::HostEnergyOfElement(None), false);
                })?,
                attack(
                    EnergyCost::triple(Water, 1, Psychic, 1, Metal, 1, 0),
                    0,
                    |b| {
                        b.top_deck_pick_to(
                            20,
                            0,
                            20,
                            CardFilter::AnyEnergy,
                            TopDeckRest::ShuffleIntoDeck,
                            true,
                            PickDest::AttachToChosenActorSlots,
                        );
                    },
                )?,
            ],
            ..CardDraft::default()
        },
        _ => return Ok(None),
    };
    Ok(Some(draft))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        PrintingId, compile_standard_card_pool, resolve_printing, worlds_2026::card_def_id,
    };
    use prizeline_core::{
        Action, COND_CONFUSED, COND_POISONED, CardDefId, FormatConfig, MAX_BOARD_SLOTS, MatchSpec,
        MatchState, Phase, PlayerView, Seat, SettledBoardSlot, SettledMainSnapshot, active_slot,
    };
    use prizeline_dsl::{verify_program, verify_ruling_ref};

    type Card = (CardDefId, i32);
    type Board<'a> = [SettledBoardSlot<'a>; MAX_BOARD_SLOTS];
    const OPP: usize = active_slot(Seat::P1);

    fn named(name: &str) -> Card {
        (
            card_def_id(name).unwrap_or_else(|| panic!("unknown fixture card {name}")),
            0,
        )
    }

    fn printing(set: &str, number: &str) -> Card {
        (
            CardDefId(resolve_printing(&PrintingId::new(set, number)).unwrap() as u16),
            0,
        )
    }

    fn slot<'a>(root: Card, energy: &'a [Card]) -> SettledBoardSlot<'a> {
        SettledBoardSlot {
            root: Some(root),
            attached_energy: energy,
            turn_entered: 1,
            ..Default::default()
        }
    }

    fn board<'a>(ours: Card, energy: &'a [Card], theirs: Card) -> Board<'a> {
        let mut slots = [SettledBoardSlot::default(); MAX_BOARD_SLOTS];
        slots[0] = slot(ours, energy);
        slots[OPP] = slot(theirs, &[]);
        slots
    }

    struct Game {
        spec: MatchSpec,
        state: MatchState,
    }

    impl Game {
        fn new(board: &Board<'_>, hand: &[Card], top: &[Card]) -> Self {
            Self::with_piles(board, [hand, &[]], &[], top)
        }

        fn with_piles(
            board: &Board<'_>,
            hands: [&[Card]; 2],
            discard: &[Card],
            top: &[Card],
        ) -> Self {
            let filler = named("Psychic Energy");
            let mut prizes = [filler; 6];
            prizes[0] = named("Snorunt");
            let piles =
                |slots: &[SettledBoardSlot<'_>], hand: &[Card], discard: &[Card], top: &[Card]| {
                    let mut cards: Vec<_> = slots
                        .iter()
                        .flat_map(|s| s.root.iter().chain(s.attached_energy))
                        .chain(hand)
                        .chain(discard)
                        .chain(&prizes)
                        .map(|c| c.0)
                        .collect();
                    let mut draw = top.to_vec();
                    draw.resize(60 - cards.len(), filler);
                    cards.extend(draw.iter().map(|c| c.0));
                    (cards, draw)
                };
            let (ours, draw) = piles(&board[..OPP], hands[0], discard, top);
            let (theirs, opp_draw) = piles(&board[OPP..], hands[1], &[], &[]);
            let pool = compile_standard_card_pool().unwrap();
            let spec = MatchSpec::with_programs(
                FormatConfig::STANDARD_2026_02,
                pool.card_defs,
                pool.programs,
                &ours,
                &theirs,
            )
            .unwrap();
            let snap = SettledMainSnapshot {
                turn: 3,
                active_seat: Seat::P0,
                first_seat: Seat::P0,
                run_seed: 19,
                episode_id: 0,
                flags: [0; 2],
                bench_limit: [5; 2],
                ability_group_used: [0; 2],
                effects: &[],
                stadium: None,
                stadium_partner: None,
                second_attack_only: false,
                board_slots: board,
                hand: hands,
                discard: [discard, &[]],
                lost: [&[]; 2],
                deck: [&draw, &opp_draw],
                prizes: [&prizes; 2],
            };
            let (state, _) = MatchState::from_settled_main_snapshot(&spec, &snap).unwrap();
            Self { state, spec }
        }

        fn act(&mut self, action: Action) {
            self.state.apply_action(&self.spec, action).unwrap();
            self.state.verify_invariants().unwrap();
        }

        fn view(&self) -> PlayerView {
            self.state.player_view(&self.spec, Seat::P0)
        }

        fn attack(&mut self, index: u8) {
            self.act(Action::Attack { attack_idx: index });
        }

        fn choose(&mut self, card: Card) {
            self.act(Action::ChooseCardDef { def_id: card.0 });
        }

        fn target(&mut self, slot: usize) {
            self.act(Action::ChooseSlot { slot: slot as u8 });
        }

        fn shuffle(&mut self) {
            assert_eq!(self.state.phase(), Phase::AwaitChance);
            self.state.apply_chance(&self.spec, 0).unwrap();
            self.state.verify_invariants().unwrap();
        }

        fn damage(&self, slot: usize) -> u16 {
            self.view().board[slot].as_ref().unwrap().damage
        }
    }

    #[test]
    fn verified_pool_resolves_printings_evolutions_and_renders_every_program() {
        let pool = compile_standard_card_pool().unwrap();
        for entry in ENTRIES {
            let index = printing(entry.canonical_set, entry.canonical_number).0.0 as usize;
            let def = &pool.card_defs[index];
            assert_eq!(entry.provenance.status, CardVerificationStatus::Verified);
            assert_eq!(
                entry.provenance.ruling.source,
                format!(
                    "https://limitlesstcg.com/cards/{}/{}",
                    entry.canonical_set, entry.canonical_number
                )
            );
            verify_ruling_ref(&entry.provenance.ruling).unwrap();
            let rendered = &pool.card_text[index];
            assert!(!rendered.is_empty());
            let mut programs = def
                .attacks
                .iter()
                .flatten()
                .map(|attack| attack.program)
                .chain(
                    def.ability
                        .iter()
                        .chain(&def.stadium_ability)
                        .map(|ability| ability.program),
                );
            assert!(
                programs.all(|pid| verify_program(&pool.programs[pid.unwrap().0 as usize]).is_ok())
            );
            if entry.supertype == CardSupertype::Creature {
                assert!(rendered.contains(&format!("{} HP", entry.hp)));
                assert_eq!(
                    rendered.matches("Attack [").count(),
                    def.attacks.iter().flatten().count()
                );
            }
        }
        assert_eq!(printing("PRE", "58"), printing("TWM", "112"));
        assert_eq!(printing("PRE", "108"), printing("TWM", "149"));
        assert!(
            !PRINTING_ALIASES
                .iter()
                .any(|alias| (alias.set, alias.number) == ("PRE", "7"))
        );
        let def = |set, number| &pool.card_defs[printing(set, number).0.0 as usize];
        assert_ne!(printing("TWM", "56"), printing("CRI", "20"));
        for (evo, base) in [
            (("ASC", "47"), ("ASC", "46")),
            (("POR", "21"), ("POR", "20")),
            (("TWM", "106"), ("CRI", "21")),
            (("CRI", "21"), ("TWM", "56")),
            (("CRI", "21"), ("CRI", "20")),
            (("CRI", "22"), ("CRI", "21")),
            (("PRE", "21"), ("PBL", "13")),
        ] {
            assert_eq!(
                def(evo.0, evo.1).evolves_from_species,
                Some(def(base.0, base.1).species_id)
            );
        }
        let mega = def("CRI", "22");
        assert!(mega.has_rule_box && !mega.is_tera);
        assert_eq!(
            (mega.hp, mega.trait_mask, mega.prize_value),
            (350, TRAIT_MEGA, 3)
        );
        assert_eq!(mega.ability.unwrap().named_group_bit, None);
        let tera = def("TWM", "112");
        assert!(tera.is_tera && tera.has_rule_box);
        assert_eq!(
            (tera.hp, tera.trait_mask, tera.prize_value),
            (210, TRAIT_TERA, 2)
        );
        assert_eq!(def("PRE", "21").trait_mask, TRAIT_FESTIVAL);
    }

    #[test]
    fn plain_attacks_and_collect_resolve_from_the_printed_slot() {
        let target = named("Mega Greninja ex");
        for (set, number, energy, count, index, expected) in [
            ("TWM", "14", "Grass Energy", 1, 0, 10),
            ("TWM", "14", "Grass Energy", 2, 1, 30),
            ("PBL", "13", "Psychic Energy", 2, 0, 30),
            ("ASC", "46", "Water Energy", 1, 0, 10),
            ("POR", "20", "Water Energy", 1, 0, 20),
            ("TWM", "56", "Water Energy", 1, 1, 10),
            ("CRI", "20", "Water Energy", 1, 1, 10),
            ("CRI", "21", "Water Energy", 2, 1, 50),
        ] {
            let attached = vec![named(energy); count];
            let mut game = Game::new(&board(printing(set, number), &attached, target), &[], &[]);
            game.attack(index);
            assert_eq!(game.damage(OPP), expected, "{set}-{number} attack {index}");
        }
        let mut game = Game::new(
            &board(printing("CRI", "20"), &[named("Psychic Energy")], target),
            &[],
            &[named("Staryu")],
        );
        assert!(
            !game
                .view()
                .legal_actions
                .contains(&Action::Attack { attack_idx: 1 })
        );
        game.attack(0);
        assert_eq!(game.view().own_hand, vec![named("Staryu").0]);
        assert_eq!(game.damage(OPP), 0);
    }

    #[test]
    fn cornerstone_checks_the_attacker_and_demolish_bypasses_defenses_and_typing() {
        let cornerstone = named("Cornerstone Mask Ogerpon ex");
        let fighting = [named("Fighting Energy"); 3];
        for defender in [cornerstone, named("Mega Kangaskhan ex")] {
            let mut game = Game::new(&board(cornerstone, &fighting, defender), &[], &[]);
            game.attack(0);
            assert_eq!(game.damage(OPP), 140);
        }
        let mut game = Game::new(&board(named("Seaking"), &fighting, cornerstone), &[], &[]);
        game.attack(0);
        assert_eq!(game.damage(OPP), 0);
        assert_eq!(game.view().own_hand.len(), 2);
        let mut game = Game::new(
            &board(named("Grookey"), &[named("Grass Energy")], cornerstone),
            &[],
            &[],
        );
        game.attack(0);
        assert_eq!(game.damage(OPP), 20);
    }

    #[test]
    fn festival_clears_conditions_and_seaking_draws_on_both_attacks() {
        let water = [named("Water Energy")];
        let grounds = named("Festival Grounds");
        let mut slots = board(named("Goldeen"), &water, named("Mega Greninja ex"));
        slots[OPP].special_conditions = COND_POISONED;
        slots[OPP].attached_energy = &water;
        slots[0].special_conditions = COND_CONFUSED;
        let mut game = Game::new(&slots, &[grounds, named("Seaking")], &[]);
        game.act(Action::PlayTrainer { def_id: grounds.0 });
        for host in [0, OPP] {
            assert_eq!(
                game.view().board[host].as_ref().unwrap().special_conditions,
                0
            );
        }
        game.act(Action::Evolve {
            def_id: named("Seaking").0,
            slot: 0,
        });
        game.attack(0);
        let view = game.view();
        assert!(view.second_attack_only && view.legal_actions.contains(&Action::EndTurn));
        assert_eq!(view.own_hand.len(), 2);
        game.attack(0);
        assert_eq!(game.damage(OPP), 120);
        assert_eq!(game.view().own_hand.len(), 4);
        assert_eq!(game.view().active_seat, Seat::P1);
    }

    #[test]
    fn seaking_can_attack_the_promoted_defender_or_pass_after_a_knockout() {
        let water = [named("Water Energy")];
        let grounds = named("Festival Grounds");
        let mut slots = board(named("Seaking"), &water, printing("TWM", "56"));
        slots[OPP + 1] = slot(named("Staryu"), &[]);
        for pass in [false, true] {
            let mut game = Game::new(&slots, &[grounds], &[]);
            game.act(Action::PlayTrainer { def_id: grounds.0 });
            game.attack(0);
            assert_eq!(game.view().own_prizes_len, 5);
            game.act(Action::ChooseSlot {
                slot: (OPP + 1) as u8,
            });
            assert_eq!(
                game.view().board[OPP].as_ref().unwrap().root_def,
                Some(named("Staryu").0)
            );
            assert_eq!(
                game.view().legal_actions,
                vec![Action::Attack { attack_idx: 0 }, Action::EndTurn]
            );
            if pass {
                game.act(Action::EndTurn);
            } else {
                game.attack(0);
            }
            assert_eq!(game.damage(OPP), if pass { 0 } else { 60 });
            assert_eq!(game.view().active_seat, Seat::P1);
        }
    }

    #[test]
    fn festival_shield_requires_energy_on_the_affected_creature() {
        let psychic = [named("Psychic Energy"); 2];
        let grounds = named("Festival Grounds");
        for energized in [false, true] {
            let mut slots = board(named("Munkidori"), &psychic, named("Mega Greninja ex"));
            slots[OPP].special_conditions = COND_POISONED;
            if energized {
                slots[OPP].attached_energy = &psychic[..1];
            }
            let mut game = Game::new(&slots, &[grounds], &[]);
            game.act(Action::PlayTrainer { def_id: grounds.0 });
            assert_eq!(
                game.view().board[OPP].as_ref().unwrap().special_conditions,
                if energized { 0 } else { COND_POISONED }
            );
            game.attack(0);
            assert_eq!(
                game.view().board[OPP].as_ref().unwrap().special_conditions & COND_CONFUSED != 0,
                !energized
            );
        }
    }

    #[test]
    fn flock_accepts_either_froakie_and_respects_bench_capacity() {
        let older = printing("TWM", "56");
        let newer = printing("CRI", "20");
        let water = [named("Water Energy")];
        for spaces in [1, 2] {
            let mut slots = board(older, &water, named("Grookey"));
            slots[1..(6 - spaces)].fill(slot(named("Snorunt"), &[]));
            let mut game = Game::new(&slots, &[], &[older, newer, named("Frogadier")]);
            game.attack(0);
            let legal = game.view().legal_actions;
            assert_eq!(legal.len(), 3);
            assert!(legal.contains(&Action::Done));
            assert!(legal.contains(&Action::ChooseCardDef { def_id: older.0 }));
            game.choose(newer);
            if spaces == 2 {
                game.choose(older);
            }
            game.shuffle();
            assert_eq!(
                game.view().board[6 - spaces].as_ref().unwrap().root_def,
                Some(newer.0)
            );
            if spaces == 2 {
                assert_eq!(
                    game.view().board[5].as_ref().unwrap().root_def,
                    Some(older.0)
                );
            }
        }
    }

    #[test]
    fn summoning_jutsu_takes_zero_to_three_creatures_and_shuffles() {
        let frogadier = named("Frogadier");
        let water = [named("Water Energy")];
        let top = [
            named("Grookey"),
            named("Seaking"),
            named("Mega Greninja ex"),
        ];
        for take in [0, 1, 3] {
            let mut game = Game::new(&board(frogadier, &water, top[2]), &[], &top);
            game.attack(0);
            assert!(!game.view().legal_actions.contains(&Action::ChooseCardDef {
                def_id: named("Psychic Energy").0
            }));
            for &card in &top[..take] {
                game.choose(card);
            }
            if take < 3 {
                game.act(Action::Done);
            }
            game.shuffle();
            let view = game.view();
            assert_eq!(view.own_hand.len(), take);
            assert!(
                top[..take]
                    .iter()
                    .all(|card| view.own_hand.contains(&card.0))
            );
        }
    }

    #[test]
    fn mortal_shuriken_pays_basic_water_once_per_active_copy_and_can_target_bench() {
        let mega = named("Mega Greninja ex");
        let water = named("Water Energy");
        let retreat_payment = [named("Psychic Energy")];
        let mut slots = board(mega, &retreat_payment, named("Staryu"));
        slots[1] = slot(mega, &[]);
        slots[OPP + 1] = slot(named("Cornerstone Mask Ogerpon ex"), &[]);
        let use_active = Action::UseAbility { slot: 0 };
        let use_bench = Action::UseAbility { slot: 1 };
        let mut game = Game::new(
            &slots,
            &[named("Neo Upper Energy"), named("Psychic Energy")],
            &[],
        );
        assert!(!game.view().legal_actions.contains(&use_active));
        game = Game::new(&slots, &[water, water, named("Psychic Energy")], &[]);
        assert!(!game.view().legal_actions.contains(&use_bench));
        game.act(use_active);
        assert_eq!(
            game.view().legal_actions,
            vec![Action::ChooseCardDef { def_id: water.0 }]
        );
        game.choose(water);
        game.act(Action::ChooseSlot {
            slot: (OPP + 1) as u8,
        });
        assert_eq!(game.damage(OPP + 1), 60);
        assert_eq!(game.damage(OPP), 0);
        assert_eq!(game.view().own_discard, vec![water.0]);
        assert!(!game.view().legal_actions.contains(&use_active));
        game.act(Action::Retreat { bench_slot: 1 });
        assert!(game.view().legal_actions.contains(&use_active));
        game.act(use_active);
        game.choose(water);
        game.act(Action::ChooseSlot { slot: OPP as u8 });
        assert_eq!(game.damage(OPP), 60);
    }

    #[test]
    fn froslass_counts_only_the_opposing_hand_and_sleep_reaches_checkup() {
        let water = named("Water Energy");
        let energy = [water; 3];
        let slots = board(printing("ASC", "47"), &energy, named("Mega Greninja ex"));
        for n in [0, 3] {
            let mut game = Game::with_piles(&slots, [&energy[..1], &energy[..n]], &[], &[]);
            game.attack(0);
            assert_eq!(game.damage(OPP), n as u16 * 50);
        }
        for flip in [0, 1] {
            let mut game = Game::new(&slots, &[], &[]);
            game.attack(1);
            assert_eq!(game.damage(OPP), 150);
            assert_eq!(
                game.view().board[OPP].as_ref().unwrap().special_conditions,
                COND_ASLEEP
            );
            game.state.apply_chance(&game.spec, flip).unwrap();
            assert_eq!(
                game.view().board[OPP].as_ref().unwrap().special_conditions,
                if flip == 0 { COND_ASLEEP } else { 0 }
            );
        }
    }

    #[test]
    fn starmie_targets_only_the_bench_and_its_beam_bypasses_weakness_and_reduction() {
        let starmie = printing("POR", "21");
        let energy = [named("Water Energy"); 3];
        let mut slots = board(starmie, &energy, starmie);
        let mut alone = Game::new(&slots, &[], &[]);
        alone.attack(0);
        assert_eq!(alone.damage(OPP), 120);
        assert_eq!(alone.view().active_seat, Seat::P1);

        slots[OPP + 1] = slot(named("Volcanion ex"), &[]);
        slots[OPP + 2] = slot(printing("SCR", "32"), &[]);
        for (target, expected) in [(OPP + 1, 50), (OPP + 2, 0)] {
            let mut game = Game::new(&slots, &[], &[]);
            game.attack(0);
            assert_eq!(game.view().legal_actions.len(), 2);
            assert!(
                !game
                    .view()
                    .legal_actions
                    .contains(&Action::ChooseSlot { slot: OPP as u8 })
            );
            game.target(target);
            assert_eq!(game.damage(OPP), 120);
            assert_eq!(game.damage(target), expected);
        }
        let lab = printing("TEF", "148");
        for target in [named("Volcanion ex"), named("Genesect ex")] {
            let mut game = Game::new(&board(starmie, &energy, target), &[lab], &[]);
            game.act(Action::PlayTrainer { def_id: lab.0 });
            game.attack(1);
            assert_eq!(game.damage(OPP), 210);
        }
    }

    #[test]
    fn greninja_commits_to_a_private_search_before_seeing_the_deck() {
        let water = [named("Water Energy")];
        let slots = board(printing("TWM", "106"), &water, named("Mega Greninja ex"));
        let fetch = named("Surfing Beach");
        for search in [false, true] {
            let mut game = Game::new(&slots, &[], &[fetch]);
            game.attack(0);
            assert_eq!(game.damage(OPP), 170);
            assert!(game.view().own_deck_known_multiset.is_empty());
            game.act(Action::ChooseCount {
                count: u8::from(search),
            });
            if search {
                assert!(!game.view().legal_actions.contains(&Action::Done));
                game.choose(fetch);
                game.shuffle();
                assert_eq!(game.view().own_hand, [fetch.0]);
                assert!(
                    game.state
                        .player_view(&game.spec, Seat::P1)
                        .opp_revealed_hand
                        .is_empty()
                );
            } else {
                assert!(game.view().own_hand.is_empty());
                assert!(game.view().own_deck_known_multiset.is_empty());
            }
            assert_eq!(game.view().active_seat, Seat::P1);
        }
    }

    #[test]
    fn barrage_pays_two_units_and_hits_distinct_available_targets() {
        let greninja = printing("TWM", "106");
        let double = named("Neo Upper Energy");
        let energy = [named("Water Energy"), double];
        for bench in [None, Some(named("Mega Kangaskhan ex")), Some(greninja)] {
            let mut slots = board(greninja, &energy, named("Mega Kangaskhan ex"));
            if let Some(card) = bench {
                slots[OPP + 1] = slot(card, &[]);
            }
            let mut game = Game::new(&slots, &[], &[]);
            game.attack(1);
            game.target(OPP);
            if let Some(card) = bench {
                assert_eq!(
                    game.view().legal_actions,
                    [Action::ChooseSlot {
                        slot: (OPP + 1) as u8
                    }]
                );
                game.target(OPP + 1);
                assert_eq!(game.damage(OPP + 1), if card == greninja { 0 } else { 120 });
            }
            assert_eq!(game.damage(OPP), 240);
            assert!(game.view().own_discard.is_empty());
            game.choose(double);
            game.act(Action::Done);
            assert_eq!(game.view().own_discard, [double.0]);
            assert_eq!(game.view().active_seat, Seat::P1);
        }
    }

    #[test]
    fn surfing_beach_requires_two_water_creatures_and_allows_each_player_one_switch() {
        let beach = printing("MEG", "129");
        let water = named("Staryu");
        let other = named("Grookey");
        let activate = Action::USE_STADIUM_ABILITY;
        for (active, reserve) in [(other, water), (water, other), (water, water)] {
            let mut slots = board(active, &[], named("Snorunt"));
            slots[1] = slot(reserve, &[]);
            slots[2] = slot(other, &[]);
            slots[OPP + 1] = slot(water, &[]);
            let mut game = Game::new(&slots, &[beach], &[]);
            game.act(Action::PlayTrainer { def_id: beach.0 });
            let usable = active == water && reserve == water;
            assert_eq!(game.view().legal_actions.contains(&activate), usable);
            if usable {
                game.act(activate);
                assert_eq!(game.view().legal_actions, [Action::ChooseSlot { slot: 1 }]);
                game.target(1);
                assert!(!game.view().legal_actions.contains(&activate));
                game.act(Action::EndTurn);
                game.act(activate);
                game.target(OPP + 1);
                assert_eq!(
                    game.view().board[OPP].as_ref().unwrap().root_def,
                    Some(water.0)
                );
                assert!(
                    !game
                        .state
                        .legal_actions(&game.spec)
                        .as_slice()
                        .contains(&activate)
                );
            }
        }
    }

    #[test]
    fn kyogre_recovers_every_basic_water_and_discards_two_host_energy() {
        let water = named("Water Energy");
        let special = named("Neo Upper Energy");
        let psychic = named("Psychic Energy");
        let energy = [water, water, psychic];
        let slots = board(printing("MEG", "34"), &energy, named("Mega Greninja ex"));
        for n in [0, 3] {
            let mut discard = vec![special, psychic];
            discard.extend(vec![water; n]);
            let mut game = Game::with_piles(&slots, [&[]; 2], &discard, &[]);
            let deck_len = game.view().own_deck_len;
            game.attack(0);
            assert_eq!(game.damage(OPP), n as u16 * 20);
            for _ in 0..n {
                assert_eq!(
                    game.view().legal_actions,
                    [Action::ChooseCardDef { def_id: water.0 }]
                );
                game.choose(water);
            }
            if n > 0 {
                game.shuffle();
            }
            assert_eq!(game.view().active_seat, Seat::P1);
            assert_eq!(game.view().own_deck_len, deck_len + n as u8);
            let mut remaining = [special.0, psychic.0];
            remaining.sort();
            assert_eq!(game.view().own_discard, remaining);
        }
        let mut game = Game::new(&slots, &[], &[]);
        game.attack(1);
        game.choose(psychic);
        assert!(!game.view().legal_actions.contains(&Action::Done));
        game.choose(water);
        assert_eq!(game.damage(OPP), 130);
        assert_eq!(
            game.view().board[0].as_ref().unwrap().attached_energy,
            [water.0]
        );
    }

    #[test]
    fn lapras_counts_units_and_distributes_any_energy_from_only_the_first_twenty() {
        let lapras = printing("SCR", "32");
        let water = named("Water Energy");
        let metal = named("Metal Energy");
        let psychic = named("Psychic Energy");
        let special = named("Mist Energy");
        let grass = named("Grass Energy");
        let energy = [water, psychic, metal];
        let mut slots = board(lapras, &energy, named("Mega Greninja ex"));
        slots[1] = slot(named("Meganium"), &[]);
        let doubled = [water, grass];
        slots[0].attached_energy = &doubled;
        let mut game = Game::new(&slots, &[], &[]);
        assert!(
            !game
                .view()
                .legal_actions
                .contains(&Action::Attack { attack_idx: 1 })
        );
        game.attack(0);
        assert_eq!(game.damage(OPP), 120);

        slots[0].attached_energy = &energy;
        let mon = named("Snorunt");
        let mut top = [mon; 21];
        top[0] = special;
        top[19] = metal;
        top[20] = grass;
        for distribute in [false, true] {
            let mut game = Game::new(&slots, &[], &top);
            let len = game.view().own_deck_len;
            game.attack(1);
            assert_eq!(game.view().own_revealed.len(), 20);
            for ineligible in [mon, grass] {
                assert!(!game.view().legal_actions.contains(&Action::ChooseCardDef {
                    def_id: ineligible.0
                }));
            }
            if distribute {
                game.choose(special);
                game.target(1);
                game.choose(metal);
                game.target(0);
                assert_eq!(
                    game.view().board[1].as_ref().unwrap().attached_energy,
                    [special.0]
                );
                assert_eq!(
                    game.view().board[0].as_ref().unwrap().attached_energy.len(),
                    4
                );
            }
            game.act(Action::Done);
            game.shuffle();
            assert_eq!(
                game.view().own_deck_len,
                len - if distribute { 2 } else { 0 }
            );
            assert!(game.view().own_discard.is_empty());
        }
    }

    #[test]
    fn ninja_spinner_adds_damage_only_for_one_returned_water_providing_energy() {
        let mega = named("Mega Greninja ex");
        let water = named("Water Energy");
        let wildcard = named("Neo Upper Energy");
        let psychic = named("Psychic Energy");
        let attached = [water, wildcard, psychic];
        let slots = board(mega, &attached, mega);
        for returned in [None, Some(water), Some(wildcard)] {
            let mut game = Game::new(&slots, &[], &[]);
            game.attack(0);
            assert!(
                !game
                    .view()
                    .legal_actions
                    .contains(&Action::ChooseCardDef { def_id: psychic.0 })
            );
            if let Some(card) = returned {
                game.choose(card);
                assert_eq!(game.view().own_hand, vec![card.0]);
                assert_eq!(
                    game.view().board[0].as_ref().unwrap().attached_energy.len(),
                    2
                );
                assert_eq!(game.damage(OPP), 200);
            } else {
                game.act(Action::Done);
                assert!(game.view().own_hand.is_empty());
                assert_eq!(game.damage(OPP), 120);
            }
        }
    }
}
