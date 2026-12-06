//! Wave 6i Colorless, Water, and Psychic tail printings.

use crate::author::{AbilityDraft, CardDraft, attack, cost_c, plain_attack, prog, trigger};
use crate::{PrintingAlias, StandardCardEntry, alias, verified};
use prizeline_core::bytecode::{
    AttackerAction, DamageScale, HitKind, HostLockKind, SlotTarget, TargetedHits,
};
use prizeline_core::{
    BoardFilter, COND_BURNED, CardFilter, Condition, Element, EnergyCost, PassiveEffect, PickZone,
    RelSeat, TriggerKind,
};
use prizeline_dsl::{
    BuildError, CardSupertype, CreatureStage, EffectCategory as Effect, ElementType,
};

const BASIC: StandardCardEntry = StandardCardEntry {
    canonical_name: "",
    canonical_set: "",
    canonical_number: "",
    supertype: CardSupertype::Creature,
    stage: Some(CreatureStage::Basic),
    trainer_kind: None,
    energy_kind: None,
    element: Some(ElementType::Colorless),
    hp: 0,
    prize_value: 1,
    trait_mask: 0,
    has_rule_box: false,
    is_ace_spec: false,
    is_tera: false,
    categories: &[Effect::ActiveAttackDamage],
    provenance: verified("", ""),
};

pub(super) const ENTRIES: &[StandardCardEntry] = &[
    StandardCardEntry {
        canonical_name: "Cinccino ex",
        canonical_set: "CRI",
        canonical_number: "73",
        stage: Some(CreatureStage::Stage1),
        hp: 240,
        prize_value: 2,
        has_rule_box: true,
        categories: &[Effect::ActiveAttackDamage, Effect::CoinFlipChance],
        provenance: verified(
            "https://limitlesstcg.com/cards/CRI/73",
            "Smooth Coat checks each incoming attack-damage event and cancels the damage on heads. Energized Slap counts units of every Energy type at 40 damage per unit. CRI 105 and 119 share this printing's mechanics.",
        ),
        ..BASIC
    },
    StandardCardEntry {
        canonical_name: "Heatran",
        canonical_set: "TWM",
        canonical_number: "123",
        element: Some(ElementType::Metal),
        hp: 140,
        categories: &[
            Effect::ActiveAttackDamage,
            Effect::EnergyRemoval,
            Effect::ReactiveTrigger,
            Effect::ApplySpecialCondition,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/TWM/123",
            "An opposing attack that damages an Active Heatran burns its attacker, including on a knockout. Steel Burst consumes every attached card providing Metal and scores 50 per card.",
        ),
        ..BASIC
    },
    StandardCardEntry {
        canonical_name: "Slakoth",
        canonical_set: "SSP",
        canonical_number: "145",
        hp: 60,
        categories: &[Effect::PlayRestrictionLock],
        provenance: verified(
            "https://limitlesstcg.com/cards/SSP/145",
            "Take It Easy removes up to six damage counters from its user and prevents that user from retreating on its next turn. SSP 212 is the alternate art.",
        ),
        ..BASIC
    },
    StandardCardEntry {
        canonical_name: "Vigoroth",
        canonical_set: "SSP",
        canonical_number: "146",
        stage: Some(CreatureStage::Stage1),
        hp: 90,
        provenance: verified(
            "https://limitlesstcg.com/cards/SSP/146",
            "Slakoth evolves into this Stage 1. Slashing Claw hits the opposing Active for 50 at a cost of two Colorless.",
        ),
        ..BASIC
    },
    StandardCardEntry {
        canonical_name: "Slaking ex",
        canonical_set: "SSP",
        canonical_number: "147",
        stage: Some(CreatureStage::Stage2),
        hp: 340,
        prize_value: 2,
        has_rule_box: true,
        categories: &[
            Effect::PlayRestrictionLock,
            Effect::ActiveAttackDamage,
            Effect::EnergyRemoval,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/SSP/147",
            "Born to Slack restricts attacks to opponents with an ex or V on the field. Great Swing hits for 280, then the attacker discards one of its Energy. SSP 227 has the same mechanics.",
        ),
        ..BASIC
    },
    StandardCardEntry {
        canonical_name: "Smoochum",
        canonical_set: "SSP",
        canonical_number: "75",
        element: Some(ElementType::Psychic),
        hp: 30,
        categories: &[Effect::DeckSearchAndShuffle],
        provenance: verified(
            "https://limitlesstcg.com/cards/SSP/75",
            "Delightful Kiss requires no Energy. Select zero, one or two basic Psychic Energy from the deck for a single friendly benched recipient, then shuffle.",
        ),
        ..BASIC
    },
    StandardCardEntry {
        canonical_name: "Kyurem",
        canonical_set: "SFA",
        canonical_number: "47",
        element: Some(ElementType::Dragon),
        hp: 130,
        categories: &[
            Effect::ContinuousStatModifier,
            Effect::BenchSnipeDamage,
            Effect::EnergyRemoval,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/SFA/47",
            "Plasma Bane replaces Trifrost's cost with one Colorless while a Colress-named card is in the opposing discard. Discard the user's entire Energy attachment pile, then deal 110 to each of three distinct opposing targets (all available if fewer).",
        ),
        ..BASIC
    },
    StandardCardEntry {
        canonical_name: "Dewgong",
        canonical_set: "POR",
        canonical_number: "19",
        stage: Some(CreatureStage::Stage1),
        element: Some(ElementType::Water),
        hp: 130,
        categories: &[Effect::ActiveAttackDamage],
        provenance: verified(
            "https://limitlesstcg.com/cards/POR/19",
            "Evolves from Seel. Wash Out repeatedly moves one Water-providing Energy from a Benched ally to the owner's Active creature when a valid transfer exists. Two Water deal 60.",
        ),
        ..BASIC
    },
    StandardCardEntry {
        canonical_name: "Azumarill ex",
        canonical_set: "ASC",
        canonical_number: "84",
        stage: Some(CreatureStage::Stage1),
        element: Some(ElementType::Psychic),
        hp: 270,
        prize_value: 2,
        has_rule_box: true,
        categories: &[Effect::ActiveAttackDamage],
        provenance: verified(
            "https://limitlesstcg.com/cards/ASC/84",
            "Evolves from Marill. Bubble Gathering repeatedly moves one Energy card from another friendly creature to this host when a valid transfer exists. Three Colorless deal 60 plus 40 per Psychic Energy unit attached to this host.",
        ),
        ..BASIC
    },
];

pub(super) const PRINTING_ALIASES: &[PrintingAlias] = &[
    alias("CRI", "105", "CRI", "73"),
    alias("CRI", "119", "CRI", "73"),
    alias("SSP", "212", "SSP", "145"),
    alias("SSP", "227", "SSP", "147"),
];

pub(super) fn author_card(entry: &StandardCardEntry) -> Option<Result<CardDraft, BuildError>> {
    use Element::{Darkness, Fighting, Fire, Grass, Metal, Psychic, Water};
    let build = || -> Result<Option<CardDraft>, BuildError> {
        Ok(Some(match (entry.canonical_set, entry.canonical_number) {
            ("CRI", "73") => CardDraft {
                evolves_from: Some("Minccino"),
                weakness: Some(Fighting),
                retreat: 1,
                passive: PassiveEffect::CoinFlipPreventAttackDamage,
                attacks: vec![attack(cost_c(1), 0, |b| {
                    b.deal_scaled_damage(0, 40, DamageScale::HostEnergyOfElement(None), false);
                })?],
                ..CardDraft::default()
            },
            ("TWM", "123") => CardDraft {
                weakness: Some(Fire),
                resistance: Some(Grass),
                retreat: 4,
                trigger: Some(trigger(
                    TriggerKind::OnActiveDamagedByOppAttack,
                    false,
                    None,
                    |b| {
                        b.act_on_attacker(AttackerAction::ApplyCondition(COND_BURNED));
                    },
                )?),
                attacks: vec![attack(EnergyCost::single(Metal, 1, 2), 0, |b| {
                    b.move_host_energy(
                        0,
                        u8::MAX,
                        CardFilter::EnergyProviding(Metal),
                        false,
                        false,
                    )
                    .deal_scaled_damage(0, 50, DamageScale::LastCount, false);
                })?],
                ..CardDraft::default()
            },
            ("SSP", "145") => CardDraft {
                weakness: Some(Fighting),
                retreat: 2,
                attacks: vec![attack(cost_c(1), 0, |b| {
                    b.heal_active(60).apply_slot_lock(
                        SlotTarget::Host,
                        HostLockKind::CantRetreatOppActive,
                        3,
                    );
                })?],
                ..CardDraft::default()
            },
            ("SSP", "146") => CardDraft {
                evolves_from: Some("Slakoth"),
                weakness: Some(Fighting),
                retreat: 2,
                attacks: vec![plain_attack(cost_c(2), 50)?],
                ..CardDraft::default()
            },
            ("SSP", "147") => CardDraft {
                evolves_from: Some("Vigoroth"),
                weakness: Some(Fighting),
                retreat: 4,
                // The Standard pool's rule-box creatures are exactly its ex creatures.
                passive: PassiveEffect::RequireRelativeBoardCountToAttack {
                    seat: RelSeat::Opponent,
                    filter: BoardFilter::RuleBox,
                    min: 1,
                },
                attacks: vec![attack(cost_c(2), 280, |b| {
                    b.deal_active_damage(280).discard_host_energy_by_units(1);
                })?],
                ..CardDraft::default()
            },
            ("SSP", "75") => CardDraft {
                weakness: Some(Darkness),
                resistance: Some(Fighting),
                attacks: vec![attack(cost_c(0), 0, |b| {
                    b.attach_all_to_one_chosen_slot(
                        CardFilter::BasicEnergyOfElement(Psychic),
                        2,
                        BoardFilter::BenchOnly,
                    );
                })?],
                ..CardDraft::default()
            },
            ("SFA", "47") => {
                // The first definition index plus one identifies all printings with this name.
                let colress = crate::worlds_2026::card_def_id("Colress's Tenacity")
                    .expect("registered Colress Supporter");
                CardDraft {
                    retreat: 2,
                    passive_when: Some(Condition::HasZoneMatching {
                        seat: RelSeat::Opponent,
                        zone: PickZone::Discard,
                        filter: CardFilter::HasSpecies(colress.0 + 1),
                        min: 1,
                    }),
                    passive: PassiveEffect::AttackCostOverride {
                        attack_slot: 0,
                        cost: cost_c(1),
                    },
                    attacks: vec![attack(EnergyCost::dual(Water, 2, Metal, 2, 1), 0, |b| {
                        b.move_host_energy(
                            0,
                            u8::MAX,
                            CardFilter::AnyEnergy,
                            false,
                            false,
                        )
                        .targeted_hits(TargetedHits {
                            seat: RelSeat::Opponent,
                            filter: BoardFilter::Any,
                            picks: 3,
                            distinct: true,
                            all_matching: false,
                            per_slot_coin: false,
                            base: 110,
                            per_unit: 0,
                            scale: DamageScale::None,
                            kind: HitKind::Damage {
                                apply_wr: true,
                                ignore_effects: false,
                            },
                        });
                    })?],
                    ..CardDraft::default()
                }
            }
            ("POR", "19") => CardDraft {
                evolves_from: Some("Seel"),
                weakness: Some(Element::Lightning),
                retreat: 2,
                ability: Some(AbilityDraft {
                    named_group_bit: None,
                    unlimited_per_turn: true,
                    requires_opp_ko_last_turn: false,
                    program: prog(|b| {
                        let energy = CardFilter::EnergyProviding(Water);
                        b.precondition(Condition::CanMoveEnergy {
                            src: BoardFilter::BenchOnly,
                            dst: BoardFilter::ActiveOnly,
                            energy,
                        })
                        .move_energy_between(
                            BoardFilter::BenchOnly,
                            BoardFilter::ActiveOnly,
                            energy,
                            1,
                        );
                    })?,
                }),
                attacks: vec![plain_attack(EnergyCost::single(Water, 2, 0), 60)?],
                ..CardDraft::default()
            },
            ("ASC", "84") => CardDraft {
                evolves_from: Some("Marill"),
                weakness: Some(Metal),
                retreat: 2,
                ability: Some(AbilityDraft {
                    named_group_bit: None,
                    unlimited_per_turn: true,
                    requires_opp_ko_last_turn: false,
                    program: prog(|b| {
                        let energy = CardFilter::AnyEnergy;
                        b.precondition(Condition::CanMoveEnergy {
                            src: BoardFilter::Any,
                            dst: BoardFilter::HostOnly,
                            energy,
                        })
                        .move_energy_between(BoardFilter::Any, BoardFilter::HostOnly, energy, 1);
                    })?,
                }),
                attacks: vec![attack(cost_c(3), 60, |b| {
                    b.deal_scaled_damage(
                        60,
                        40,
                        DamageScale::HostEnergyOfElement(Some(Psychic)),
                        false,
                    );
                })?],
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
    use crate::test_harness::*;
    use prizeline_core::{Action, COND_CONFUSED, Phase, Stage};

    #[test]
    fn verified_printings_stats_costs_and_evolution_links() {
        use Element::{Colorless, Darkness, Dragon, Fighting, Fire, Grass, Metal, Psychic, Water};
        assert_shard_verified(ENTRIES, PRINTING_ALIASES);
        let pool = crate::compile_standard_card_pool().unwrap();
        let expected = [
            (
                "Cinccino ex",
                Stage::Stage1,
                Some("Minccino"),
                Colorless,
                240,
                Some(Fighting),
                None,
                1,
                2,
                cost_c(1),
            ),
            (
                "Heatran",
                Stage::Basic,
                None,
                Metal,
                140,
                Some(Fire),
                Some(Grass),
                4,
                1,
                EnergyCost::single(Metal, 1, 2),
            ),
            (
                "Slakoth",
                Stage::Basic,
                None,
                Colorless,
                60,
                Some(Fighting),
                None,
                2,
                1,
                cost_c(1),
            ),
            (
                "Vigoroth",
                Stage::Stage1,
                Some("Slakoth"),
                Colorless,
                90,
                Some(Fighting),
                None,
                2,
                1,
                cost_c(2),
            ),
            (
                "Slaking ex",
                Stage::Stage2,
                Some("Vigoroth"),
                Colorless,
                340,
                Some(Fighting),
                None,
                4,
                2,
                cost_c(2),
            ),
            (
                "Smoochum",
                Stage::Basic,
                None,
                Psychic,
                30,
                Some(Darkness),
                Some(Fighting),
                0,
                1,
                cost_c(0),
            ),
            (
                "Kyurem",
                Stage::Basic,
                None,
                Dragon,
                130,
                None,
                None,
                2,
                1,
                EnergyCost::dual(Water, 2, Metal, 2, 1),
            ),
            (
                "Dewgong",
                Stage::Stage1,
                Some("Seel"),
                Water,
                130,
                Some(Element::Lightning),
                None,
                2,
                1,
                EnergyCost::single(Water, 2, 0),
            ),
            (
                "Azumarill ex",
                Stage::Stage1,
                Some("Marill"),
                Psychic,
                270,
                Some(Metal),
                None,
                2,
                2,
                cost_c(3),
            ),
        ];
        assert_eq!(ENTRIES.len(), expected.len());
        for (name, stage, parent, element, hp, weak, resist, retreat, prizes, cost) in expected {
            let def = &pool.card_defs[usize::from(id(name).0)];
            assert_eq!(def.stage, Some(stage), "{name}");
            assert_eq!(
                def.evolves_from_species,
                parent.map(|p| pool.card_defs[usize::from(id(p).0)].species_id)
            );
            assert_eq!(
                (
                    def.element,
                    def.hp,
                    def.weakness,
                    def.resistance,
                    def.retreat_cost
                ),
                (element, hp, weak, resist, retreat),
                "{name}"
            );
            assert_eq!(
                (
                    def.prize_value,
                    def.has_rule_box,
                    def.trait_mask,
                    def.is_tera,
                    def.is_ace_spec
                ),
                (prizes, prizes == 2, 0, false, false),
                "{name}"
            );
            assert_eq!(def.attacks[0].unwrap().cost, cost, "{name}");
            assert!(def.attacks[1].is_none());
        }
        for (set, variant, base) in [
            ("CRI", "105", "73"),
            ("CRI", "119", "73"),
            ("SSP", "212", "145"),
            ("SSP", "227", "147"),
        ] {
            assert_eq!(pid(set, variant), pid(set, base));
        }
        // The name-based condition in Plasma Bane covers every printing in this pool.
        for entry in crate::all_standard_cards() {
            assert_eq!(
                entry.canonical_name.contains("Colress"),
                entry.canonical_name == "Colress's Tenacity"
            );
        }
    }

    #[test]
    fn cinccino_counts_energy_units_and_its_coin_prevents_only_damage() {
        let energy = [card("Ignition Energy")];
        let mut pos = Position::on(board_with("Minccino", "Mega Kangaskhan ex"));
        pos.board[0].attached_energy = &energy;
        pos.hand[0].push(by_printing("CRI", "119"));
        let mut game = pos.game();
        game.act(Action::Evolve {
            def_id: id("Cinccino ex"),
            slot: 0,
        });
        game.act(ATTACK_0);
        assert_eq!(game.damage(OPP), 120);

        let psychic = [card("Psychic Energy"); 2];
        let mut pos = Position::on(board_with("Munkidori", "Cinccino ex"));
        let minccino = [card("Minccino")];
        pos.board[OPP].under_evolutions = &minccino;
        pos.board[0].attached_energy = &psychic;
        for heads in [true, false] {
            let mut game = pos.game();
            game.act(ATTACK_0);
            game.flip(heads);
            assert_eq!(game.damage(OPP), if heads { 0 } else { 60 });
            assert_eq!(game.slot(OPP).special_conditions, COND_CONFUSED);
        }
    }

    #[test]
    fn heatran_discards_all_metal_providers_and_keeps_off_type_energy() {
        let energy = cards(&[
            "Metal Energy",
            "Prism Energy",
            "Fire Energy",
            "Metal Energy",
        ]);
        let mut pos = Position::on(board_with("Heatran", "Mega Kangaskhan ex"));
        pos.board[0].attached_energy = &energy;
        let mut game = pos.game();
        game.act(ATTACK_0);
        assert_eq!(game.damage(OPP), 150);
        assert_eq!(game.energy(0), [id("Fire Energy")]);
        assert_eq!(
            sorted(game.view().own_discard),
            sorted(vec![
                id("Metal Energy"),
                id("Metal Energy"),
                id("Prism Energy")
            ])
        );
        let fire = [card("Fire Energy"); 3];
        pos.board[0].attached_energy = &fire;
        assert!(!pos.game().legal(ATTACK_0));
    }

    #[test]
    fn heatran_burns_the_attacker_even_on_a_knockout() {
        let energy = [card("Water Energy"); 2];
        for initial_damage in [0, 90] {
            let mut pos = Position::on(board_with("Vigoroth", "Heatran"));
            let slakoth = [card("Slakoth")];
            pos.board[0].under_evolutions = &slakoth;
            pos.board[0].attached_energy = &energy;
            pos.board[OPP].damage = initial_damage;
            pos.board[OPP_BENCH] = basic("Slakoth");
            let mut game = pos.game();
            game.act(ATTACK_0);
            assert_ne!(game.slot(0).special_conditions & COND_BURNED, 0);
            if initial_damage == 0 {
                game.flip(false);
                assert_eq!(game.damage(0), 20);
                assert_eq!(game.damage(OPP), 50);
            } else {
                assert!(game.view().opp_discard.contains(&id("Heatran")));
            }
        }
    }

    #[test]
    fn slakoth_heals_and_locks_its_own_retreat_until_after_the_next_own_turn() {
        let energy = [card("Water Energy"); 2];
        let mut pos = Position::on(board_with("Slakoth", "Heatran"));
        pos.board[0].attached_energy = &energy;
        pos.board[1] = basic("Smoochum");
        pos.hand[0] = cards(&["Vigoroth", "Slaking ex"]);
        let cape = [card("Hero's Cape")];
        pos.board[0].attached_tools = &cape;
        let retreat = Action::Retreat { bench_slot: 1 };
        for initial_damage in [0u16, 50, 80] {
            pos.board[0].damage = initial_damage;
            let mut game = pos.game();
            assert!(game.legal(retreat));
            game.act(ATTACK_0);
            assert_eq!(game.damage(0), initial_damage.saturating_sub(60));
            assert_eq!(game.damage(OPP), 0);
            game.act(Action::EndTurn);
            assert!(!game.legal(retreat));
            let mut evolved = game.fork();
            assert!(!evolved.legal(Action::Evolve {
                def_id: id("Slaking ex"),
                slot: 0
            }));
            evolved.act(Action::Evolve {
                def_id: id("Vigoroth"),
                slot: 0,
            });
            assert!(evolved.legal(retreat));
            game.act(Action::EndTurn);
            game.act(Action::EndTurn);
            assert!(game.legal(retreat));
        }
    }

    #[test]
    fn slaking_checks_the_opponents_entire_board_and_discards_one_chosen_energy() {
        let energy = cards(&["Metal Energy", "Water Energy"]);
        let mut pos = Position::on(board_with("Vigoroth", "Kyurem"));
        let slakoth = [card("Slakoth")];
        pos.board[0].under_evolutions = &slakoth;
        pos.board[0].attached_energy = &energy;
        pos.board[1] = basic("Cinccino ex");
        pos.hand[0].push(by_printing("SSP", "227"));
        let evolve = Action::Evolve {
            def_id: id("Slaking ex"),
            slot: 0,
        };
        let mut game = pos.game();
        game.act(evolve);
        assert!(!game.legal(ATTACK_0));
        pos.stadium = Some((card("Team Rocket's Watchtower"), prizeline_core::Seat::P1));
        let mut game = pos.game();
        game.act(evolve);
        assert!(
            game.legal(ATTACK_0),
            "suppressing Born to Slack lifts the restriction"
        );
        pos.stadium = None;
        pos.board[OPP_BENCH] = basic("Mega Kangaskhan ex");
        let mut game = pos.game();
        game.act(evolve);
        assert!(game.legal(ATTACK_0));
        pos.board.swap(OPP, OPP_BENCH);
        let mut game = pos.game();
        game.act(evolve);
        game.act(ATTACK_0);
        assert!(!game.legal(Action::Done));
        game.act(choose("Metal Energy"));
        assert_eq!(game.damage(OPP), 280);
        assert_eq!(game.energy(0), [id("Water Energy")]);
        assert_eq!(game.view().own_discard, [id("Metal Energy")]);
    }

    #[test]
    fn smoochum_commits_zero_one_or_two_basic_psychic_to_one_benched_target() {
        let mut pos = Position::on(board_with("Smoochum", "Kyurem"));
        pos.board[1] = basic("Heatran");
        pos.board[2] = basic("Slakoth");
        pos.deck[0] = cards(&[
            "Metal Energy",
            "Prism Energy",
            "Psychic Energy",
            "Psychic Energy",
        ]);
        pos.filler = card("Fire Energy");
        for n in 0..=2 {
            let mut game = pos.game();
            let before = game.view().own_deck_len;
            game.act(ATTACK_0);
            for i in 0..2 {
                assert!(!game.legal(choose("Metal Energy")));
                assert!(!game.legal(choose("Prism Energy")));
                game.act(if i < n {
                    choose("Psychic Energy")
                } else {
                    Action::Done
                });
            }
            if n > 0 {
                assert_eq!(game.legal_actions(), [target(1), target(2)]);
                game.act(target(2));
            }
            game.shuffle();
            assert_eq!(game.view().own_deck_len as usize, before as usize - n);
            assert_eq!(game.energy(2), vec![id("Psychic Energy"); n]);
            assert!(game.energy(0).is_empty() && game.energy(1).is_empty());
        }
        pos.board[1..=2].fill(Default::default());
        let mut game = pos.game();
        game.act(ATTACK_0);
        assert_eq!(game.state.phase(), Phase::AwaitChance);
        game.shuffle();
        assert!(game.energy(0).is_empty());
    }

    #[test]
    fn kyurem_requires_the_right_discard_or_full_cost_and_hits_distinct_targets() {
        let water = card("Water Energy");
        let metal = card("Metal Energy");
        let full = [water, water, metal, metal, card("Fire Energy")];
        let mut pos = Position::on(board_with("Kyurem", "Mega Kangaskhan ex"));
        pos.board[0].attached_energy = &full[..1];
        pos.discard[0].push(card("Colress's Tenacity"));
        pos.hand[1].push(card("Colress's Tenacity"));
        pos.discard[1].push(card("Boss's Orders"));
        assert!(!pos.game().legal(ATTACK_0));
        pos.discard[1].push(by_printing("SFA", "87"));
        pos.board[0].attached_energy = &[];
        assert!(!pos.game().legal(ATTACK_0));
        pos.board[0].attached_energy = &full[..1];
        let mut game = pos.game();
        game.act(ATTACK_0);
        game.act(target(OPP));
        assert_eq!(game.damage(OPP), 110);
        assert!(game.energy(0).is_empty());

        pos.discard[1].clear();
        pos.board[0].attached_energy = &full[..4];
        assert!(!pos.game().legal(ATTACK_0));
        let wrong = [water, water, water, water, metal];
        pos.board[0].attached_energy = &wrong;
        assert!(!pos.game().legal(ATTACK_0));
        pos.board[0].attached_energy = &full;
        pos.board[OPP_BENCH] = basic("Heatran");
        pos.board[OPP_BENCH + 1] = basic("Dragapult ex");
        pos.board[OPP_BENCH + 2] = basic("Kyurem");
        let mut game = pos.game();
        game.act(ATTACK_0);
        for slot in [OPP_BENCH, OPP_BENCH + 1] {
            game.act(target(slot));
            assert!(!game.legal(target(slot)) && !game.legal(Action::Done));
        }
        game.act(target(OPP));
        assert_eq!(game.damage(OPP), 110);
        assert_eq!(game.damage(OPP_BENCH), 110);
        assert_eq!(game.damage(OPP_BENCH + 1), 0, "Tera Bench protection");
        assert_eq!(game.damage(OPP_BENCH + 2), 0, "unchosen");
        assert_eq!(
            game.damage(0),
            0,
            "benched Heatran cannot burn the attacker"
        );
        assert!(game.energy(0).is_empty());
        assert_eq!(game.view().own_discard.len(), 1 + full.len());
    }
}
