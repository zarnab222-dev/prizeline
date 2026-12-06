//! Independently verified Standard printings for Wave 4i.

use crate::{
    CardProvenance, CardVerificationStatus, PrintingAlias, StandardCardEntry,
    author::{CardDraft, ability, attack, cost_c, pick, plain_attack, trigger},
    traits::TRAIT_TERA,
};
use prizeline_core::{
    BoardFilter, COND_BURNED, COND_PARALYZED, COND_POISONED, CardFilter, Condition, Element,
    EnergyCost, MAX_BOARD_SLOTS, PickDest, PickZone,
    RelSeat::{Actor, Opponent},
    TriggerKind,
    bytecode::{DamageScale, HostLockKind},
};
use prizeline_dsl::{
    BuildError, CardSupertype, CreatureStage, EffectCategory as Effect, ElementType,
    ProgramBuilder, RulingRef,
};

const fn basic(
    name: &'static str,
    printing: (&'static str, &'static str),
    element: ElementType,
    hp: u16,
    categories: &'static [Effect],
    source: &'static str,
    note: &'static str,
) -> StandardCardEntry {
    StandardCardEntry {
        canonical_name: name,
        canonical_set: printing.0,
        canonical_number: printing.1,
        supertype: CardSupertype::Creature,
        stage: Some(CreatureStage::Basic),
        trainer_kind: None,
        energy_kind: None,
        element: Some(element),
        hp,
        prize_value: 1,
        trait_mask: 0,
        has_rule_box: false,
        is_ace_spec: false,
        is_tera: false,
        categories,
        provenance: CardProvenance {
            status: CardVerificationStatus::Verified,
            ruling: RulingRef { source, note },
        },
    }
}

pub const ENTRIES: &[StandardCardEntry] = &[
    basic(
        "Seel",
        ("POR", "18"),
        ElementType::Water,
        80,
        &[Effect::ActiveAttackDamage],
        "https://limitlesstcg.com/cards/POR/18",
        "One Water pays for 10 damage. Two Water pay for 30.",
    ),
    StandardCardEntry {
        prize_value: 2,
        has_rule_box: true,
        ..basic(
            "Volcanion ex",
            ("JTG", "31"),
            ElementType::Fire,
            220,
            &[Effect::ApplySpecialCondition, Effect::ActiveAttackDamage],
            "https://limitlesstcg.com/cards/JTG/31",
            "Each Active copy can burn the defender once per turn. Its attack hits for 160 before transferring one of its Energy to its owner's Bench.",
        )
    },
    StandardCardEntry {
        prize_value: 2,
        has_rule_box: true,
        ..basic(
            "Okidogi ex",
            ("SFA", "36"),
            ElementType::Darkness,
            250,
            &[
                Effect::DeckSearchAndShuffle,
                Effect::ApplySpecialCondition,
                Effect::ActiveAttackDamage,
            ],
            "https://limitlesstcg.com/cards/SFA/36",
            "The first attack fetches zero to two basic Darkness Energy onto the attacker and randomizes the searched deck. A successful attachment poisons the attacker. Its other attack hits for 260 while poisoned or 130 otherwise.",
        )
    },
    basic(
        "Seedot",
        ("TEF", "3"),
        ElementType::Grass,
        60,
        &[Effect::ContinuousStatModifier, Effect::ActiveAttackDamage],
        "https://limitlesstcg.com/cards/TEF/3",
        "The Grass attack reduces incoming attack damage by 30 after type modifiers for the opponent's next turn. Two Colorless pay for 20 damage.",
    ),
    StandardCardEntry {
        stage: Some(CreatureStage::Stage1),
        ..basic(
            "Nuzleaf",
            ("MEG", "14"),
            ElementType::Grass,
            100,
            &[Effect::ActiveAttackDamage],
            "https://limitlesstcg.com/cards/MEG/14",
            "Evolves from Seedot. Its two attacks deal 30 for one Grass and 50 for a Grass plus one other Energy.",
        )
    },
    basic(
        "Regigigas",
        ("PRE", "86"),
        ElementType::Colorless,
        160,
        &[Effect::ActiveAttackDamage],
        "https://limitlesstcg.com/cards/PRE/86",
        "Four Colorless pay for a 100-damage hit, increased to 330 against a Tera defender.",
    ),
    basic(
        "Charmander",
        ("MEP", "38"),
        ElementType::Fire,
        80,
        &[Effect::ActiveAttackDamage, Effect::EnergyRemoval],
        "https://limitlesstcg.com/cards/MEP/38",
        "Ember hits for 30 before its user discards one attached Energy of its choice.",
    ),
    basic(
        "Bloodmoon Ursaluna",
        ("PRE", "54"),
        ElementType::Fighting,
        150,
        &[Effect::ReactiveTrigger, Effect::ActiveAttackDamage],
        "https://limitlesstcg.com/cards/PRE/54",
        "Benching it from hand during its owner's turn optionally lets up to two Basic Fighting Energy cards attach from hand onto it without disclosing hidden hand contents before the choice. Its attack deals 100 plus 30 per damage counter on the opposing Active.",
    ),
    StandardCardEntry {
        prize_value: 2,
        has_rule_box: true,
        ..basic(
            "Regice ex",
            ("ASC", "48"),
            ElementType::Water,
            230,
            &[
                Effect::DiscardRecovery,
                Effect::ActiveAttackDamage,
                Effect::EnergyRemoval,
                Effect::ApplySpecialCondition,
            ],
            "https://limitlesstcg.com/cards/ASC/48",
            "The first attack attaches up to two Basic Water Energy cards from discard onto itself. The second deals 140, discards two Energy units from itself, and leaves the opposing Active Paralyzed.",
        )
    },
];

pub const PRINTING_ALIASES: &[PrintingAlias] = &[];

fn jewel_breaker(b: &mut ProgramBuilder) {
    let base = b.declare_label();
    let bonus = b.declare_label();
    let count = |filter, min| Condition::BoardCountAtLeast {
        seat: Opponent,
        filter,
        min,
    };
    // Only the Active can contribute to the board count without contributing to
    // the Bench count. At the highest occupied threshold, a tie means base damage.
    for n in (1..=(MAX_BOARD_SLOTS / 2) as u8).rev() {
        b.jump_if_to(count(BoardFilter::BenchWithTrait(TRAIT_TERA), n), base)
            .jump_if_to(count(BoardFilter::HasTrait(TRAIT_TERA), n), bonus);
    }
    b.bind_label(base).deal_active_damage(100).halt();
    b.bind_label(bonus).deal_active_damage(330);
}

pub fn author_card(entry: &StandardCardEntry) -> Option<Result<CardDraft, BuildError>> {
    use Element::{Darkness, Fighting, Fire, Grass, Lightning, Water};
    let build = || -> Result<Option<CardDraft>, BuildError> {
        let draft = match (entry.canonical_set, entry.canonical_number) {
            ("POR", "18") => CardDraft {
                weakness: Some(Lightning),
                retreat: 2,
                attacks: vec![
                    plain_attack(EnergyCost::single(Water, 1, 0), 10)?,
                    plain_attack(EnergyCost::single(Water, 2, 0), 30)?,
                ],
                ..CardDraft::default()
            },
            ("JTG", "31") => CardDraft {
                weakness: Some(Water),
                retreat: 3,
                ability: Some(ability(None, false, |b| {
                    b.precondition(Condition::HostIsActive)
                        .apply_condition(Opponent, COND_BURNED);
                })?),
                attacks: vec![attack(EnergyCost::single(Fire, 2, 1), 160, |b| {
                    b.deal_active_damage(160).move_host_energy_to_bench(false);
                })?],
                ..CardDraft::default()
            },
            ("SFA", "36") => CardDraft {
                weakness: Some(Fighting),
                retreat: 3,
                attacks: vec![
                    attack(cost_c(1), 0, |b| {
                        b.when(Condition::DeckNonEmpty(Actor), |b| {
                            pick(
                                b,
                                PickZone::Deck,
                                CardFilter::BasicEnergyOfElement(Darkness),
                                0,
                                2,
                                PickDest::AttachToHost,
                                true,
                            );
                            b.shuffle_deck(Actor)
                                .when(Condition::LastCountPositive, |b| {
                                    b.apply_condition(Actor, COND_POISONED);
                                });
                        });
                    })?,
                    attack(EnergyCost::single(Darkness, 2, 1), 130, |b| {
                        b.if_else(
                            Condition::HostHasCondition(COND_POISONED),
                            |b| {
                                b.deal_active_damage(260);
                            },
                            |b| {
                                b.deal_active_damage(130);
                            },
                        );
                    })?,
                ],
                ..CardDraft::default()
            },
            ("TEF", "3") => CardDraft {
                weakness: Some(Fire),
                retreat: 1,
                attacks: vec![
                    attack(EnergyCost::single(Grass, 1, 0), 0, |b| {
                        b.apply_host_lock(HostLockKind::ReduceDamageTaken(30), 2);
                    })?,
                    plain_attack(cost_c(2), 20)?,
                ],
                ..CardDraft::default()
            },
            ("MEG", "14") => CardDraft {
                evolves_from: Some("Seedot"),
                weakness: Some(Fire),
                retreat: 2,
                attacks: vec![
                    plain_attack(EnergyCost::single(Grass, 1, 0), 30)?,
                    plain_attack(EnergyCost::single(Grass, 1, 1), 50)?,
                ],
                ..CardDraft::default()
            },
            ("PRE", "86") => CardDraft {
                weakness: Some(Fighting),
                retreat: 4,
                attacks: vec![attack(cost_c(4), 100, jewel_breaker)?],
                ..CardDraft::default()
            },
            ("MEP", "38") => CardDraft {
                weakness: Some(Water),
                retreat: 2,
                attacks: vec![attack(EnergyCost::single(Fire, 1, 0), 30, |b| {
                    b.deal_active_damage(30).move_host_energy(
                        1,
                        1,
                        CardFilter::AnyEnergy,
                        false,
                        false,
                    );
                })?],
                ..CardDraft::default()
            },
            ("PRE", "54") => CardDraft {
                weakness: Some(Grass),
                retreat: 4,
                trigger: Some(trigger(TriggerKind::OnBenchFromHand, true, None, |b| {
                    b.precondition(Condition::HandNonEmpty(Actor));
                    pick(
                        b,
                        PickZone::Hand,
                        CardFilter::BasicEnergyOfElement(Fighting),
                        0,
                        2,
                        PickDest::AttachToHost,
                        true,
                    );
                })?),
                attacks: vec![attack(EnergyCost::single(Fighting, 2, 1), 100, |b| {
                    b.deal_scaled_damage(100, 30, DamageScale::OppActiveDamageCounters, false);
                })?],
                ..CardDraft::default()
            },
            ("ASC", "48") => CardDraft {
                weakness: Some(Element::Metal),
                retreat: 3,
                attacks: vec![
                    attack(cost_c(1), 0, |b| {
                        pick(
                            b,
                            PickZone::Discard,
                            CardFilter::BasicEnergyOfElement(Water),
                            0,
                            2,
                            PickDest::AttachToHost,
                            true,
                        );
                    })?,
                    attack(EnergyCost::single(Water, 1, 3), 140, |b| {
                        b.deal_active_damage(140)
                            .discard_host_energy_by_units(2)
                            .apply_condition(Opponent, COND_PARALYZED);
                    })?,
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
    use crate::compile_standard_card_pool;
    use crate::test_harness::{by_printing as printing, card as named, slot_card as slot, *};
    use prizeline_core::{Action, ChanceSpec, Seat, Stage, StepOutcome};

    fn board(active: Card, energy: &[Card]) -> Board<'_> {
        let mut slots = empty_board();
        slots[0] = slot(active, energy);
        slots[OPP] = slot(named("Mega Audino ex"), &[]);
        slots
    }

    /// Turn-3 P0 Main with `deck` on top and the rest of each list in the discard. Filling
    /// the opponent's extra Bench slots also puts our Area Zero Underdepths in play.
    fn new_game(board: &Board<'_>, hand: &[Card], deck: &[Card]) -> Game {
        let wide_bench = board[OPP + 6..].iter().any(|slot| slot.root.is_some());
        let mut pos = Position::on(*board);
        pos.pad = Pad::Discard;
        pos.hand[0] = hand.to_vec();
        pos.deck = [deck.to_vec(), vec![pos.filler; 6]];
        pos.stadium = wide_bench.then(|| (named("Area Zero Underdepths"), Seat::P0));
        pos.bench_limit = [5, if wide_bench { 8 } else { 5 }];
        pos.game()
    }

    fn pick(game: &mut Game, card: Card) -> StepOutcome {
        game.act(Action::ChooseCardDef { def_id: card.0 })
    }

    #[test]
    fn printed_profiles_costs_and_sources_survive_pool_compilation() {
        use Element::*;
        let single = EnergyCost::single;
        let profiles = [
            (
                "PRE",
                "86",
                "Regigigas",
                Colorless,
                160,
                Fighting,
                4,
                1,
                vec![cost_c(4)],
            ),
            (
                "POR",
                "18",
                "Seel",
                Water,
                80,
                Lightning,
                2,
                1,
                vec![single(Water, 1, 0), single(Water, 2, 0)],
            ),
            (
                "JTG",
                "31",
                "Volcanion ex",
                Fire,
                220,
                Water,
                3,
                2,
                vec![single(Fire, 2, 1)],
            ),
            (
                "SFA",
                "36",
                "Okidogi ex",
                Darkness,
                250,
                Fighting,
                3,
                2,
                vec![cost_c(1), single(Darkness, 2, 1)],
            ),
            (
                "TEF",
                "3",
                "Seedot",
                Grass,
                60,
                Fire,
                1,
                1,
                vec![single(Grass, 1, 0), cost_c(2)],
            ),
            (
                "MEG",
                "14",
                "Nuzleaf",
                Grass,
                100,
                Fire,
                2,
                1,
                vec![single(Grass, 1, 0), single(Grass, 1, 1)],
            ),
            (
                "MEP",
                "38",
                "Charmander",
                Fire,
                80,
                Water,
                2,
                1,
                vec![single(Fire, 1, 0)],
            ),
            (
                "PRE",
                "54",
                "Bloodmoon Ursaluna",
                Fighting,
                150,
                Grass,
                4,
                1,
                vec![single(Fighting, 2, 1)],
            ),
            (
                "ASC",
                "48",
                "Regice ex",
                Water,
                230,
                Metal,
                3,
                2,
                vec![cost_c(1), single(Water, 1, 3)],
            ),
        ];
        let pool = compile_standard_card_pool().unwrap();
        assert_eq!(profiles.len(), ENTRIES.len());
        for (set, num, name, element, hp, weakness, retreat, prizes, costs) in profiles {
            let idx = usize::from(printing(set, num).0.0);
            let entry = &crate::all_standard_cards()[idx];
            let def = &pool.card_defs[idx];
            assert_eq!(entry.canonical_name, name);
            assert_eq!(entry.provenance.status, CardVerificationStatus::Verified);
            assert_eq!(
                entry.provenance.ruling.source,
                format!("https://limitlesstcg.com/cards/{set}/{num}")
            );
            prizeline_dsl::verify_ruling_ref(&entry.provenance.ruling).unwrap();
            assert_eq!(
                (
                    def.element,
                    def.hp,
                    def.weakness,
                    def.resistance,
                    def.retreat_cost
                ),
                (element, hp, Some(weakness), None, retreat)
            );
            assert_eq!(
                (def.prize_value, def.has_rule_box, def.is_tera),
                (prizes, prizes == 2, false)
            );
            assert_eq!(def.ability.is_some(), name == "Volcanion ex");
            assert_eq!(
                def.stage,
                Some(if name == "Nuzleaf" {
                    Stage::Stage1
                } else {
                    Stage::Basic
                })
            );
            assert_eq!(
                def.attacks
                    .iter()
                    .flatten()
                    .map(|a| a.cost)
                    .collect::<Vec<_>>(),
                costs
            );
        }
        assert_ne!(printing("ASC", "20").0, printing("MEP", "38").0);
        assert_eq!(
            pool.card_defs[usize::from(printing("ASC", "20").0.0)].species_id,
            pool.card_defs[usize::from(printing("MEP", "38").0.0)].species_id
        );
    }

    #[test]
    fn jewel_breaker_only_counts_the_active_even_with_eight_tera_benched() {
        for entry in crate::all_standard_cards() {
            assert_eq!(
                entry.trait_mask & TRAIT_TERA != 0,
                entry.is_tera,
                "{}",
                entry.canonical_name
            );
        }
        let tera = named("Dragapult ex");
        let evolutions = [named("Dreepy"), named("Drakloak")];
        let bench_species = [
            named("Teal Mask Ogerpon ex"),
            named("Cornerstone Mask Ogerpon ex"),
        ];
        let cape = [named("Hero's Cape")];
        let energy = [named("Psychic Energy"); 4];
        for bench_count in 0..OPP {
            for (defender, damage) in [(tera, 330), (named("Mega Audino ex"), 100)] {
                let mut slots = board(printing("PRE", "86"), &energy);
                slots[OPP] = slot(defender, &[]);
                if defender == tera {
                    slots[OPP].under_evolutions = &evolutions;
                }
                slots[OPP].attached_tools = &cape;
                for (n, benched) in slots[OPP + 1..].iter_mut().take(bench_count).enumerate() {
                    *benched = slot(bench_species[n % 2], &[]);
                }
                let mut g = new_game(&slots, &[], &[]);
                g.act(ATTACK_0);
                assert_eq!(g.slot(OPP).damage, damage, "{bench_count} benched");
                assert!(g.state.active_effects_view().is_empty());
            }
        }
    }

    #[test]
    fn seel_and_nuzleaf_deal_printed_damage_and_nuzleaf_evolves_from_seedot() {
        let water = named("Water Energy");
        let grass = named("Grass Energy");
        for (action, damage) in [(ATTACK_0, 10), (ATTACK_1, 30)] {
            let mut g = new_game(&board(printing("POR", "18"), &[water; 2]), &[], &[]);
            g.act(action);
            assert_eq!(g.slot(OPP).damage, damage);
        }
        let seedot = printing("TEF", "3");
        let nuzleaf = printing("MEG", "14");
        for (action, damage) in [(ATTACK_0, 30), (ATTACK_1, 50)] {
            let mut g = new_game(&board(seedot, &[grass, water]), &[nuzleaf], &[]);
            g.act(Action::Evolve {
                def_id: nuzleaf.0,
                slot: 0,
            });
            assert_eq!(g.slot(0).under_evolutions, [seedot.0]);
            g.act(action);
            assert_eq!(g.slot(OPP).damage, damage);
        }
        let mut g = new_game(&board(seedot, &[water; 2]), &[], &[]);
        assert!(!g.legal(ATTACK_0));
        g.act(ATTACK_1);
        assert_eq!(g.slot(OPP).damage, 20);
    }

    #[test]
    fn rigidify_reduces_ember_after_weakness_then_ember_discards_the_chosen_energy() {
        let grass = named("Grass Energy");
        let fire = named("Fire Energy");
        let water = named("Water Energy");
        let energy = [fire, water];
        let seed_energy = [grass];
        let mut slots = board(printing("TEF", "3"), &seed_energy);
        slots[OPP] = slot(printing("MEP", "38"), &energy);
        let mut g = new_game(&slots, &[], &[grass; 2]);
        g.act(ATTACK_0);
        g.act(ATTACK_0);
        assert_eq!(g.slot(0).damage, 30); // 30 x 2 - 30
        assert_eq!(g.slot(OPP).attached_energy.len(), 2);
        assert!(!g.legal(Action::Done));
        pick(&mut g, water);
        assert_eq!(g.slot(OPP).attached_energy, [fire.0]);
        assert!(
            g.state
                .player_view(&g.spec, Seat::P1)
                .own_discard
                .contains(&water.0)
        );
        assert!(g.state.active_effects_view().is_empty());
    }

    #[test]
    fn scalding_steam_is_per_active_copy_and_cyclone_moves_energy_after_damage() {
        let volc = printing("JTG", "31");
        let fire = named("Fire Energy");
        let other = named("Enriching Energy");
        let energy = [fire, fire, other];
        let mut slots = board(volc, &energy);
        slots[1] = slot(volc, &[]);
        let mut g = new_game(&slots, &[], &[]);
        assert!(!g.legal(Action::UseAbility { slot: 1 }));
        g.act(Action::UseAbility { slot: 0 });
        assert_eq!(g.slot(OPP).special_conditions, COND_BURNED);
        assert!(!g.legal(Action::UseAbility { slot: 0 }));
        g.act(ATTACK_0);
        assert_eq!(g.slot(OPP).damage, 160);
        assert!(!g.legal(Action::Done));
        pick(&mut g, other);
        g.act(Action::ChooseSlot { slot: 1 });
        assert_eq!(g.slot(0).attached_energy, [fire.0; 2]);
        assert_eq!(g.slot(1).attached_energy, [other.0]);

        let mut g = new_game(&board(volc, &energy), &[], &[]);
        g.act(ATTACK_0);
        assert_eq!(g.slot(OPP).damage, 160);
        assert_eq!(g.slot(0).attached_energy.len(), 3);
    }

    #[test]
    fn poisonous_musculature_shuffles_searched_deck_and_poisons_only_after_attachment() {
        let dark = named("Darkness Energy");
        let fire = named("Fire Energy");
        let okidogi = printing("SFA", "36");
        let energy = [fire];
        let slots = board(okidogi, &energy);
        for count in 0..=2 {
            let mut g = new_game(&slots, &[], &[dark, dark, fire]);
            let mut step = g.act(ATTACK_0);
            assert!(!g.legal(Action::ChooseCardDef { def_id: fire.0 }));
            for _ in 0..count {
                step = pick(&mut g, dark);
            }
            if count < 2 {
                step = g.act(Action::Done);
            }
            assert_eq!(
                step,
                StepOutcome::Chance {
                    spec: ChanceSpec::MacroShuffle {
                        seat: Seat::P0,
                        pile_len: 3 - count
                    },
                    outcomes: 1
                }
            );
            assert_eq!(g.slot(0).special_conditions, 0);
            g.state.apply_chance(&g.spec, 0).unwrap();
            g.state.verify_invariants().unwrap();
            assert_eq!(
                g.slot(0)
                    .attached_energy
                    .iter()
                    .filter(|&&id| id == dark.0)
                    .count(),
                usize::from(count)
            );
            assert_eq!(
                g.slot(0).special_conditions,
                if count == 0 { 0 } else { COND_POISONED }
            );
        }
        let mut g = new_game(&slots, &[], &[]);
        assert_eq!(g.act(ATTACK_0), StepOutcome::Decision { chooser: Seat::P1 });
        assert_eq!(g.slot(0).special_conditions, 0);
    }

    #[test]
    fn chain_crazed_checks_only_its_attackers_poison() {
        let energy = [named("Darkness Energy"); 3];
        let okidogi = printing("SFA", "36");
        for (ours, theirs, damage) in [
            (0, 0, 130),
            (0, COND_POISONED, 130),
            (COND_POISONED, 0, 260),
        ] {
            let mut slots = board(okidogi, &energy);
            slots[0].special_conditions = ours;
            slots[OPP].special_conditions = theirs;
            let mut g = new_game(&slots, &[], &[]);
            g.act(ATTACK_1);
            assert_eq!(
                g.slot(OPP).damage,
                damage + if theirs == COND_POISONED { 10 } else { 0 }
            );
        }
    }

    #[test]
    fn bloodmoon_ursaluna_trigger_is_noninterfering_and_mad_bite_scales() {
        let bear = printing("PRE", "54");
        let fighting = named("Fighting Energy");
        let water = named("Water Energy");
        let slots = board(named("Mega Audino ex"), &[]);
        let mut with_f = new_game(&slots, &[bear, fighting, water], &[water]);
        let mut without_f = new_game(&slots, &[bear, water, water], &[fighting]);
        assert_eq!(
            with_f.state.player_view(&with_f.spec, Seat::P1),
            without_f.state.player_view(&without_f.spec, Seat::P1)
        );
        for g in [&mut with_f, &mut without_f] {
            g.act(Action::PlayBasicToBench { def_id: bear.0 });
        }
        assert_eq!(
            with_f.state.player_view(&with_f.spec, Seat::P1),
            without_f.state.player_view(&without_f.spec, Seat::P1),
            "trigger offer must not reveal hidden Fighting Energy in hand"
        );
        with_f.act(Action::ChooseCount { count: 1 });
        pick(&mut with_f, fighting);
        with_f.act(Action::Done);
        assert_eq!(with_f.slot(1).attached_energy, [fighting.0]);
        without_f.act(Action::ChooseCount { count: 0 });
        assert!(without_f.slot(1).attached_energy.is_empty());

        let atk_energy = [fighting, fighting, water];
        let mut atk_slots = board(bear, &atk_energy);
        atk_slots[OPP] = slot(printing("ASC", "48"), &[]);
        atk_slots[OPP].damage = 20;
        let mut g = new_game(&atk_slots, &[], &[]);
        g.act(ATTACK_0);
        assert_eq!(g.slot(OPP).damage, 20 + 100 + 30 * 2);
    }

    #[test]
    fn regice_ex_ice_prison_counts_energy_units_with_wild_growth() {
        let regice = printing("ASC", "48");
        let water = named("Water Energy");
        let grass = named("Grass Energy");
        let psychic = named("Psychic Energy");
        let energy = [water, grass, psychic];
        let mut slots = board(regice, &energy);
        slots[1] = slot(named("Meganium"), &[]);
        let mut g = new_game(&slots, &[], &[]);
        g.act(ATTACK_1);
        assert_eq!(g.slot(OPP).damage, 140);
        // Wild Growth doubles Grass Energy to 2 units, satisfying the 2-unit discard alone.
        pick(&mut g, grass);
        assert!(g.legal(Action::Done));
        g.act(Action::Done);
        let mut expected = vec![water.0, psychic.0];
        expected.sort_unstable();
        assert_eq!(g.slot(0).attached_energy, expected);
        assert_eq!(g.slot(OPP).special_conditions & COND_PARALYZED, COND_PARALYZED);
    }
}
