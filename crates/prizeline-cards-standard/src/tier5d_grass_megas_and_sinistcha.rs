//! Verified Wave 6 Grass printings.

use crate::{
    CardShard, PrintingAlias, StandardCardEntry, alias,
    author::{AbilityDraft, CardDraft, attack, cost_c, pick, plain_attack, prog},
    traits::TRAIT_MEGA,
    verified,
};
use prizeline_core::{
    BoardFilter, CardFilter, Condition, Element, EnergyCost, PassiveEffect, PickDest, PickZone,
    RelSeat::{Actor, Opponent},
    bytecode::{DamageScale, HitKind, HostLockKind, SlotAction, SlotTarget, TargetedHits},
    predicates::{Predicates, SlotPred},
};
use prizeline_dsl::{
    BuildError, CardSupertype, CreatureStage, EffectCategory as Effect, ElementType, VerifyError,
};

pub(super) const SHARD: CardShard = CardShard {
    entries: ENTRIES,
    aliases: ALIASES,
    author_card: |entry| build(entry).transpose(),
};

const GRASS: StandardCardEntry = StandardCardEntry {
    canonical_name: "",
    canonical_set: "",
    canonical_number: "",
    supertype: CardSupertype::Creature,
    stage: Some(CreatureStage::Basic),
    trainer_kind: None,
    energy_kind: None,
    element: Some(ElementType::Grass),
    hp: 0,
    prize_value: 1,
    trait_mask: 0,
    has_rule_box: false,
    is_ace_spec: false,
    is_tera: false,
    categories: &[],
    provenance: verified("", ""),
};

const ENTRIES: &[StandardCardEntry] = &[
    StandardCardEntry {
        canonical_name: "Chikorita",
        canonical_set: "ASC",
        canonical_number: "8",
        hp: 70,
        categories: &[Effect::ActiveAttackDamage],
        provenance: verified(
            "https://limitlesstcg.com/cards/ASC/8",
            "One Colorless reduces the defender's outgoing damage by 20 on its next turn. Two Grass deal 30.",
        ),
        ..GRASS
    },
    StandardCardEntry {
        canonical_name: "Bayleef",
        canonical_set: "MEG",
        canonical_number: "9",
        hp: 110,
        stage: Some(CreatureStage::Stage1),
        categories: &[Effect::ActiveAttackDamage, Effect::SwitchActive],
        provenance: verified(
            "https://limitlesstcg.com/cards/MEG/9",
            "Grass plus Colorless deals 50, then the opponent promotes a Bench choice if available.",
        ),
        ..GRASS
    },
    StandardCardEntry {
        canonical_name: "Dolliv",
        canonical_set: "DRI",
        canonical_number: "22",
        hp: 90,
        stage: Some(CreatureStage::Stage1),
        categories: &[Effect::ActiveAttackDamage],
        provenance: verified(
            "https://limitlesstcg.com/cards/DRI/22",
            "One Grass removes up to four damage counters from a friendly target. Two Colorless deal 40.",
        ),
        ..GRASS
    },
    StandardCardEntry {
        canonical_name: "Arboliva ex",
        canonical_set: "DRI",
        canonical_number: "23",
        hp: 310,
        stage: Some(CreatureStage::Stage2),
        has_rule_box: true,
        prize_value: 2,
        categories: &[Effect::BenchSnipeDamage, Effect::ActiveAttackDamage],
        provenance: verified(
            "https://limitlesstcg.com/cards/DRI/23",
            "One Grass allocates six shares of 20 damage across enemy targets, combining repeated choices and ignoring type modifiers. Three Colorless deal 160 and clear the attacker's conditions.",
        ),
        ..GRASS
    },
    StandardCardEntry {
        canonical_name: "Mega Venusaur ex",
        canonical_set: "MEG",
        canonical_number: "3",
        hp: 380,
        stage: Some(CreatureStage::Stage2),
        has_rule_box: true,
        prize_value: 3,
        trait_mask: TRAIT_MEGA,
        categories: &[Effect::ActiveAttackDamage],
        provenance: verified(
            "https://limitlesstcg.com/cards/MEG/3",
            "Repeatedly during its owner's turn, this Ability can transfer one Basic Grass Energy between distinct friendly hosts. Four Grass deal 240 and heal 30 on the attacker.",
        ),
        ..GRASS
    },
    StandardCardEntry {
        canonical_name: "Poltchageist",
        canonical_set: "TWM",
        canonical_number: "20",
        hp: 30,
        categories: &[
            Effect::PreventBenchAttackDamage,
            Effect::PreventBenchCounters,
            Effect::ActiveAttackDamage,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/TWM/20",
            "On the Bench, its Ability shields only itself against damage and effects from opposing attacks. One Grass deals 10.",
        ),
        ..GRASS
    },
    StandardCardEntry {
        canonical_name: "Sinistcha",
        canonical_set: "TWM",
        canonical_number: "22",
        hp: 70,
        stage: Some(CreatureStage::Stage1),
        categories: &[
            Effect::PlaceDamageCounters,
            Effect::EnergyRemoval,
            Effect::ActiveAttackDamage,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/TWM/22",
            "Either attack costs one Grass. Divide four counters across the opposing board, or discard zero to three attached Grass-providing cards from friendly hosts for 70 damage apiece.",
        ),
        ..GRASS
    },
    StandardCardEntry {
        canonical_name: "Sinistcha ex",
        canonical_set: "TWM",
        canonical_number: "23",
        stage: Some(CreatureStage::Stage1),
        hp: 240,
        has_rule_box: true,
        prize_value: 2,
        categories: &[
            Effect::PlaceDamageCounters,
            Effect::DiscardRecovery,
            Effect::ActiveAttackDamage,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/TWM/23",
            "One Colorless places two counters per discarded Basic Grass on a single enemy, then recycles all counted cards into the deck. Grass plus Colorless deals 120 and heals 30 on every friendly creature.",
        ),
        ..GRASS
    },
    StandardCardEntry {
        canonical_name: "Cacturne",
        canonical_set: "DLR",
        canonical_number: "5",
        stage: Some(CreatureStage::Stage1),
        hp: 130,
        categories: &[Effect::ActiveAttackDamage, Effect::BenchSnipeDamage],
        provenance: verified(
            "https://limitlesstcg.com/cards/DLR/5",
            "One Colorless deals 30 to a chosen enemy. One Grass deals 10 plus 50 per opposing creature with a functioning Ability.",
        ),
        ..GRASS
    },
    StandardCardEntry {
        canonical_name: "Shiftry",
        canonical_set: "TEF",
        canonical_number: "5",
        stage: Some(CreatureStage::Stage2),
        hp: 150,
        categories: &[Effect::ActiveAttackDamage, Effect::EnergyRemoval],
        provenance: verified(
            "https://limitlesstcg.com/cards/TEF/5",
            "For one Grass, the attacker selects three opposing Bench occupants to stay. Shuffle the other Bench stacks into their owner's deck. Two Colorless deal 140 and return one attached Energy to hand.",
        ),
        ..GRASS
    },
];

const ALIASES: &[PrintingAlias] = &[
    alias("DRI", "207", "DRI", "23"),
    alias("MEP", "13", "MEG", "3"),
    alias("MEG", "155", "MEG", "3"),
    alias("MEG", "177", "MEG", "3"),
    alias("TWM", "171", "TWM", "20"),
    alias("TWM", "189", "TWM", "23"),
    alias("TWM", "210", "TWM", "23"),
    alias("TEF", "163", "TEF", "5"),
];

fn counters(picks: u8, base: u16, per_unit: u16, scale: DamageScale) -> TargetedHits {
    TargetedHits {
        seat: Opponent,
        filter: BoardFilter::Any,
        picks,
        distinct: false,
        all_matching: false,
        per_slot_coin: false,
        base,
        per_unit,
        scale,
        kind: HitKind::Counters,
    }
}

fn build(entry: &StandardCardEntry) -> Result<Option<CardDraft>, BuildError> {
    let grass = EnergyCost::single(Element::Grass, 1, 0);
    let gc = EnergyCost::single(Element::Grass, 1, 1);
    let base = CardDraft {
        weakness: Some(Element::Fire),
        retreat: 1,
        ..CardDraft::default()
    };
    let draft = match (entry.canonical_set, entry.canonical_number) {
        ("ASC", "8") => CardDraft {
            attacks: vec![
                attack(cost_c(1), 0, |b| {
                    b.apply_host_lock(HostLockKind::OppOutgoingDamagePenalty(20), 2);
                })?,
                plain_attack(EnergyCost::single(Element::Grass, 2, 0), 30)?,
            ],
            ..base
        },
        ("MEG", "9") => CardDraft {
            evolves_from: Some("Chikorita"),
            retreat: 2,
            attacks: vec![attack(gc, 50, |b| {
                b.deal_active_damage(50).switch_active_filtered(
                    Opponent,
                    Opponent,
                    BoardFilter::Any,
                );
            })?],
            ..base
        },
        ("DRI", "22") => CardDraft {
            evolves_from: Some("Smoliv"),
            attacks: vec![
                attack(grass, 0, |b| {
                    b.choose_board_slot(Actor, BoardFilter::Any)
                        .slot_op(SlotTarget::Selected, SlotAction::Heal(40));
                })?,
                plain_attack(cost_c(2), 40)?,
            ],
            ..base
        },
        ("DRI", "23") => CardDraft {
            evolves_from: Some("Dolliv"),
            retreat: 2,
            attacks: vec![
                attack(grass, 0, |b| {
                    b.allocate_opp_damage(20, 6);
                })?,
                attack(cost_c(3), 160, |b| {
                    b.deal_active_damage(160).clear_host_conditions();
                })?,
            ],
            ..base
        },
        ("MEG", "3") => CardDraft {
            evolves_from: Some("Ivysaur"),
            retreat: 4,
            ability: Some(AbilityDraft {
                named_group_bit: None,
                unlimited_per_turn: true,
                requires_opp_ko_last_turn: false,
                program: prog(|b| {
                    let any = BoardFilter::Any;
                    let energy = CardFilter::BasicEnergyOfElement(Element::Grass);
                    b.precondition(Condition::CanMoveEnergy {
                        src: any,
                        dst: any,
                        energy,
                    })
                    .move_energy_between(any, any, energy, 1);
                })?,
            }),
            attacks: vec![attack(
                EnergyCost::single(Element::Grass, 4, 0),
                240,
                |b| {
                    b.deal_active_damage(240).heal_active(30);
                },
            )?],
            ..base
        },
        ("TWM", "20") => CardDraft {
            passive: PassiveEffect::PreventBenchDamageAndEffectsToSelf,
            attacks: vec![plain_attack(grass, 10)?],
            ..base
        },
        ("TWM", "22") => CardDraft {
            evolves_from: Some("Poltchageist"),
            attacks: vec![
                attack(grass, 0, |b| {
                    b.targeted_hits(counters(4, 1, 0, DamageScale::None));
                })?,
                attack(grass, 0, |b| {
                    b.discard_own_board_energy_filtered(
                        CardFilter::EnergyProviding(Element::Grass),
                        BoardFilter::Any,
                        0,
                        3,
                    )
                    .deal_scaled_damage(0, 70, DamageScale::LastCount, false);
                })?,
            ],
            ..base
        },
        ("TWM", "23") => CardDraft {
            evolves_from: Some("Poltchageist"),
            attacks: vec![
                attack(cost_c(1), 0, |b| {
                    let filter = CardFilter::BasicEnergyOfElement(Element::Grass);
                    b.when(
                        Condition::HasZoneMatching {
                            seat: Actor,
                            zone: PickZone::Discard,
                            filter,
                            min: 1,
                        },
                        |b| {
                            b.targeted_hits(counters(
                                1,
                                0,
                                2,
                                DamageScale::ZoneCount(Actor, PickZone::Discard, filter),
                            ));
                            pick(
                                b,
                                PickZone::Discard,
                                filter,
                                u8::MAX,
                                u8::MAX,
                                PickDest::ActorDeck,
                                true,
                            );
                            b.shuffle_deck(Actor);
                        },
                    );
                })?,
                attack(gc, 120, |b| {
                    b.deal_active_damage(120).heal_board(Actor, 30);
                })?,
            ],
            ..base
        },
        ("DLR", "5") => CardDraft {
            evolves_from: Some("Cacnea"),
            retreat: 2,
            with_predicates: Some(cacturne_attacks),
            ..base
        },
        ("TEF", "5") => CardDraft {
            evolves_from: Some("Nuzleaf"),
            retreat: 2,
            attacks: vec![
                attack(grass, 0, |b| {
                    b.bounce_slots(Opponent, BoardFilter::BenchOnly, 3, true, true);
                })?,
                attack(cost_c(2), 140, |b| {
                    b.deal_active_damage(140).move_host_energy(
                        1,
                        1,
                        CardFilter::AnyEnergy,
                        true,
                        false,
                    );
                })?,
            ],
            ..base
        },
        _ => return Ok(None),
    };
    Ok(Some(draft))
}

fn cacturne_attacks(
    mut draft: CardDraft,
    predicates: &mut Predicates,
) -> Result<CardDraft, BuildError> {
    let abilities = predicates
        .slot(SlotPred {
            live_ability: Some(true),
            ..Default::default()
        })
        .map_err(VerifyError::InvalidPredicate)?;
    draft.attacks = vec![
        attack(cost_c(1), 30, |b| {
            b.bench_snipe_damage(30);
        })?,
        attack(EnergyCost::single(Element::Grass, 1, 0), 10, |b| {
            b.deal_scaled_damage(10, 50, DamageScale::BoardCount(Opponent, abilities), false);
        })?,
    ];
    Ok(draft)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{compile_standard_card_pool, test_harness::*};
    use prizeline_core::{Action, COND_POISONED, Seat, Stage};

    fn position(board: Board<'_>) -> Position<'_> {
        let mut pos = Position::on(board);
        pos.deck = [vec![card("Buneary")], vec![card("Buneary")]];
        pos
    }

    fn attacker<'a>(set: &str, number: &str, energies: &'a [Card]) -> Board<'a> {
        let mut board = empty_board();
        board[0] = slot_card(by_printing(set, number), energies);
        board[OPP] = basic("Latias ex");
        board
    }

    #[test]
    fn verified_printings_match_stats_costs_and_evolve_through_their_species() {
        assert_shard_verified(ENTRIES, ALIASES);
        let pool = compile_standard_card_pool().unwrap();
        let grass = EnergyCost::single(Element::Grass, 1, 0);
        let gg = EnergyCost::single(Element::Grass, 2, 0);
        let gc = EnergyCost::single(Element::Grass, 1, 1);
        use Stage::{Basic, Stage1, Stage2};
        let rows: &[(_, _, _, _, _, _, _, &[_])] = &[
            (
                "ASC",
                "8",
                Basic,
                70,
                1,
                1,
                None,
                &[(cost_c(1), 0), (gg, 30)],
            ),
            (
                "MEG",
                "9",
                Stage1,
                110,
                2,
                1,
                Some("Chikorita"),
                &[(gc, 50)],
            ),
            (
                "DRI",
                "22",
                Stage1,
                90,
                1,
                1,
                Some("Smoliv"),
                &[(grass, 0), (cost_c(2), 40)],
            ),
            (
                "DRI",
                "23",
                Stage2,
                310,
                2,
                2,
                Some("Dolliv"),
                &[(grass, 0), (cost_c(3), 160)],
            ),
            (
                "MEG",
                "3",
                Stage2,
                380,
                4,
                3,
                Some("Ivysaur"),
                &[(EnergyCost::single(Element::Grass, 4, 0), 240)],
            ),
            ("TWM", "20", Basic, 30, 1, 1, None, &[(grass, 10)]),
            (
                "TWM",
                "22",
                Stage1,
                70,
                1,
                1,
                Some("Poltchageist"),
                &[(grass, 0), (grass, 0)],
            ),
            (
                "TWM",
                "23",
                Stage1,
                240,
                1,
                2,
                Some("Poltchageist"),
                &[(cost_c(1), 0), (gc, 120)],
            ),
            (
                "DLR",
                "5",
                Stage1,
                130,
                2,
                1,
                Some("Cacnea"),
                &[(cost_c(1), 30), (grass, 10)],
            ),
            (
                "TEF",
                "5",
                Stage2,
                150,
                2,
                1,
                Some("Nuzleaf"),
                &[(grass, 0), (cost_c(2), 140)],
            ),
        ];
        assert_eq!(ENTRIES.len(), rows.len());
        for &(set, num, stage, hp, retreat, prizes, base, costs) in rows {
            let root = by_printing(set, num);
            let def = &pool.card_defs[usize::from(root.0.0)];
            assert_eq!(
                (def.stage, def.hp, def.retreat_cost),
                (Some(stage), hp, retreat)
            );
            assert_eq!(
                (def.element, def.weakness, def.resistance),
                (Element::Grass, Some(Element::Fire), None)
            );
            assert_eq!(
                (def.prize_value, def.has_rule_box, def.trait_mask),
                (prizes, prizes > 1, if prizes == 3 { TRAIT_MEGA } else { 0 })
            );
            assert!(!def.is_tera && !def.is_ace_spec);
            assert_eq!(
                def.attacks
                    .iter()
                    .flatten()
                    .map(|a| (a.cost, a.base_damage))
                    .collect::<Vec<_>>(),
                costs
            );
            assert_eq!(
                def.evolves_from_species,
                base.map(|s| pool.card_defs[usize::from(id(s).0)].species_id)
            );
            if let Some(parent) = base {
                let mut board = board_with(parent, "Latias ex");
                board[1] = basic("Buneary");
                let mut pos = position(board);
                pos.hand[0] = vec![root];
                let mut g = pos.game();
                assert!(!g.legal(Action::Evolve {
                    def_id: root.0,
                    slot: 1
                }));
                g.act(Action::Evolve {
                    def_id: root.0,
                    slot: 0,
                });
                assert_eq!(g.slot(0).under_evolutions, [id(parent)]);
            }
        }
        for (a, b) in [
            (("ASC", "8"), ("MEG", "8")),
            (("MEG", "9"), ("ASC", "9")),
            (("TWM", "20"), ("PBL", "5")),
            (("TWM", "22"), ("PBL", "6")),
        ] {
            assert_ne!(pid(a.0, a.1), pid(b.0, b.1));
        }
    }

    #[test]
    fn growl_reduces_only_the_defenders_next_turn_and_seed_bomb_requires_two_grass() {
        let energies = [card("Grass Energy"); 2];
        let mut board = attacker("ASC", "8", &energies);
        board[OPP] = slot_card(by_printing("ASC", "8"), &energies);
        let mut g = position(board).game();
        g.act(ATTACK_0);
        g.act_p1(ATTACK_1);
        assert_eq!(g.damage(0), 10);
        g.act(Action::EndTurn);
        g.act_p1(ATTACK_1);
        assert_eq!(g.damage(0), 40);
        let off_type = [energies[0], card("Psychic Energy")];
        let g = position(attacker("ASC", "8", &off_type)).game();
        assert!(g.legal(ATTACK_0));
        assert!(!g.legal(ATTACK_1));
    }

    #[test]
    fn push_down_has_the_opponent_choose_after_damage() {
        let energies = [card("Grass Energy"), card("Water Energy")];
        let mut board = attacker("MEG", "9", &energies);
        let mut solo = position(board).game();
        solo.act(ATTACK_0);
        assert_eq!(solo.damage(OPP), 50);
        board[OPP_BENCH] = basic("Smoliv");
        board[OPP_BENCH + 1] = slot_card(by_printing("TWM", "20"), &[]);
        let mut g = position(board).game();
        g.act(ATTACK_0);
        assert_eq!(g.damage(OPP), 50);
        g.act_p1(target(OPP_BENCH + 1));
        assert_eq!(g.slot_def(OPP), Some(pid("TWM", "20")));
        assert_eq!(g.damage(OPP_BENCH + 1), 50);
    }

    #[test]
    fn nutrients_heals_one_friendly_target_and_tackle_deals_damage() {
        let energies = [card("Grass Energy"); 2];
        let mut board = attacker("DRI", "22", &energies);
        board[0].damage = 60;
        board[1] = basic("Smoliv");
        board[1].damage = 20;
        for (slot, expected) in [(0, (20, 20)), (1, (60, 0))] {
            let mut g = position(board).game();
            g.act(ATTACK_0);
            assert!(!g.legal(target(OPP)));
            g.act(target(slot));
            assert_eq!((g.damage(0), g.damage(1)), expected);
        }
        let mut g = position(board).game();
        g.act(ATTACK_1);
        assert_eq!(g.damage(OPP), 40);
    }

    #[test]
    fn oil_salvo_and_cursed_drop_commit_all_picks_and_respect_bench_protection() {
        let energy = [card("Grass Energy")];
        for (set, num, picks, per_pick) in [("DRI", "207", 6, 20), ("TWM", "22", 4, 10)] {
            let mut board = attacker(set, num, &energy);
            board[OPP] = basic("Binacle"); // Grass weakness
            board[OPP_BENCH] = slot_card(by_printing("TWM", "171"), &[]);
            board[OPP_BENCH + 1] = basic("Latias ex");
            let mut g = position(board).game();
            g.act(ATTACK_0);
            for i in 0..picks {
                assert!(!g.legal(Action::Done));
                assert_eq!(g.damage(OPP), 0);
                g.act(target([OPP, OPP_BENCH, OPP_BENCH + 1][i % 3]));
            }
            assert_eq!(g.damage(OPP), 2 * per_pick);
            assert_eq!(g.damage(OPP_BENCH), 0);
            assert_eq!(g.damage(OPP_BENCH + 1), (picks / 3) as u16 * per_pick);
        }
        let mut board = attacker("TWM", "20", &energy);
        board[OPP] = slot_card(by_printing("TWM", "20"), &[]);
        let mut g = position(board).game();
        g.act(ATTACK_0);
        assert_eq!(g.damage(OPP), 10);
    }

    #[test]
    fn aroma_shot_clears_the_attackers_poison_before_checkup() {
        let energies = [card("Psychic Energy"); 3];
        let mut board = attacker("DRI", "23", &energies);
        board[0].special_conditions = COND_POISONED;
        let mut g = position(board).game();
        g.act(ATTACK_1);
        assert_eq!(
            (g.damage(OPP), g.damage(0), g.slot(0).special_conditions),
            (160, 0, 0)
        );
    }

    #[test]
    fn solar_transfer_requires_a_basic_grass_and_a_distinct_recipient_on_each_use() {
        let grass = card("Grass Energy");
        let prism = card("Prism Energy");
        let water = card("Water Energy");
        let basic_grass = [grass];
        let decoys = [prism, water];
        let mixed = [prism, grass, water];
        let mut board = attacker("MEP", "13", &basic_grass);
        let ability = Action::UseAbility { slot: 0 };
        assert!(!position(board).game().legal(ability)); // No second friendly host.
        board[0].attached_energy = &[];
        board[1] = slot("Smoliv", &decoys);
        assert!(!position(board).game().legal(ability)); // Prism supplies Grass on a Basic.
        board[1].attached_energy = &mixed;
        board[2] = basic("Buneary");
        let mut g = position(board).game();
        for (from, to) in [(1, 2), (2, 0)] {
            g.act(ability);
            assert_eq!(g.legal_actions(), [target(from)]);
            g.act(target(from));
            assert_eq!(g.legal_actions(), [choose_card(grass)]);
            g.act(choose_card(grass));
            assert!(!g.legal(target(from)) && !g.legal(target(OPP)));
            g.act(target(to));
            assert!(g.energy(to).contains(&grass.0));
        }
        assert_eq!(g.energy(1), sorted(vec![prism.0, water.0]));
        assert_eq!(g.energy(0), [grass.0]);
        // The Ability also works while the Mega itself is on the Bench.
        board.swap(0, 2);
        assert!(position(board).game().legal(Action::UseAbility { slot: 2 }));
    }

    #[test]
    fn jungle_dump_heals_only_the_mega_and_needs_four_grass() {
        let energy = [card("Grass Energy"); 4];
        let mut board = attacker("MEG", "155", &energy);
        board[0].damage = 50;
        board[1] = basic("Smoliv");
        board[1].damage = 20;
        board[OPP] = slot_card(by_printing("DRI", "23"), &[]);
        let mut g = position(board).game();
        g.act(ATTACK_0);
        assert_eq!((g.damage(OPP), g.damage(0), g.damage(1)), (240, 20, 20));
        board[0].attached_energy = &energy[..3];
        assert!(!position(board).game().legal(ATTACK_0));
    }

    #[test]
    fn spill_the_tea_counts_chosen_grass_providing_cards_across_hosts() {
        let grass = card("Grass Energy");
        let water = card("Water Energy");
        let prism = card("Prism Energy");
        let active = [grass, water, prism]; // Prism is Colorless on an Evolution.
        let bench = [grass, prism]; // Prism provides Grass on a Basic.
        let mut board = attacker("TWM", "22", &active);
        board[1] = slot("Smoliv", &bench);
        board[2] = basic("Buneary");
        board[OPP] = slot_card(by_printing("DRI", "23"), &[]);
        for n in 0..=3 {
            let mut g = position(board).game();
            g.act(ATTACK_1);
            assert!(!g.legal(target(2)));
            if n >= 1 {
                g.act(target(1));
                g.act(choose_card(prism));
            }
            if n >= 2 {
                g.act(target(0));
            }
            if n == 3 {
                g.act(target(1));
            } else {
                g.act(Action::Done);
            }
            assert_eq!(g.damage(OPP), n * 70);
            assert_eq!(g.view().own_discard.len(), usize::from(n));
            assert!(g.energy(0).contains(&water.0) && g.energy(0).contains(&prism.0));
        }
    }

    #[test]
    fn re_brew_counts_only_basic_grass_and_recycles_it_even_if_target_is_protected() {
        let grass = card("Grass Energy");
        let other = [card("Prism Energy"), card("Water Energy")];
        let active = [other[1]];
        let mut board = attacker("TWM", "189", &active);
        board[OPP_BENCH] = slot_card(by_printing("TWM", "20"), &[]);
        for (slot, damage) in [(OPP, 40), (OPP_BENCH, 0)] {
            let mut pos = position(board);
            pos.discard[0] = vec![grass, other[0], other[1], grass];
            let mut g = pos.game();
            let deck_size = g.view().own_deck_len;
            g.act(ATTACK_0);
            g.act(target(slot));
            for _ in 0..2 {
                assert_eq!(g.legal_actions(), [choose_card(grass)]);
                g.act(choose_card(grass));
            }
            g.shuffle();
            assert_eq!(g.damage(slot), damage);
            assert_eq!(g.view().own_deck_len, deck_size + 2);
            assert_eq!(
                sorted(g.view().own_discard),
                sorted(other.map(|c| c.0).to_vec())
            );
        }
        let mut pos = position(board);
        pos.discard[0] = other.to_vec();
        let mut g = pos.game();
        g.act(ATTACK_0);
        assert_eq!(g.view().active_seat, Seat::P1);
        assert_eq!(g.damage(OPP), 0);
    }

    #[test]
    fn matcha_splash_heals_every_friendly_creature() {
        let energy = [card("Grass Energy"), card("Water Energy")];
        let mut board = attacker("TWM", "210", &energy);
        board[0].damage = 50;
        board[1] = basic("Smoliv");
        board[1].damage = 10;
        board[OPP].damage = 10;
        let mut g = position(board).game();
        g.act(ATTACK_1);
        assert_eq!((g.damage(0), g.damage(1), g.damage(OPP)), (20, 0, 130));
    }

    #[test]
    fn cacturne_snipes_with_active_weakness_and_counts_live_opposing_abilities() {
        let energy = [card("Grass Energy")];
        let mut board = attacker("DLR", "5", &energy);
        board[OPP] = basic("Binacle");
        board[OPP_BENCH] = basic("Binacle");
        for (slot, damage) in [(OPP, 60), (OPP_BENCH, 30)] {
            let mut g = position(board).game();
            g.act(ATTACK_0);
            g.act(target(slot));
            assert_eq!(g.damage(slot), damage);
        }
        board[OPP] = slot_card(by_printing("DRI", "23"), &[]);
        board[1] = basic("Latias ex");
        board[OPP_BENCH] = basic("Latias ex");
        board[OPP_BENCH + 1] = slot("Noctowl", &[]);
        for (stadium, damage) in [(None, 110), (Some(by_printing("DRI", "180")), 60)] {
            let mut pos = position(board);
            pos.stadium = stadium.map(|card| (card, Seat::P0));
            let mut g = pos.game();
            g.act(ATTACK_1);
            assert_eq!(g.damage(OPP), damage);
        }
    }

    #[test]
    fn expelling_tornado_preserves_three_and_shuffles_the_other_stacks() {
        let energy = [card("Grass Energy")];
        let mut board = attacker("TEF", "163", &energy);
        for slot in &mut board[OPP_BENCH..OPP_BENCH + 3] {
            *slot = basic("Buneary");
        }
        let mut three = position(board).game();
        three.act(ATTACK_0);
        assert_eq!(three.view().active_seat, Seat::P1);
        let under = [card("Smoliv")];
        let tool = [card("Air Balloon")];
        let bounced = OPP_BENCH + 3;
        board[bounced] = slot("Dolliv", &energy);
        board[bounced].under_evolutions = &under;
        board[bounced].attached_tools = &tool;
        let mut g = position(board).game();
        let deck_size = g.opp_view().own_deck_len;
        g.act(ATTACK_0);
        for s in OPP_BENCH..OPP_BENCH + 3 {
            assert!(!g.legal(target(OPP)));
            g.act(target(s));
        }
        g.shuffle();
        assert_eq!(g.slot_def(bounced), None);
        assert_eq!(g.opp_view().own_deck_len, deck_size + 3); // Four cards returned, then P1 drew.
        for s in OPP_BENCH..OPP_BENCH + 3 {
            assert_eq!(g.slot_def(s), Some(id("Buneary")));
        }
    }

    #[test]
    fn energy_loop_returns_the_chosen_attachment_to_hand() {
        let energy = [card("Grass Energy"), card("Water Energy")];
        let mut g = position(attacker("TEF", "5", &energy)).game();
        g.act(ATTACK_1);
        assert_eq!(g.damage(OPP), 140);
        assert!(!g.legal(Action::Done));
        g.act(choose_card(energy[1]));
        assert_eq!(g.energy(0), [energy[0].0]);
        assert_eq!(g.view().own_hand, [energy[1].0]);
    }
}
