//! Additional Standard printings for the Dragapult and Alakazam deck families.

use crate::{
    PrintingAlias, StandardCardEntry,
    author::{CardDraft, ability, attack, cost_c, pick, plain_attack, prog, trigger},
    card_ref,
};
use prizeline_core::{
    BoardFilter, CardFilter, Condition, Element, EnergyCost, PassiveEffect, PickDest, PickZone,
    RelSeat::{Actor, Opponent},
    TriggerKind,
    bytecode::{DamageScale, HostLockKind},
    spec::EnergyProvision,
};
use prizeline_dsl::{
    BuildError, CardSupertype, CreatureStage, EffectCategory, ElementType, EnergyKind, TrainerKind,
};

enum Face {
    Creature(CreatureStage, ElementType, u16, u8),
    Trainer(TrainerKind),
    AceEnergy,
}

const fn entry(
    name: &'static str,
    set: &'static str,
    number: &'static str,
    face: Face,
    categories: &'static [EffectCategory],
    provenance: crate::CardProvenance,
) -> StandardCardEntry {
    let mut card = StandardCardEntry {
        canonical_name: name,
        canonical_set: set,
        canonical_number: number,
        supertype: CardSupertype::Trainer,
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
        categories,
        provenance,
    };
    match face {
        Face::Creature(stage, element, hp, prizes) => {
            card.supertype = CardSupertype::Creature;
            card.stage = Some(stage);
            card.element = Some(element);
            card.hp = hp;
            card.prize_value = prizes;
            card.has_rule_box = prizes > 1;
        }
        Face::Trainer(kind) => card.trainer_kind = Some(kind),
        Face::AceEnergy => {
            card.supertype = CardSupertype::Energy;
            card.energy_kind = Some(EnergyKind::Special);
            card.element = Some(ElementType::Colorless);
            card.is_ace_spec = true;
        }
    }
    card
}

macro_rules! printing {
    ($name:literal, $set:literal, $num:literal, $face:expr, [$($category:ident),*], $note:literal) => {
        entry($name, $set, $num, $face, &[$(EffectCategory::$category),*],
            card_ref(concat!("limitless:", $set, "/", $num, "; official-rulebook-2026-02"), $note))
    };
}

pub const ENTRIES: &[StandardCardEntry] = {
    use CreatureStage::{Basic, Stage1, Stage2};
    use ElementType::{Colorless, Fire, Water};
    use Face::{AceEnergy, Creature, Trainer};
    use TrainerKind::{Stadium, Supporter, Tool};
    &[
        printing!(
            "Dunsparce",
            "TEF",
            "128",
            Creature(Basic, Colorless, 60, 1),
            [ActiveAttackDamage, CoinFlipChance],
            "Free retreat; second attack grants the attacker protection on heads."
        ),
        printing!(
            "Judge",
            "POR",
            "76",
            Trainer(Supporter),
            [HandShuffleDraw],
            "Reset both hands to four; either player's remaining hand or deck can enable play."
        ),
        printing!(
            "Dudunsparce ex",
            "JTG",
            "121",
            Creature(Stage1, Colorless, 270, 2),
            [ActiveAttackDamage],
            "First attack counts opposing ex in play; second bypasses defensive effects."
        ),
        printing!(
            "Psyduck",
            "ASC",
            "39",
            Creature(Basic, Water, 70, 1),
            [PlayRestrictionLock, ActiveAttackDamage],
            "Suppress self-knockout abilities on both sides of the field."
        ),
        printing!(
            "Handheld Fan",
            "TWM",
            "150",
            Trainer(Tool),
            [ReactiveTrigger],
            "Active host taking attack damage redirects an attacking Energy to its owner's Bench."
        ),
        printing!(
            "Neo Upper Energy",
            "TEF",
            "162",
            AceEnergy,
            [],
            "Stage 2 hosts receive two flexible units; other hosts receive one colorless unit."
        ),
        StandardCardEntry {
            trait_mask: crate::traits::TRAIT_TEAM_ROCKET,
            ..printing!(
                "Team Rocket's Watchtower",
                "DRI",
                "180",
                Trainer(Stadium),
                [PlayRestrictionLock],
                "Suppress abilities of in-play Colorless creatures on either side."
            )
        },
        printing!(
            "Moltres",
            "PFL",
            "14",
            Creature(Basic, Fire, 120, 1),
            [ActiveAttackDamage],
            "Attack gains 90 against an opposing Active ex."
        ),
        printing!(
            "Jamming Tower",
            "TWM",
            "153",
            Trainer(Stadium),
            [PlayRestrictionLock],
            "Suspend attached Tool effects for both players."
        ),
        printing!(
            "Chi-Yu",
            "TWM",
            "39",
            Creature(Basic, Fire, 110, 1),
            [DrawCards, ActiveAttackDamage],
            "Draw two or attack for 60; a Stadium doubles the latter's base damage and is discarded."
        ),
        printing!(
            "Torchic",
            "DRI",
            "40",
            Creature(Basic, Fire, 70, 1),
            [DrawCards, ActiveAttackDamage],
            "Choose between drawing one and dealing ten."
        ),
        printing!(
            "Combusken",
            "DRI",
            "41",
            Creature(Stage1, Fire, 100, 1),
            [ActiveAttackDamage, CoinFlipChance],
            "Second attack sums two independent flips before weakness and resistance."
        ),
        printing!(
            "Blaziken ex",
            "JTG",
            "24",
            Creature(Stage2, Fire, 320, 2),
            [DiscardRecovery, ActiveAttackDamage, PlayRestrictionLock],
            "Recover a basic Energy onto any ally; the attack locks its user on its next turn."
        ),
        printing!(
            "Legacy Energy",
            "TWM",
            "167",
            AceEnergy,
            [],
            "One flexible unit; the first qualifying attack-damage knockout reduces the prize award."
        ),
        printing!(
            "Gwynn",
            "PBL",
            "78",
            Trainer(Supporter),
            [DrawCards],
            "Discard one or two non-rule-box creatures for three draws each; an empty deck permits the discard."
        ),
        printing!(
            "Patrat",
            "CRI",
            "70",
            Creature(Basic, Colorless, 70, 1),
            [MoveDamageCounters, ActiveAttackDamage],
            "Prevent transfers of existing damage counters on either side."
        ),
    ]
};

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
    alias("PRE", "79", "TEF", "128"),
    alias("SVI", "176", "POR", "76"),
    alias("PAF", "228", "POR", "76"),
    alias("DRI", "167", "POR", "76"),
    alias("DRI", "222", "POR", "76"),
    alias("JTG", "178", "JTG", "121"),
    alias("MEP", "7", "ASC", "39"),
    alias("ASC", "226", "ASC", "39"),
    alias("ASC", "210", "DRI", "180"),
    alias("DRI", "243", "TWM", "153"),
    alias("ASC", "261", "TWM", "153"),
    alias("PBL", "109", "PBL", "78"),
    alias("PBL", "119", "PBL", "78"),
];

pub fn author_card(entry: &StandardCardEntry) -> Option<Result<CardDraft, BuildError>> {
    use Element::{Colorless, Fighting, Fire, Lightning, Water};
    let fire = EnergyCost::single(Fire, 1, 0);
    let fire_colorless = EnergyCost::single(Fire, 1, 1);
    let draft = || -> Result<Option<CardDraft>, BuildError> {
        let mut d = CardDraft::default();
        match (entry.canonical_set, entry.canonical_number) {
            ("TEF", "128") => {
                d.weakness = Some(Fighting);
                d.attacks = vec![
                    plain_attack(cost_c(1), 10)?,
                    attack(cost_c(2), 30, |b| {
                        b.deal_active_damage(30).on_heads(|b| {
                            b.apply_host_lock(HostLockKind::PreventDamageAndEffects, 2);
                        });
                    })?,
                ];
            }
            ("POR", "76") => {
                d.trainer = Some(prog(|b| {
                    b.any_preconditions([
                        Condition::HandNonEmpty(Actor),
                        Condition::DeckNonEmpty(Actor),
                        Condition::HandNonEmpty(Opponent),
                        Condition::DeckNonEmpty(Opponent),
                    ])
                    .shuffle_hand_into_deck(Actor)
                    .shuffle_hand_into_deck(Opponent)
                    .draw(Actor, 4)
                    .draw(Opponent, 4);
                })?);
            }
            ("JTG", "121") => {
                d.evolves_from = Some("Dunsparce");
                d.weakness = Some(Fighting);
                d.retreat = 3;
                d.attacks = vec![
                    attack(cost_c(1), 0, |b| {
                        b.deal_scaled_damage(
                            0,
                            60,
                            DamageScale::BoardCount(Opponent, BoardFilter::RuleBox),
                            false,
                        );
                    })?,
                    attack(cost_c(3), 150, |b| {
                        b.deal_scaled_damage(150, 0, DamageScale::None, true);
                    })?,
                ];
            }
            ("ASC", "39") => {
                d.weakness = Some(Lightning);
                d.retreat = 1;
                d.passive = PassiveEffect::LockSelfKoAbilities;
                d.attacks.push(plain_attack(cost_c(2), 20)?);
            }
            ("TWM", "150") => {
                d.trigger = Some(trigger(
                    TriggerKind::OnActiveDamagedByOppAttack,
                    false,
                    None,
                    |b| {
                        b.move_opp_active_energy_to_bench();
                    },
                )?);
            }
            ("TEF", "162") => d.energy_provision = EnergyProvision::Stage2AnyDual,
            ("DRI", "180") => {
                d.passive = PassiveEffect::LockAbilitiesByFilter {
                    filter: BoardFilter::HasElement(Colorless),
                }
            }
            ("PFL", "14") => {
                d.weakness = Some(Water);
                d.retreat = 1;
                d.attacks.push(attack(fire, 20, |b| {
                    b.if_else(
                        Condition::OppActiveHasRuleBox,
                        |b| {
                            b.deal_active_damage(110);
                        },
                        |b| {
                            b.deal_active_damage(20);
                        },
                    );
                })?);
            }
            ("TWM", "153") => d.passive = PassiveEffect::DisableAllToolsStadium,
            ("TWM", "39") => {
                d.weakness = Some(Water);
                d.retreat = 1;
                d.attacks = vec![
                    attack(cost_c(1), 0, |b| {
                        b.draw(Actor, 2);
                    })?,
                    attack(fire_colorless, 60, |b| {
                        b.if_else(
                            Condition::StadiumInPlay,
                            |b| {
                                b.deal_active_damage(120).discard_stadium();
                            },
                            |b| {
                                b.deal_active_damage(60);
                            },
                        );
                    })?,
                ];
            }
            ("DRI", "40") => {
                d.weakness = Some(Water);
                d.retreat = 1;
                d.attacks = vec![
                    attack(cost_c(1), 0, |b| {
                        b.draw(Actor, 1);
                    })?,
                    plain_attack(fire, 10)?,
                ];
            }
            ("DRI", "41") => {
                d.evolves_from = Some("Torchic");
                d.weakness = Some(Water);
                d.retreat = 2;
                d.attacks = vec![
                    plain_attack(cost_c(1), 20)?,
                    attack(fire_colorless, 0, |b| {
                        b.coin_flip(
                            |b| {
                                b.coin_flip(
                                    |b| {
                                        b.deal_active_damage(80);
                                    },
                                    |b| {
                                        b.deal_active_damage(40);
                                    },
                                );
                            },
                            |b| {
                                b.on_heads(|b| {
                                    b.deal_active_damage(40);
                                });
                            },
                        );
                    })?,
                ];
            }
            ("JTG", "24") => {
                d.evolves_from = Some("Combusken");
                d.weakness = Some(Water);
                d.retreat = 2;
                d.ability = Some(ability(None, false, |b| {
                    b.precondition(Condition::HasZoneMatching {
                        seat: Actor,
                        zone: PickZone::Discard,
                        filter: CardFilter::BasicEnergy,
                        min: 1,
                    });
                    pick(
                        b,
                        PickZone::Discard,
                        CardFilter::BasicEnergy,
                        1,
                        1,
                        PickDest::AttachToChosenActorSlots,
                        true,
                    );
                })?);
                d.attacks.push(attack(fire_colorless, 200, |b| {
                    b.deal_active_damage(200)
                        .apply_host_lock(HostLockKind::CantAttack, 3);
                })?);
            }
            ("TWM", "167") => {
                d.energy_provision = EnergyProvision::AnyElement(1);
                d.passive = PassiveEffect::ReducePrizeTakenByOneOncePerGame;
            }
            ("PBL", "78") => {
                d.trainer = Some(prog(|b| {
                    b.precondition(Condition::HasZoneMatching {
                        seat: Actor,
                        zone: PickZone::Hand,
                        filter: CardFilter::NonRuleBoxCreature,
                        min: 1,
                    });
                    pick(
                        b,
                        PickZone::Hand,
                        CardFilter::NonRuleBoxCreature,
                        1,
                        2,
                        PickDest::ActorDiscard,
                        false,
                    );
                    b.draw_per_last_count(3);
                })?);
            }
            ("CRI", "70") => {
                d.weakness = Some(Fighting);
                d.retreat = 1;
                d.passive = PassiveEffect::BlockDamageCounterMovement;
                d.attacks.push(plain_attack(cost_c(1), 10)?);
            }
            _ => return Ok(None),
        }
        Ok(Some(d))
    };
    draft().transpose()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        PrintingId, WORLDS_2026_HEDRICK_DRAGAPULT_DECKLIST, all_standard_cards,
        compile_standard_card_pool, parse_and_validate_standard_deck, resolve_printing,
        worlds_2026::resolved_deck_def_ids,
    };
    use Seat::{P0, P1};
    use prizeline_core::{
        Action, CardDefId, ChanceSpec, FormatConfig, Instr, MatchSpec, MatchState, Seat,
        StepOutcome, active_slot,
    };
    use prizeline_dsl::{render_program_text, verify_program};

    fn id(set: &str, number: &str) -> CardDefId {
        CardDefId(resolve_printing(&PrintingId::new(set, number)).unwrap() as u16)
    }

    #[test]
    fn live_hammers_and_every_shard_definition_admit_into_standard() {
        let live = WORLDS_2026_HEDRICK_DRAGAPULT_DECKLIST
            .replace("1 Dunsparce JTG 120", "1 Dunsparce TEF 128")
            .replace("1 Special Red Card CRI 82", "1 Judge POR 76");
        let deck = resolved_deck_def_ids(&parse_and_validate_standard_deck(&live).unwrap());
        assert_eq!(deck.len(), 60);
        for expected in [id("POR", "76"), id("TEF", "128")] {
            assert_eq!(deck.iter().filter(|&&d| d == expected).count(), 1);
        }
        let pool = compile_standard_card_pool().unwrap();
        for p in &pool.programs {
            verify_program(p).unwrap();
            assert!(!render_program_text(p).trim().is_empty());
        }
        for e in ENTRIES {
            let idx = usize::from(id(e.canonical_set, e.canonical_number).0);
            assert!(
                !pool.card_text[idx].trim().is_empty(),
                "{}",
                e.canonical_name
            );
            assert!(!pool.card_text[idx].contains(e.canonical_name));
            assert!(
                e.provenance
                    .ruling
                    .source
                    .contains(&format!("{}/{}", e.canonical_set, e.canonical_number))
            );
            assert!(!e.provenance.ruling.note.trim().is_empty());
        }
        for a in PRINTING_ALIASES {
            assert_eq!(id(a.set, a.number), id(a.canonical_set, a.canonical_number));
        }
        let spec = MatchSpec::with_programs(
            FormatConfig::STANDARD_2026_02,
            pool.card_defs,
            pool.programs,
            &deck,
            &deck,
        )
        .unwrap();
        assert_eq!(spec.card_count, 120);
        assert_ne!(id("JTG", "120"), id("TEF", "128"));
        let species = spec.def(id("TEF", "128")).species_id;
        assert_eq!(spec.def(id("JTG", "120")).species_id, species);
        assert_eq!(
            spec.def(id("JTG", "121")).evolves_from_species,
            Some(species)
        );
        assert_eq!(
            spec.def(id("TEF", "129")).evolves_from_species,
            Some(species)
        );
    }

    // Scripted small decks exercise the real setup, action, prompt and chance paths.
    fn fixture(
        p0: &[(CardDefId, usize)],
        p1: &[(CardDefId, usize)],
        opening: u8,
        prizes: u8,
    ) -> MatchSpec {
        let expand = |d: &[(CardDefId, usize)]| {
            d.iter()
                .flat_map(|&(card, n)| std::iter::repeat_n(card, n))
                .collect::<Vec<_>>()
        };
        let (p0, p1) = (expand(p0), expand(p1));
        let pool = compile_standard_card_pool().unwrap();
        MatchSpec::with_programs(
            FormatConfig {
                opening_hand_size: opening,
                prizes_per_seat: prizes,
                deck_size_per_seat: p0.len() as u8,
                ..FormatConfig::STANDARD_2026_02
            },
            pool.card_defs,
            pool.programs,
            &p0,
            &p1,
        )
        .unwrap()
    }

    fn act(state: &mut MatchState, spec: &MatchSpec, action: Action) -> StepOutcome {
        let out = state
            .apply_action(spec, action)
            .unwrap_or_else(|e| panic!("{action:?}, turn {}: {e:?}", state.turn()));
        state.verify_invariants().unwrap();
        out
    }

    fn setup(spec: &MatchSpec, seed: u64, active: [CardDefId; 2]) -> MatchState {
        let mut state = MatchState::new_initial(spec, seed, 0, P0);
        state.advance(spec);
        state.apply_chance(spec, 0).unwrap();
        assert_eq!(state.mulligan_counts(), [0, 0]);
        for def_id in active {
            act(&mut state, spec, Action::SetupPlaceActive { def_id });
            act(&mut state, spec, Action::Done);
        }
        state
    }

    fn attach(state: &mut MatchState, spec: &MatchSpec, card: CardDefId) {
        let slot = active_slot(state.active_seat()) as u8;
        act(state, spec, Action::AttachEnergy { def_id: card, slot });
    }

    #[test]
    fn judge_uses_either_seats_resources_and_excludes_itself() {
        let judge = id("POR", "76");
        let d = id("TEF", "128");
        let spec = fixture(&[(d, 4)], &[(d, 3), (judge, 1)], 2, 1);
        let mut start = setup(&spec, 2, [d, d]);
        let bench = Action::PlayBasicToBench { def_id: d };
        act(&mut start, &spec, bench);
        for leave_opponent_hand in [false, true] {
            let mut state = start.snapshot();
            if !leave_opponent_hand {
                act(&mut state, &spec, bench);
            }
            act(&mut state, &spec, Action::EndTurn);
            act(&mut state, &spec, bench);
            let play = Action::PlayTrainer { def_id: judge };
            let view = state.player_view(&spec, P1);
            assert_eq!((view.own_deck_len, view.opp_deck_len), (0, 0));
            assert_eq!(view.own_hand, [judge]);
            assert_eq!(view.opp_hand_len, u8::from(leave_opponent_hand));
            assert_eq!(
                state.legal_actions(&spec).contains(&play),
                leave_opponent_hand
            );
            if leave_opponent_hand {
                let mut out = act(&mut state, &spec, play);
                while let StepOutcome::Chance {
                    spec: ChanceSpec::MacroShuffle { .. },
                    ..
                } = out
                {
                    out = state.apply_chance(&spec, 0).unwrap();
                }
                let after = state.player_view(&spec, P1);
                assert!(after.own_hand.is_empty());
                assert_eq!(after.opp_hand_len, 1);
                assert_eq!(after.own_discard, [judge]);
                state.verify_invariants().unwrap();
            }
        }
    }

    #[test]
    fn judge_both_players_draw_four() {
        let judge = id("POR", "76");
        let d = id("TEF", "128");
        let spec = fixture(&[(d, 20)], &[(d, 12), (judge, 8)], 7, 2);
        let mut state = setup(&spec, 1, [d, d]);
        act(&mut state, &spec, Action::EndTurn);
        let mut out = act(&mut state, &spec, Action::PlayTrainer { def_id: judge });
        for seat in [P1, P0] {
            assert!(
                matches!(out, StepOutcome::Chance { spec: ChanceSpec::MacroShuffle { seat: target, .. }, .. } if seat == target)
            );
            out = state.apply_chance(&spec, 0).unwrap();
        }
        let v = state.player_view(&spec, P1);
        assert_eq!((v.own_hand.len(), v.opp_hand_len), (4, 4));
        state.verify_invariants().unwrap();
    }

    #[test]
    fn dig_heads_shields_the_host_for_one_opposing_turn_only() {
        let d = id("TEF", "128");
        let energy = id("MEE", "10");
        let deck = [(d, 8), (energy, 12)];
        let spec = fixture(&deck, &deck, 7, 2);
        let def = spec.def(d);
        assert_eq!(
            (def.hp, def.retreat_cost, def.weakness, def.resistance),
            (60, 0, Some(Element::Fighting), None)
        );
        assert_eq!(
            def.attacks.map(|a| a.map(|a| (a.cost, a.base_damage))),
            [Some((cost_c(1), 10)), Some((cost_c(2), 30))]
        );
        let mut state = setup(&spec, 1, [d, d]);
        attach(&mut state, &spec, energy);
        act(&mut state, &spec, Action::EndTurn);
        attach(&mut state, &spec, energy);
        act(&mut state, &spec, Action::EndTurn);
        attach(&mut state, &spec, energy);
        let outcome = act(&mut state, &spec, Action::Attack { attack_idx: 1 });
        assert!(matches!(
            outcome,
            StepOutcome::Chance {
                spec: ChanceSpec::FairCoin,
                ..
            }
        ));
        let damage = |state: &MatchState, seat| {
            state.player_view(&spec, P0).board[active_slot(seat)]
                .as_ref()
                .unwrap()
                .damage
        };
        for (coin, received) in [(0, 10), (1, 0)] {
            let mut branch = state.snapshot();
            branch.apply_chance(&spec, coin).unwrap();
            assert_eq!(damage(&branch, P1), 30);
            act(&mut branch, &spec, Action::Attack { attack_idx: 0 });
            assert_eq!(damage(&branch, P0), received);
            act(&mut branch, &spec, Action::EndTurn);
            act(&mut branch, &spec, Action::Attack { attack_idx: 0 });
            assert_eq!(damage(&branch, P0), received + 10);
        }
    }

    #[test]
    fn dig_heads_also_prevents_the_attacks_special_condition() {
        let d = id("TEF", "128");
        let opponent = id("TWM", "95");
        let energy = id("MEE", "13");
        let spec = fixture(
            &[(d, 8), (energy, 12)],
            &[(opponent, 8), (energy, 12)],
            7,
            2,
        );
        let mut s = setup(&spec, 1, [d, opponent]);
        attach(&mut s, &spec, energy);
        act(&mut s, &spec, Action::EndTurn);
        attach(&mut s, &spec, energy);
        act(&mut s, &spec, Action::EndTurn);
        attach(&mut s, &spec, energy);
        act(&mut s, &spec, Action::Attack { attack_idx: 1 });
        s.apply_chance(&spec, 1).unwrap();
        attach(&mut s, &spec, energy);
        act(&mut s, &spec, Action::Attack { attack_idx: 0 });
        let v = s.player_view(&spec, P0);
        let active = v.board[active_slot(P0)].as_ref().unwrap();
        assert_eq!(
            (active.root_def, active.damage, active.special_conditions),
            (Some(d), 0, 0)
        );
    }

    #[test]
    fn gwynn_draws_for_the_actual_number_of_eligible_discards() {
        let basic = id("TEF", "128");
        let rule_box = id("ASC", "142");
        let gwynn = id("PBL", "78");
        let spec = fixture(
            &[(basic, 30)],
            &[(basic, 13), (rule_box, 9), (gwynn, 8)],
            12,
            2,
        );
        let mut start = setup(&spec, 1, [basic, basic]);
        act(&mut start, &spec, Action::EndTurn);
        let initial_hand = start.player_view(&spec, P1).own_hand.len();
        for discarded in [1, 2] {
            let mut s = start.snapshot();
            act(&mut s, &spec, Action::PlayTrainer { def_id: gwynn });
            let actions = s.legal_actions(&spec);
            assert!(!actions.contains(&Action::Done));
            assert!(!actions.contains(&Action::ChooseCardDef { def_id: rule_box }));
            let choose = Action::ChooseCardDef { def_id: basic };
            act(&mut s, &spec, choose);
            act(
                &mut s,
                &spec,
                if discarded == 1 { Action::Done } else { choose },
            );
            let view = s.player_view(&spec, P1);
            assert_eq!(
                view.own_hand.len(),
                initial_hand - 1 - discarded + 3 * discarded
            );
            assert_eq!(
                view.own_discard.iter().filter(|&&id| id == basic).count(),
                discarded
            );
        }
    }

    #[test]
    fn ex_scaling_and_shred_have_distinct_targets_and_defense_flags() {
        let pool = compile_standard_card_pool().unwrap();
        // In the registered Standard pool every creature with a Rule Box is an ex.
        // Introducing another class requires a narrower filter for both attacks.
        for e in all_standard_cards()
            .iter()
            .filter(|e| e.supertype == CardSupertype::Creature)
        {
            assert_eq!(
                e.has_rule_box,
                e.canonical_name.ends_with(" ex"),
                "{}",
                e.canonical_name
            );
        }
        let d = &pool.card_defs[id("JTG", "121").0 as usize];
        for (slot, cost, base, per_unit, scale, ignore_defender_effects) in [
            (
                0,
                cost_c(1),
                0,
                60,
                DamageScale::BoardCount(Opponent, BoardFilter::RuleBox),
                false,
            ),
            (1, cost_c(3), 150, 0, DamageScale::None, true),
        ] {
            let attack = d.attacks[slot].unwrap();
            assert_eq!(attack.cost, cost);
            assert_eq!(
                pool.programs[attack.program.unwrap().0 as usize].instrs,
                [
                    Instr::DealScaledDamage {
                        base,
                        per_unit,
                        scale,
                        ignore_defender_effects
                    },
                    Instr::Halt
                ]
            );
        }
    }

    #[test]
    fn jamming_tower_suspends_the_fans_mandatory_energy_move() {
        let attacker = id("TEF", "128");
        let defender = id("ASC", "39");
        let energy = id("MEE", "10");
        let fan = id("TWM", "150");
        let tower = id("TWM", "153");
        let spec = fixture(
            &[(attacker, 15), (energy, 15)],
            &[(defender, 12), (fan, 9), (tower, 9)],
            12,
            2,
        );
        let mut state = setup(&spec, 1, [attacker, defender]);
        act(
            &mut state,
            &spec,
            Action::PlayBasicToBench { def_id: attacker },
        );
        attach(&mut state, &spec, energy);
        act(&mut state, &spec, Action::EndTurn);
        act(
            &mut state,
            &spec,
            Action::AttachTool {
                def_id: fan,
                slot: active_slot(P1) as u8,
            },
        );
        for suppressed in [false, true] {
            let mut s = state.snapshot();
            if suppressed {
                act(&mut s, &spec, Action::PlayTrainer { def_id: tower });
            }
            act(&mut s, &spec, Action::EndTurn);
            act(&mut s, &spec, Action::Attack { attack_idx: 0 });
            let bench = prizeline_core::bench_slot(P0, 0);
            if !suppressed {
                act(&mut s, &spec, Action::ChooseCardDef { def_id: energy });
                act(&mut s, &spec, Action::ChooseSlot { slot: bench as u8 });
            }
            let v = s.player_view(&spec, P0);
            assert_eq!(v.board[active_slot(P1)].as_ref().unwrap().damage, 10);
            assert_eq!(
                v.board[active_slot(P0)]
                    .as_ref()
                    .unwrap()
                    .attached_energy
                    .contains(&energy),
                suppressed
            );
            assert_eq!(
                v.board[bench]
                    .as_ref()
                    .unwrap()
                    .attached_energy
                    .contains(&energy),
                !suppressed
            );
        }
    }

    #[test]
    fn neo_upper_recomputes_the_same_attachment_when_host_evolves() {
        let basic = id("TWM", "128");
        let stage1 = id("TWM", "129");
        let stage2 = id("TWM", "130");
        let neo = id("TEF", "162");
        let opp = id("TEF", "128");
        let spec = fixture(
            &[(basic, 9), (stage1, 7), (stage2, 7), (neo, 7)],
            &[(opp, 30)],
            12,
            2,
        );
        let mut s = setup(&spec, 1, [basic, opp]);
        attach(&mut s, &spec, neo);
        act(&mut s, &spec, Action::EndTurn);
        act(&mut s, &spec, Action::EndTurn);
        let attack = Action::Attack { attack_idx: 1 };
        assert!(!s.legal_actions(&spec).contains(&attack));
        act(
            &mut s,
            &spec,
            Action::Evolve {
                def_id: stage1,
                slot: 0,
            },
        );
        assert!(
            !s.legal_actions(&spec)
                .contains(&Action::Attack { attack_idx: 0 })
        );
        act(&mut s, &spec, Action::EndTurn);
        act(&mut s, &spec, Action::EndTurn);
        act(
            &mut s,
            &spec,
            Action::Evolve {
                def_id: stage2,
                slot: 0,
            },
        );
        assert!(s.legal_actions(&spec).contains(&attack));
        assert_eq!(
            s.player_view(&spec, P0).board[0]
                .as_ref()
                .unwrap()
                .attached_energy,
            [neo]
        );
    }

    #[test]
    fn tenacious_tail_counts_a_benched_ex_and_legacy_changes_the_prize_award() {
        let basic = id("TEF", "128");
        let evolution = id("JTG", "121");
        let energy = id("MEE", "10");
        let legacy = id("TWM", "167");
        let other_ex = id("ASC", "142");
        let spec = fixture(
            &[(basic, 12), (evolution, 9), (energy, 9)],
            &[(basic, 12), (other_ex, 9), (legacy, 9)],
            12,
            2,
        );
        let mut start = setup(&spec, 1, [basic, basic]);
        attach(&mut start, &spec, energy);
        act(&mut start, &spec, Action::EndTurn);
        for (bench, attach_legacy, expected_prizes) in
            [(basic, false, 2), (other_ex, false, 1), (other_ex, true, 2)]
        {
            let mut s = start.snapshot();
            act(&mut s, &spec, Action::PlayBasicToBench { def_id: bench });
            if attach_legacy {
                attach(&mut s, &spec, legacy);
            }
            act(&mut s, &spec, Action::EndTurn);
            act(
                &mut s,
                &spec,
                Action::Evolve {
                    def_id: evolution,
                    slot: 0,
                },
            );
            act(&mut s, &spec, Action::Attack { attack_idx: 0 });
            let v = s.player_view(&spec, P0);
            assert_eq!(v.opp_discard.contains(&basic), bench == other_ex);
            assert_eq!(v.own_prizes_len, expected_prizes);
        }
    }

    #[test]
    fn tool_suppression_damp_and_ace_energy_are_bound_to_their_printings() {
        let pool = compile_standard_card_pool().unwrap();
        let card = |set, number| &pool.card_defs[id(set, number).0 as usize];
        assert_eq!(
            card("ASC", "39").passive,
            PassiveEffect::LockSelfKoAbilities
        );
        assert_eq!(
            card("TWM", "153").passive,
            PassiveEffect::DisableAllToolsStadium
        );
        let fan = card("TWM", "150").trigger.unwrap();
        assert_eq!(
            (fan.kind, fan.optional),
            (TriggerKind::OnActiveDamagedByOppAttack, false)
        );
        assert_eq!(
            pool.programs[fan.program.0 as usize].instrs,
            [Instr::MoveOppActiveEnergyToBench, Instr::Halt]
        );
        for (set, number, provision, passive) in [
            (
                "TEF",
                "162",
                EnergyProvision::Stage2AnyDual,
                PassiveEffect::None,
            ),
            (
                "TWM",
                "167",
                EnergyProvision::AnyElement(1),
                PassiveEffect::ReducePrizeTakenByOneOncePerGame,
            ),
        ] {
            let energy = card(set, number);
            assert!(energy.is_ace_spec);
            assert_eq!(
                (energy.energy_provision, energy.passive),
                (provision, passive)
            );
        }
    }
}
