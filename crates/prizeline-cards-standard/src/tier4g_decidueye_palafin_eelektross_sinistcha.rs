//! Wave 4g Standard printings supported by the card VM.

use crate::author::{CardDraft, ability, attack, cost_c, plain_attack};
use crate::{CardProvenance, CardVerificationStatus, PrintingAlias, StandardCardEntry};
use prizeline_core::bytecode::HostLockKind;
use prizeline_core::{
    COND_PARALYZED, CardFilter, Condition, EffectKind, Element, EnergyCost,
    RelSeat::{Actor, Opponent},
};
use prizeline_dsl::{
    BuildError, CardSupertype, CreatureStage, EffectCategory, ElementType, RulingRef,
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
    use crate::{
        PrintingId, compile_standard_card_pool, resolve_printing, worlds_2026::card_def_id,
    };
    use prizeline_core::{
        Action, CardDefId, FormatConfig, MAX_BOARD_SLOTS, MatchSpec, MatchState, PlayerView, Seat,
        SettledBoardSlot, SettledMainSnapshot, Stage, active_slot,
    };

    const OPP: usize = active_slot(Seat::P1);
    const TANK: &str = "Mega Kangaskhan ex";
    const GRASS: &str = "Grass Energy";
    const LIGHTNING: &str = "Lightning Energy";
    const WATER: &str = "Water Energy";
    type Card = (CardDefId, i32);

    fn id(name: &str) -> CardDefId {
        card_def_id(name).unwrap_or_else(|| panic!("unregistered fixture card {name}"))
    }

    fn cards(names: &[&str]) -> Vec<Card> {
        names.iter().map(|name| (id(name), 0)).collect()
    }

    struct Game {
        spec: MatchSpec,
        state: MatchState,
    }

    impl Game {
        // Each side has a second copy of its Active on the Bench without attachments.
        fn new(active: [&str; 2], attached: [&[&str]; 2], hands: [&[&str]; 2]) -> Self {
            let format = FormatConfig::STANDARD_2026_02;
            let hands = hands.map(cards);
            let energy = attached.map(cards);
            let under = active.map(|name| match name {
                "Dartrix" => cards(&["Rowlet"]),
                "Spewpa" => cards(&["Scatterbug"]),
                "Vivillon" => cards(&["Spewpa", "Scatterbug"]),
                "Flaaffy" => cards(&["Mareep"]),
                _ => Vec::new(),
            });
            let filler = (id("Psychic Energy"), 0);
            let prizes = [filler; 6];
            let mut board = [SettledBoardSlot::default(); MAX_BOARD_SLOTS];
            let mut draws = [Vec::new(), Vec::new()];
            let mut lists = [Vec::new(), Vec::new()];
            for (i, seat) in [Seat::P0, Seat::P1].into_iter().enumerate() {
                let slot = active_slot(seat);
                let root = id(active[i]);
                board[slot] = SettledBoardSlot {
                    root: Some((root, 0)),
                    under_evolutions: &under[i],
                    turn_entered: 1,
                    ..Default::default()
                };
                board[slot + 1] = board[slot];
                board[slot].attached_energy = &energy[i];
                lists[i].extend([root; 2]);
                lists[i].extend(
                    under[i]
                        .iter()
                        .cycle()
                        .take(2 * under[i].len())
                        .map(|c| c.0),
                );
                lists[i].extend(
                    energy[i]
                        .iter()
                        .chain(&hands[i])
                        .chain(&prizes)
                        .map(|c| c.0),
                );
                draws[i].resize(
                    usize::from(format.deck_size_per_seat) - lists[i].len(),
                    filler,
                );
                lists[i].extend(draws[i].iter().map(|c| c.0));
            }
            let pool = compile_standard_card_pool().unwrap();
            let spec = MatchSpec::with_programs(
                format,
                pool.card_defs,
                pool.programs,
                &lists[0],
                &lists[1],
            )
            .unwrap();
            let snap = SettledMainSnapshot {
                run_seed: 1,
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
                board_slots: &board,
                hand: [&hands[0], &hands[1]],
                discard: [&[]; 2],
                lost: [&[]; 2],
                deck: [&draws[0], &draws[1]],
                prizes: [&prizes; 2],
            };
            let (state, _) = MatchState::from_settled_main_snapshot(&spec, &snap).unwrap();
            Self { spec, state }
        }

        fn act(&mut self, action: Action) {
            self.state.apply_action(&self.spec, action).unwrap();
            self.state.verify_invariants().unwrap();
        }

        fn chance(&mut self, outcome: u16) {
            self.state.apply_chance(&self.spec, outcome).unwrap();
            self.state.verify_invariants().unwrap();
        }

        fn legal(&self, action: Action) -> bool {
            self.state.legal_actions(&self.spec).contains(&action)
        }

        fn view(&self) -> PlayerView {
            self.state.player_view(&self.spec, Seat::P0)
        }

        fn damage(&self, slot: usize) -> u16 {
            self.view().board[slot].as_ref().unwrap().damage
        }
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
        let mut game = Game::new(["Rowlet", TANK], [&[WATER], &[]], [&[]; 2]);
        assert!(!game.legal(Action::Attack { attack_idx: 1 }));
        game.act(Action::Attack { attack_idx: 0 });
        assert_eq!(game.view().own_hand, vec![id("Psychic Energy")]);
        assert_eq!(game.damage(OPP), 0);
        for (name, index, damage) in [("Rowlet", 1, 10), ("Dartrix", 0, 20), ("Scatterbug", 0, 20)]
        {
            let mut game = Game::new([name, TANK], [&[GRASS], &[]], [&[]; 2]);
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
            let mut game = Game::new(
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
            let mut game = Game::new(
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
        let empty = Game::new(["Vivillon", TANK], [&[]; 2], [&[]; 2]);
        assert!(!empty.legal(use_active));
        let mut game = Game::new(["Vivillon", TANK], [&[]; 2], [&[], &["Switch", GRASS]]);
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
            let mut game = Game::new(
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
            let mut game = Game::new(["Cacnea", TANK], [&[WATER], &[]], [&[]; 2]);
            game.act(Action::Attack { attack_idx: 0 });
            assert_eq!(game.damage(OPP), 0);
            game.chance(outcome);
            assert_eq!(game.damage(OPP), damage);
        }
    }

    #[test]
    fn thunder_wave_flips_after_damage_and_only_heads_paralyzes() {
        for (outcome, condition) in [(0, 0), (1, COND_PARALYZED)] {
            let mut game = Game::new(["Mareep", TANK], [&[LIGHTNING, WATER], &[]], [&[]; 2]);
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
        let mut game = Game::new(["Finizen", TANK], [&[WATER], &[]], [&[]; 2]);
        game.act(attack);
        assert_eq!(game.damage(OPP), 30);
        game.act(Action::EndTurn);
        assert!(!game.legal(attack));
        game.act(Action::EndTurn);
        game.act(Action::EndTurn);
        assert!(game.legal(attack));

        let mut game = Game::new(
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
