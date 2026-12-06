//! Wave 4g Standard printings supported by the card VM.

use crate::{verified};
use crate::author::{CardDraft, ability, attack, cost_c, plain_attack};
use crate::{PrintingAlias, StandardCardEntry};
use prizeline_core::bytecode::HostLockKind;
use prizeline_core::{
    COND_PARALYZED, CardFilter, Condition, EffectKind, Element, EnergyCost,
    RelSeat::{Actor, Opponent},
};
use prizeline_dsl::{
    BuildError, CardSupertype, CreatureStage, EffectCategory, ElementType,
};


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
        canonical_name: "Rowlet",
        canonical_set: "SFA",
        canonical_number: "3",
        element: Some(ElementType::Grass),
        hp: 70,
        categories: &[
            EffectCategory::DrawCards,
            EffectCategory::ActiveAttackDamage,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/SFA/3",
            "One Colorless draws one card. One Grass deals 10 damage.",
        ),
        ..BASIC
    },
    StandardCardEntry {
        canonical_name: "Dartrix",
        canonical_set: "POR",
        canonical_number: "11",
        stage: Some(CreatureStage::Stage1),
        element: Some(ElementType::Grass),
        hp: 100,
        categories: &[
            EffectCategory::ActiveAttackDamage,
            EffectCategory::BenchSnipeDamage,
            EffectCategory::EnergyRemoval,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/POR/11",
            "One Grass deals 20. Three Colorless deal 90 to a chosen opposing creature, then discard every Energy attached to the attacker.",
        ),
        ..BASIC
    },
    StandardCardEntry {
        canonical_name: "Scatterbug",
        canonical_set: "POR",
        canonical_number: "7",
        element: Some(ElementType::Grass),
        hp: 40,
        categories: &[EffectCategory::ActiveAttackDamage],
        provenance: verified(
            "https://limitlesstcg.com/cards/POR/7",
            "One Grass deals 20 damage.",
        ),
        ..BASIC
    },
    StandardCardEntry {
        canonical_name: "Spewpa",
        canonical_set: "POR",
        canonical_number: "8",
        stage: Some(CreatureStage::Stage1),
        element: Some(ElementType::Grass),
        hp: 80,
        categories: &[EffectCategory::CoinFlipChance],
        provenance: verified(
            "https://limitlesstcg.com/cards/POR/8",
            "One Grass flips for protection. Heads shields the attacker from opposing attack damage and effects through the opponent's next turn.",
        ),
        ..BASIC
    },
    StandardCardEntry {
        canonical_name: "Vivillon",
        canonical_set: "POR",
        canonical_number: "9",
        stage: Some(CreatureStage::Stage2),
        element: Some(ElementType::Grass),
        hp: 120,
        categories: &[
            EffectCategory::HandShuffleDraw,
            EffectCategory::ActiveAttackDamage,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/POR/9",
            "Each copy can bottom the opponent's nonempty hand in random order once per turn, then the opponent draws four. One Grass deals 60, or 120 with a Stadium.",
        ),
        ..BASIC
    },
    StandardCardEntry {
        canonical_name: "Finizen",
        canonical_set: "TWM",
        canonical_number: "59",
        element: Some(ElementType::Water),
        hp: 70,
        categories: &[
            EffectCategory::ActiveAttackDamage,
            EffectCategory::PlayRestrictionLock,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/TWM/59",
            "One Water deals 30 and prevents the attacker from attacking on its next turn.",
        ),
        ..BASIC
    },
    StandardCardEntry {
        canonical_name: "Mareep",
        canonical_set: "CRI",
        canonical_number: "27",
        element: Some(ElementType::Lightning),
        hp: 70,
        categories: &[
            EffectCategory::ActiveAttackDamage,
            EffectCategory::CoinFlipChance,
            EffectCategory::ApplySpecialCondition,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/CRI/27",
            "Lightning plus Colorless deals 20, then heads inflicts Paralysis on the defender.",
        ),
        ..BASIC
    },
    StandardCardEntry {
        canonical_name: "Flaaffy",
        canonical_set: "CRI",
        canonical_number: "28",
        stage: Some(CreatureStage::Stage1),
        element: Some(ElementType::Lightning),
        hp: 90,
        categories: &[
            EffectCategory::ActiveAttackDamage,
            EffectCategory::PlayRestrictionLock,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/CRI/28",
            "Lightning plus Colorless deals 40 and bars the opponent from playing Items from hand for their next turn.",
        ),
        ..BASIC
    },
    StandardCardEntry {
        canonical_name: "Cacnea",
        canonical_set: "DLR",
        canonical_number: "4",
        element: Some(ElementType::Grass),
        hp: 70,
        categories: &[
            EffectCategory::CoinFlipChance,
            EffectCategory::ActiveAttackDamage,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/DLR/4",
            "One Colorless deals a single hit of 20 on heads or 10 on tails.",
        ),
        ..BASIC
    },
];

pub const PRINTING_ALIASES: &[PrintingAlias] = &[];

pub fn author_card(entry: &StandardCardEntry) -> Option<Result<CardDraft, BuildError>> {
    build(entry).transpose()
}

fn build(entry: &StandardCardEntry) -> Result<Option<CardDraft>, BuildError> {
    use Element::{Fighting, Fire, Grass, Lightning, Water};
    let grass = EnergyCost::single(Grass, 1, 0);
    let lightning_colorless = EnergyCost::single(Lightning, 1, 1);
    let draft = match (entry.canonical_set, entry.canonical_number) {
        ("SFA", "3") => CardDraft {
            weakness: Some(Fire),
            retreat: 1,
            attacks: vec![
                attack(cost_c(1), 0, |b| {
                    b.draw(Actor, 1);
                })?,
                plain_attack(grass, 10)?,
            ],
            ..CardDraft::default()
        },
        ("POR", "11") => CardDraft {
            evolves_from: Some("Rowlet"),
            weakness: Some(Fire),
            retreat: 2,
            attacks: vec![
                plain_attack(grass, 20)?,
                attack(cost_c(3), 90, |b| {
                    b.bench_snipe_damage(90).move_host_energy(
                        0,
                        u8::MAX,
                        CardFilter::AnyEnergy,
                        false,
                        false,
                    );
                })?,
            ],
            ..CardDraft::default()
        },
        ("POR", "7") => CardDraft {
            weakness: Some(Fire),
            retreat: 1,
            attacks: vec![plain_attack(grass, 20)?],
            ..CardDraft::default()
        },
        ("POR", "8") => CardDraft {
            evolves_from: Some("Scatterbug"),
            weakness: Some(Fire),
            retreat: 3,
            attacks: vec![attack(grass, 0, |b| {
                b.on_heads(|b| {
                    b.apply_host_lock(HostLockKind::PreventDamageAndEffects, 2);
                });
            })?],
            ..CardDraft::default()
        },
        ("POR", "9") => CardDraft {
            evolves_from: Some("Spewpa"),
            weakness: Some(Fire),
            retreat: 1,
            ability: Some(ability(None, false, |b| {
                b.precondition(Condition::HandNonEmpty(Opponent))
                    .shuffle_hand_to_bottom_deck(Opponent)
                    .when(Condition::LastCountPositive, |b| {
                        b.draw(Opponent, 4);
                    });
            })?),
            attacks: vec![attack(grass, 60, |b| {
                b.if_else(
                    Condition::StadiumInPlay,
                    |b| {
                        b.deal_active_damage(120);
                    },
                    |b| {
                        b.deal_active_damage(60);
                    },
                );
            })?],
            ..CardDraft::default()
        },
        ("TWM", "59") => CardDraft {
            weakness: Some(Lightning),
            retreat: 1,
            attacks: vec![attack(EnergyCost::single(Water, 1, 0), 30, |b| {
                b.deal_active_damage(30)
                    .apply_host_lock(HostLockKind::CantAttack, 3);
            })?],
            ..CardDraft::default()
        },
        ("CRI", "27") => CardDraft {
            weakness: Some(Fighting),
            retreat: 2,
            attacks: vec![attack(lightning_colorless, 20, |b| {
                b.deal_active_damage(20).on_heads(|b| {
                    b.apply_condition(Opponent, COND_PARALYZED);
                });
            })?],
            ..CardDraft::default()
        },
        ("CRI", "28") => CardDraft {
            evolves_from: Some("Mareep"),
            weakness: Some(Fighting),
            retreat: 2,
            attacks: vec![attack(lightning_colorless, 40, |b| {
                b.deal_active_damage(40)
                    .add_seat_lock(EffectKind::ItemLock, 2);
            })?],
            ..CardDraft::default()
        },
        ("DLR", "4") => CardDraft {
            weakness: Some(Fire),
            retreat: 2,
            attacks: vec![attack(cost_c(1), 10, |b| {
                b.coin_flip(
                    |b| {
                        b.deal_active_damage(20);
                    },
                    |b| {
                        b.deal_active_damage(10);
                    },
                );
            })?],
            ..CardDraft::default()
        },
        _ => return Ok(None),
    };
    Ok(Some(draft))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::CardVerificationStatus;
    use crate::test_harness::*;
    use crate::{PrintingId, compile_standard_card_pool, resolve_printing};
    use prizeline_core::{Action, Seat, SettledBoardSlot, Stage, active_slot};

    const TANK: &str = "Mega Kangaskhan ex";
    const GRASS: &str = "Grass Energy";
    const LIGHTNING: &str = "Lightning Energy";
    const WATER: &str = "Water Energy";

    // Each side has a second copy of its Active on the Bench without attachments.
    fn new_game(active: [&str; 2], attached: [&[&str]; 2], hands: [&[&str]; 2]) -> Game {
        let energy = attached.map(cards);
        let under = active.map(|name| match name {
            "Dartrix" => cards(&["Rowlet"]),
            "Spewpa" => cards(&["Scatterbug"]),
            "Vivillon" => cards(&["Spewpa", "Scatterbug"]),
            "Flaaffy" => cards(&["Mareep"]),
            _ => Vec::new(),
        });
        let mut board = empty_board();
        for (i, seat) in [Seat::P0, Seat::P1].into_iter().enumerate() {
            let slot = active_slot(seat);
            board[slot] = SettledBoardSlot {
                root: Some(card(active[i])),
                under_evolutions: &under[i],
                turn_entered: 1,
                ..Default::default()
            };
            board[slot + 1] = board[slot];
            board[slot].attached_energy = &energy[i];
        }
        let mut pos = Position::on(board);
        pos.run_seed = 1;
        pos.hand = hands.map(cards);
        pos.game()
    }

    #[test]
    fn verified_printings_compile_with_their_stats_lineages_and_attack_costs() {
        use Element::{Fighting, Fire, Grass, Lightning, Water};
        let pool = compile_standard_card_pool().unwrap();
        let grass = EnergyCost::single(Grass, 1, 0);
        let water = EnergyCost::single(Water, 1, 0);
        let lc = EnergyCost::single(Lightning, 1, 1);
        let cases = [
            (
                "SFA",
                "3",
                "Rowlet",
                70,
                Grass,
                Fire,
                1,
                Stage::Basic,
                None,
                vec![cost_c(1), grass],
            ),
            (
                "POR",
                "11",
                "Dartrix",
                100,
                Grass,
                Fire,
                2,
                Stage::Stage1,
                Some("Rowlet"),
                vec![grass, cost_c(3)],
            ),
            (
                "POR",
                "7",
                "Scatterbug",
                40,
                Grass,
                Fire,
                1,
                Stage::Basic,
                None,
                vec![grass],
            ),
            (
                "POR",
                "8",
                "Spewpa",
                80,
                Grass,
                Fire,
                3,
                Stage::Stage1,
                Some("Scatterbug"),
                vec![grass],
            ),
            (
                "POR",
                "9",
                "Vivillon",
                120,
                Grass,
                Fire,
                1,
                Stage::Stage2,
                Some("Spewpa"),
                vec![grass],
            ),
            (
                "TWM",
                "59",
                "Finizen",
                70,
                Water,
                Lightning,
                1,
                Stage::Basic,
                None,
                vec![water],
            ),
            (
                "CRI",
                "27",
                "Mareep",
                70,
                Lightning,
                Fighting,
                2,
                Stage::Basic,
                None,
                vec![lc],
            ),
            (
                "CRI",
                "28",
                "Flaaffy",
                90,
                Lightning,
                Fighting,
                2,
                Stage::Stage1,
                Some("Mareep"),
                vec![lc],
            ),
            (
                "DLR",
                "4",
                "Cacnea",
                70,
                Grass,
                Fire,
                2,
                Stage::Basic,
                None,
                vec![cost_c(1)],
            ),
        ];
        assert_eq!(ENTRIES.len(), cases.len());
        for (set, number, name, hp, element, weakness, retreat, stage, base, costs) in cases {
            let index = resolve_printing(&PrintingId::new(set, number)).unwrap();
            let entry = ENTRIES
                .iter()
                .find(|e| (e.canonical_set, e.canonical_number) == (set, number))
                .unwrap();
            assert_eq!(entry.canonical_name, name);
            assert_eq!(entry.provenance.status, CardVerificationStatus::Verified);
            assert_eq!(
                entry.provenance.ruling.source,
                format!("https://limitlesstcg.com/cards/{set}/{number}")
            );
            let def = &pool.card_defs[index];
            assert_eq!(
                (
                    def.hp,
                    def.element,
                    def.weakness,
                    def.resistance,
                    def.retreat_cost
                ),
                (hp, element, Some(weakness), None, retreat)
            );
            assert_eq!(
                (def.stage, def.evolves_from_species),
                (
                    Some(stage),
                    base.map(|n| pool.card_defs[id(n).0 as usize].species_id)
                )
            );
            assert_eq!(
                (
                    def.prize_value,
                    def.has_rule_box,
                    def.trait_mask,
                    def.is_tera
                ),
                (1, false, 0, false)
            );
            assert_eq!(
                def.attacks
                    .iter()
                    .flatten()
                    .map(|a| a.cost)
                    .collect::<Vec<_>>(),
                costs
            );
            assert_eq!(def.ability.is_some(), name == "Vivillon");
        }
    }

    #[test]
    fn draw_and_plain_attacks_use_the_printed_attack_slots() {
        let mut game = new_game(["Rowlet", TANK], [&[WATER], &[]], [&[]; 2]);
        assert!(!game.legal(Action::Attack { attack_idx: 1 }));
        game.act(Action::Attack { attack_idx: 0 });
        assert_eq!(game.view().own_hand, vec![id("Psychic Energy")]);
        assert_eq!(game.damage(OPP), 0);
        for (name, index, damage) in [("Rowlet", 1, 10), ("Dartrix", 0, 20), ("Scatterbug", 0, 20)]
        {
            let mut game = new_game([name, TANK], [&[GRASS], &[]], [&[]; 2]);
            game.act(Action::Attack { attack_idx: index });
            assert_eq!(game.damage(OPP), damage, "{name}");
        }
    }

    #[test]
    fn feather_shot_hits_one_target_before_discarding_all_attached_energy() {
        for (defender, target, expected) in [
            ("Cornerstone Mask Ogerpon ex", OPP, 180),
            ("Cornerstone Mask Ogerpon ex", OPP + 1, 0),
            (TANK, OPP + 1, 90),
        ] {
            let mut game = new_game(
                ["Dartrix", defender],
                [&[GRASS, WATER, "Neo Upper Energy"], &[]],
                [&[]; 2],
            );
            game.act(Action::Attack { attack_idx: 1 });
            assert!(game.view().own_discard.is_empty());
            game.act(Action::ChooseSlot { slot: target as u8 });
            assert_eq!(game.damage(target), expected);
            assert_eq!(game.damage(if target == OPP { OPP + 1 } else { OPP }), 0);
            assert!(
                game.view().board[0]
                    .as_ref()
                    .unwrap()
                    .attached_energy
                    .is_empty()
            );
            assert_eq!(game.view().own_discard.len(), 3);
        }
    }

    #[test]
    fn hide_blocks_both_attack_damage_and_paralysis_only_on_heads() {
        for heads in [false, true] {
            let mut game = new_game(
                ["Spewpa", "Mareep"],
                [&[GRASS], &[LIGHTNING, WATER]],
                [&[]; 2],
            );
            game.act(Action::Attack { attack_idx: 0 });
            game.chance(u16::from(heads));
            game.act(Action::Attack { attack_idx: 0 });
            assert_eq!(game.damage(0), if heads { 0 } else { 20 });
            game.chance(1);
            let view = game.view();
            assert_eq!(
                view.board[0].as_ref().unwrap().special_conditions & COND_PARALYZED != 0,
                !heads
            );
        }
    }

    #[test]
    fn grand_wing_requires_a_hand_and_each_copy_may_use_it_once() {
        let use_active = Action::UseAbility { slot: 0 };
        let use_bench = Action::UseAbility { slot: 1 };
        let empty = new_game(["Vivillon", TANK], [&[]; 2], [&[]; 2]);
        assert!(!empty.legal(use_active));
        let mut game = new_game(["Vivillon", TANK], [&[]; 2], [&[], &["Switch", GRASS]]);
        game.act(use_active);
        game.chance(0);
        let opponent = game.state.player_view(&game.spec, Seat::P1);
        assert_eq!(opponent.own_hand, vec![id("Psychic Energy"); 4]);
        let mut bottom = vec![id("Switch"), id(GRASS)];
        bottom.sort();
        assert!(
            opponent
                .own_deck_known_bottom_groups
                .iter()
                .any(|(_, len, defs)| *len == 2 && defs == &bottom)
        );
        assert!(!game.legal(use_active));
        assert!(game.legal(use_bench));
    }

    #[test]
    fn blow_through_checks_the_stadium_and_knock_away_flips_for_one_hit() {
        for stadium in [false, true] {
            let mut game = new_game(
                ["Vivillon", TANK],
                [&[GRASS], &[]],
                [&["Forest of Vitality"], &[]],
            );
            if stadium {
                game.act(Action::PlayTrainer {
                    def_id: id("Forest of Vitality"),
                });
            }
            game.act(Action::Attack { attack_idx: 0 });
            assert_eq!(game.damage(OPP), if stadium { 120 } else { 60 });
        }
        for (outcome, damage) in [(0, 10), (1, 20)] {
            let mut game = new_game(["Cacnea", TANK], [&[WATER], &[]], [&[]; 2]);
            game.act(Action::Attack { attack_idx: 0 });
            assert_eq!(game.damage(OPP), 0);
            game.chance(outcome);
            assert_eq!(game.damage(OPP), damage);
        }
    }

    #[test]
    fn thunder_wave_flips_after_damage_and_only_heads_paralyzes() {
        for (outcome, condition) in [(0, 0), (1, COND_PARALYZED)] {
            let mut game = new_game(["Mareep", TANK], [&[LIGHTNING, WATER], &[]], [&[]; 2]);
            game.act(Action::Attack { attack_idx: 0 });
            assert_eq!(game.damage(OPP), 20);
            assert_eq!(
                game.view().board[OPP].as_ref().unwrap().special_conditions,
                0
            );
            game.chance(outcome);
            assert_eq!(
                game.view().board[OPP].as_ref().unwrap().special_conditions,
                condition
            );
        }
    }

    #[test]
    fn aqua_slash_and_disconnect_expire_on_the_printed_turns() {
        let attack = Action::Attack { attack_idx: 0 };
        let mut game = new_game(["Finizen", TANK], [&[WATER], &[]], [&[]; 2]);
        game.act(attack);
        assert_eq!(game.damage(OPP), 30);
        game.act(Action::EndTurn);
        assert!(!game.legal(attack));
        game.act(Action::EndTurn);
        game.act(Action::EndTurn);
        assert!(game.legal(attack));

        let mut game = new_game(
            ["Flaaffy", TANK],
            [&[LIGHTNING, GRASS], &[]],
            [&[], &["Switch", WATER]],
        );
        game.act(attack);
        assert_eq!(game.damage(OPP), 40);
        let item = Action::PlayTrainer {
            def_id: id("Switch"),
        };
        assert!(!game.legal(item));
        assert!(game.legal(Action::AttachEnergy {
            def_id: id(WATER),
            slot: OPP as u8
        }));
        game.act(Action::EndTurn);
        game.act(Action::EndTurn);
        assert!(game.legal(item));
    }
}
