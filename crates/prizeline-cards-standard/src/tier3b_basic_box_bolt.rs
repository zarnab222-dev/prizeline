//! Independently verified Standard printings for the Wave 3b shard (Basic Box / Raging Bolt).
//!
//! Every card here is authored from its public Limitless printing page (cited in
//! `ruling.source`) and the official 2026-02 rulebook. A card is registered only when
//! every printed effect maps exactly onto an existing IR primitive.
//!
//! Left out pending missing IR primitives:
//! - Wellspring Mask Ogerpon ex (TWM/64): Torrential Pump needs attack damage to a chosen
//!   opposing *Benched* creature only; `BenchSnipeDamage` offers every opposing slot
//!   (Active included) and there is no damage-to-selected-slot instruction.
//! - Iron Crown ex (TEF/81): Twin Shotels needs attack damage to 2 distinct chosen opposing
//!   creatures that ignores Weakness/Resistance and effects on them; only the Active has a
//!   raw-damage instruction (`DealRawActiveDamage`).
//! - Koraidon ex (ASC/121): Orichalcum Fang needs "one of your creatures was Knocked Out by
//!   damage from an attack during the opponent's last turn"; `Condition::OppKoLastTurn`
//!   is set by every opponent-turn Knock Out (e.g. damage counters from Abilities).

use crate::author::{CardDraft, attack, cost_c, prog, trigger};
use crate::traits::TRAIT_FUTURE;
use crate::{CardProvenance, CardVerificationStatus, PrintingAlias, StandardCardEntry};
use prizeline_core::TriggerKind;
use prizeline_core::bytecode::HostLockKind;
use prizeline_core::{BoardFilter, CardFilter, Condition, Element, EnergyCost, PickZone, RelSeat};
use prizeline_dsl::{
    BuildError, CardSupertype, CreatureStage, EffectCategory, ElementType, RulingRef, TrainerKind,
};

const fn verified(source: &'static str, note: &'static str) -> CardProvenance {
    CardProvenance {
        status: CardVerificationStatus::Verified,
        ruling: RulingRef { source, note },
    }
}

const BASIC_CREATURE: StandardCardEntry = StandardCardEntry {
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

/// Lasting effects expire at the start of turn `now + turns_ahead`: 3 spans the
/// attacker's next turn and is gone by the one after it.
const UNTIL_END_OF_NEXT_OWN_TURN: u8 = 3;

/// Hand size Wish Granter draws up to.
const WISH_GRANTER_HAND_SIZE: u8 = 7;

pub const ENTRIES: &[StandardCardEntry] = &[
    StandardCardEntry {
        canonical_name: "Iron Leaves ex",
        canonical_set: "TEF",
        canonical_number: "25",
        element: Some(ElementType::Grass),
        hp: 220,
        prize_value: 2,
        trait_mask: TRAIT_FUTURE,
        has_rule_box: true,
        categories: &[
            EffectCategory::ReactiveTrigger,
            EffectCategory::SwitchActive,
            EffectCategory::ActiveAttackDamage,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/TEF/25; https://pkmncards.com/card/iron-leaves-ex-temporal-forces-tef-025/ (Future tag)",
            "Future Basic Grass ex, 220 HP, weak Fire, retreat 1. Optional on-bench-from-hand trigger: swap it into the Active Spot, then optionally pull any number of attached Energy cards from the owner's other creatures onto it. [G][G][C] deals 180 and locks this creature out of attacking during its owner's next turn. Aliases SVP/128, TEF/186, TEF/203, TEF/213, PRE/176 checked identical.",
        ),
        ..BASIC_CREATURE
    },
    StandardCardEntry {
        canonical_name: "Chien-Pao",
        canonical_set: "SSP",
        canonical_number: "56",
        element: Some(ElementType::Water),
        hp: 120,
        categories: &[
            EffectCategory::ReactiveTrigger,
            EffectCategory::ActiveAttackDamage,
            EffectCategory::SelfBounceOrShuffle,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/SSP/56",
            "Basic Water, 120 HP, weak Metal, retreat 1. Optional on-bench-from-hand trigger discards whichever Stadium is in play (offered only while one is). [W][W][C] deals 120, then returns one Energy card attached to the attacker to its owner's hand. Alias SVP/152 checked identical.",
        ),
        ..BASIC_CREATURE
    },
    StandardCardEntry {
        canonical_name: "Glass Trumpet",
        canonical_set: "SCR",
        canonical_number: "135",
        supertype: CardSupertype::Trainer,
        stage: None,
        trainer_kind: Some(TrainerKind::Item),
        categories: &[EffectCategory::DiscardRecovery],
        provenance: verified(
            "https://limitlesstcg.com/cards/SCR/135",
            "Item, playable only while its user has a Tera creature in play. Pick 1 or 2 different Benched Colorless creatures of the user and attach one Basic Energy card from the user's discard pile to each. Aliases ASC/189, ASC/260, PRE/110 checked identical.",
        ),
        ..BASIC_CREATURE
    },
    StandardCardEntry {
        canonical_name: "Jirachi ex",
        canonical_set: "30C",
        canonical_number: "102",
        element: Some(ElementType::Metal),
        hp: 160,
        prize_value: 2,
        has_rule_box: true,
        categories: &[
            EffectCategory::DrawCards,
            EffectCategory::ActiveAttackDamage,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/30C/102",
            "Basic Metal ex, 160 HP, weak Fire, resists Grass, retreat 1. [C] draws until the attacker's hand holds 7 cards. [C][C][C] deals 150 to the defending Active without Weakness, Resistance, or any effects on that defender. Alias 30C/155 checked identical.",
        ),
        ..BASIC_CREATURE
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

/// Functional reprints, each page checked for identical stats and effect text.
pub const PRINTING_ALIASES: &[PrintingAlias] = &[
    // Iron Leaves ex
    alias("SVP", "128", "TEF", "25"),
    alias("TEF", "186", "TEF", "25"),
    alias("TEF", "203", "TEF", "25"),
    alias("TEF", "213", "TEF", "25"),
    alias("PRE", "176", "TEF", "25"),
    // Chien-Pao
    alias("SVP", "152", "SSP", "56"),
    // Glass Trumpet
    alias("ASC", "189", "SCR", "135"),
    alias("ASC", "260", "SCR", "135"),
    alias("PRE", "110", "SCR", "135"),
    // Jirachi ex
    alias("30C", "155", "30C", "102"),
];

pub fn author_card(entry: &StandardCardEntry) -> Option<Result<CardDraft, BuildError>> {
    use Element::{Fire, Grass, Metal, Water};
    use RelSeat::Actor;

    let built: Result<Option<CardDraft>, BuildError> = (|| {
        Ok(Some(match (entry.canonical_set, entry.canonical_number) {
            ("TEF", "25") => CardDraft {
                weakness: Some(Fire),
                retreat: 1,
                // Accepting the trigger is the "switch"; the Energy pull after it is
                // optional per pick (`Done`), and only reads the owner's other creatures.
                trigger: Some(trigger(TriggerKind::OnBenchFromHand, true, None, |b| {
                    b.move_own_energy_to_host(true);
                })?),
                attacks: vec![attack(EnergyCost::single(Grass, 2, 1), 180, |b| {
                    b.deal_active_damage(180)
                        .apply_host_lock(HostLockKind::CantAttack, UNTIL_END_OF_NEXT_OWN_TURN);
                })?],
                ..CardDraft::default()
            },
            ("SSP", "56") => CardDraft {
                weakness: Some(Metal),
                retreat: 1,
                trigger: Some(trigger(TriggerKind::OnBenchFromHand, true, None, |b| {
                    b.precondition(Condition::StadiumInPlay).discard_stadium();
                })?),
                attacks: vec![attack(EnergyCost::single(Water, 2, 1), 120, |b| {
                    b.deal_active_damage(120).move_host_energy(
                        1,
                        1,
                        CardFilter::AnyEnergy,
                        true,
                        false,
                    );
                })?],
                ..CardDraft::default()
            },
            ("SCR", "135") => CardDraft {
                trainer: Some(prog(|b| {
                    // A card that would do nothing cannot be played: besides the printed
                    // Tera gate, require a legal target and a Basic Energy to attach.
                    b.preconditions([
                        Condition::HasBoardMatching {
                            seat: Actor,
                            filter: BoardFilter::Tera,
                        },
                        Condition::HasBoardMatching {
                            seat: Actor,
                            filter: BoardFilter::BenchOfElement(Element::Colorless),
                        },
                        Condition::HasZoneMatching {
                            seat: Actor,
                            zone: PickZone::Discard,
                            filter: CardFilter::BasicEnergy,
                            min: 1,
                        },
                    ])
                    .attach_to_distinct_targets(
                        PickZone::Discard,
                        CardFilter::BasicEnergy,
                        BoardFilter::BenchOfElement(Element::Colorless),
                        1,
                        2,
                        0,
                        false,
                        0,
                    );
                })?),
                ..CardDraft::default()
            },
            ("30C", "102") => CardDraft {
                weakness: Some(Fire),
                resistance: Some(Grass),
                retreat: 1,
                attacks: vec![
                    attack(cost_c(1), 0, |b| {
                        b.draw_until_hand_size(WISH_GRANTER_HAND_SIZE);
                    })?,
                    attack(cost_c(3), 150, |b| {
                        b.deal_raw_active_damage(150, true);
                    })?,
                ],
                ..CardDraft::default()
            },
            _ => return Ok(None),
        }))
    })();
    built.transpose()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::traits::TRAIT_LILLIE;
    use crate::worlds_2026::{card_def_id, render_card_text, resolved_deck_def_ids};
    use crate::{
        PrintingId, all_standard_cards, compile_standard_card_pool, lookup_card,
        parse_and_validate_standard_deck, resolve_printing,
    };
    use prizeline_core::{
        Action, CardDefId, EffectKind, FormatConfig, Instr, MAX_BOARD_SLOTS, MatchSpec, MatchState,
        Phase, PlayerView, ProgramId, PromptKind, Seat, SettledBoardSlot, SettledEffect,
        SettledMainSnapshot, Stage, Supertype, TrainerKind as CoreTrainerKind, active_slot,
    };
    use prizeline_dsl::{render_program_text, verify_program, verify_ruling_ref};

    fn id(name: &str) -> CardDefId {
        card_def_id(name).unwrap_or_else(|| panic!("unknown card {name}"))
    }

    fn card(name: &str) -> (CardDefId, i32) {
        (id(name), 0)
    }

    fn basic(name: &str) -> SettledBoardSlot<'static> {
        SettledBoardSlot {
            root: Some(card(name)),
            turn_entered: 1,
            ..SettledBoardSlot::default()
        }
    }

    const OPP_ACTIVE: usize = active_slot(Seat::P1);

    struct Game {
        spec: MatchSpec,
        state: MatchState,
    }

    #[derive(Default)]
    struct Zones<'a> {
        deck_top: &'a [(CardDefId, i32)],
        hand: &'a [(CardDefId, i32)],
        discard: &'a [(CardDefId, i32)],
        effects: &'a [SettledEffect],
        stadium: Option<(CardDefId, i32, Seat)>,
    }

    impl Game {
        fn new(board: &[SettledBoardSlot<'_>; MAX_BOARD_SLOTS], zones: Zones<'_>) -> Self {
            let filler = card("Psychic Energy");
            let prize_cards = [filler; 6];
            let hands = [zones.hand, &[]];
            let discards = [zones.discard, &[]];
            let stadium_card: Vec<(CardDefId, i32)> =
                zones.stadium.map(|(d, e, _)| (d, e)).into_iter().collect();
            let deck = |seat: Seat, slots: &[SettledBoardSlot<'_>], top: &[(CardDefId, i32)]| {
                let s = seat as usize;
                let stadium: &[(CardDefId, i32)] = match zones.stadium {
                    Some((_, _, owner)) if owner == seat => &stadium_card,
                    _ => &[],
                };
                let in_play = slots
                    .iter()
                    .flat_map(|slot| {
                        slot.root
                            .iter()
                            .chain(slot.under_evolutions)
                            .chain(slot.attached_energy)
                            .chain(slot.attached_tools)
                    })
                    .copied()
                    .collect::<Vec<_>>();
                let mut pile = top.to_vec();
                pile.resize(
                    60 - in_play.len()
                        - prize_cards.len()
                        - hands[s].len()
                        - discards[s].len()
                        - stadium.len(),
                    filler,
                );
                let defs = in_play
                    .iter()
                    .chain(&prize_cards)
                    .chain(hands[s])
                    .chain(discards[s])
                    .chain(stadium)
                    .chain(&pile)
                    .map(|&(def, _)| def)
                    .collect::<Vec<_>>();
                (defs, pile)
            };
            let (p0, pile0) = deck(Seat::P0, &board[..OPP_ACTIVE], zones.deck_top);
            let (p1, pile1) = deck(Seat::P1, &board[OPP_ACTIVE..], &[]);
            let pool = compile_standard_card_pool().unwrap();
            let spec = MatchSpec::with_programs(
                FormatConfig::STANDARD_2026_02,
                pool.card_defs,
                pool.programs,
                &p0,
                &p1,
            )
            .unwrap();
            let snapshot = SettledMainSnapshot {
                run_seed: 17,
                episode_id: 0,
                turn: 3,
                first_seat: Seat::P0,
                active_seat: Seat::P0,
                flags: [0; 2],
                bench_limit: [5; 2],
                ability_group_used: [0; 2],
                effects: zones.effects,
                stadium: zones.stadium,
                stadium_partner: None,
                second_attack_only: false,
                board_slots: board,
                hand: hands,
                discard: discards,
                lost: [&[]; 2],
                deck: [&pile0, &pile1],
                prizes: [&prize_cards, &prize_cards],
            };
            let (state, _) = MatchState::from_settled_main_snapshot(&spec, &snapshot).unwrap();
            state.verify_invariants().unwrap();
            Self { spec, state }
        }

        fn view(&self) -> PlayerView {
            self.state.player_view(&self.spec, Seat::P0)
        }

        fn legal(&self) -> Vec<Action> {
            self.state.legal_actions(&self.spec).as_slice().to_vec()
        }

        fn act(&mut self, action: Action) {
            let legal = self.legal();
            self.state
                .apply_action(&self.spec, action)
                .unwrap_or_else(|e| panic!("{action:?} rejected ({e:?}); legal: {legal:?}"));
            self.state.verify_invariants().unwrap();
        }

        fn slot_def(&self, slot: usize) -> Option<CardDefId> {
            self.view().board[slot].as_ref().and_then(|s| s.root_def)
        }

        fn energy(&self, slot: usize) -> Vec<CardDefId> {
            let mut e = self.view().board[slot]
                .as_ref()
                .expect("occupied slot")
                .attached_energy
                .clone();
            e.sort();
            e
        }

        fn damage(&self, slot: usize) -> u16 {
            self.view().board[slot]
                .as_ref()
                .expect("occupied slot")
                .damage
        }
    }

    fn sorted(mut v: Vec<CardDefId>) -> Vec<CardDefId> {
        v.sort();
        v
    }

    fn count(v: &[CardDefId], def: CardDefId) -> usize {
        v.iter().filter(|&&d| d == def).count()
    }

    fn program_of(pid: Option<ProgramId>) -> Vec<Instr> {
        let pool = compile_standard_card_pool().unwrap();
        pool.programs[pid.expect("program-backed").0 as usize]
            .instrs
            .clone()
    }

    // -----------------------------------------------------------------------
    // Registry, compilation, admission, rendering
    // -----------------------------------------------------------------------

    #[test]
    fn every_shard_card_is_verified_compiles_renders_and_resolves_aliases() {
        let pool = compile_standard_card_pool().unwrap();
        let names: Vec<&str> = all_standard_cards()
            .iter()
            .filter(|c| !c.is_basic_energy() && c.canonical_name != "Switch")
            .map(|c| c.canonical_name)
            .collect();

        for entry in ENTRIES {
            let name = entry.canonical_name;
            assert_eq!(entry.provenance.status, CardVerificationStatus::Verified);
            verify_ruling_ref(&entry.provenance.ruling).unwrap();
            let url = format!(
                "https://limitlesstcg.com/cards/{}/{}",
                entry.canonical_set, entry.canonical_number
            );
            assert!(
                entry.provenance.ruling.source.starts_with(&url),
                "{name}: ruling source must lead with {url}"
            );
            assert!(author_card(entry).is_some_and(|d| d.is_ok()), "{name}");

            let idx = resolve_printing(&PrintingId::new(
                entry.canonical_set,
                entry.canonical_number,
            ))
            .unwrap();
            let def = &pool.card_defs[idx];
            assert_eq!(def.id, CardDefId(idx as u16));
            assert_eq!(idx, id(name).0 as usize);

            let mut pids: Vec<ProgramId> = def
                .attacks
                .iter()
                .flatten()
                .map(|a| a.program.expect("attack is program-backed"))
                .collect();
            pids.extend(def.ability.and_then(|a| a.program));
            pids.extend(def.trainer_program);
            pids.extend(def.trigger.map(|t| t.program));
            assert!(!pids.is_empty(), "{name}: has programs");
            for pid in pids {
                let prog = &pool.programs[pid.0 as usize];
                verify_program(prog).unwrap_or_else(|e| panic!("{name}: {e:?}"));
                assert!(!render_program_text(prog).trim().is_empty(), "{name}");
            }

            let text = &pool.card_text[idx];
            assert_eq!(text, &render_card_text(entry, def, &pool.programs));
            assert!(!text.trim().is_empty(), "{name}: non-empty rendered text");
            for other in &names {
                assert!(
                    !text.contains(other),
                    "{name}: rendered text leaks card name '{other}'"
                );
            }
        }

        assert_eq!(PRINTING_ALIASES.len(), 10);
        for a in PRINTING_ALIASES {
            let target = lookup_card(&PrintingId::new(a.set, a.number))
                .unwrap_or_else(|| panic!("alias {} {} unresolved", a.set, a.number));
            assert_eq!(
                (target.canonical_set, target.canonical_number),
                (a.canonical_set, a.canonical_number)
            );
        }
        // Blocked printings stay unregistered rather than approximated.
        for (set, number) in [("TWM", "64"), ("TEF", "81"), ("ASC", "121")] {
            assert!(lookup_card(&PrintingId::new(set, number)).is_none());
        }
    }

    #[test]
    fn printings_and_aliases_enter_a_standard_deck() {
        let deck = parse_and_validate_standard_deck(
            "\
2 Iron Leaves ex TEF 25
1 Iron Leaves ex PRE 176
1 Iron Leaves ex SVP 128
3 Chien-Pao SSP 56
1 Chien-Pao SVP 152
2 Glass Trumpet SCR 135
1 Glass Trumpet PRE 110
1 Glass Trumpet ASC 260
3 Jirachi ex 30C 102
1 Jirachi ex 30C 155
44 Grass Energy SVE 1",
        )
        .unwrap();
        let ids = resolved_deck_def_ids(&deck);
        for (name, n) in [
            ("Iron Leaves ex", 4),
            ("Chien-Pao", 4),
            ("Glass Trumpet", 4),
            ("Jirachi ex", 4),
        ] {
            assert_eq!(count(&ids, id(name)), n, "{name}");
        }
        assert!(matches!(
            parse_and_validate_standard_deck(
                "4 Jirachi ex 30C 102\n1 Jirachi ex 30C 155\n55 Grass Energy SVE 1"
            ),
            Err(crate::DecklistError::TooManyCopies { .. })
        ));
    }

    #[test]
    fn compiled_stats_match_the_printings() {
        use Element::{Colorless, Fire, Grass, Metal, Water};
        let pool = compile_standard_card_pool().unwrap();
        for (name, element, hp, weakness, resistance, retreat, prizes, traits, attacks) in [
            (
                "Iron Leaves ex",
                Grass,
                220,
                Some(Fire),
                None,
                1,
                2,
                TRAIT_FUTURE,
                vec![(EnergyCost::single(Grass, 2, 1), 180)],
            ),
            (
                "Chien-Pao",
                Water,
                120,
                Some(Metal),
                None,
                1,
                1,
                0,
                vec![(EnergyCost::single(Water, 2, 1), 120)],
            ),
            (
                "Jirachi ex",
                Metal,
                160,
                Some(Fire),
                Some(Grass),
                1,
                2,
                0,
                vec![
                    (EnergyCost::colorless(1), 0),
                    (EnergyCost::colorless(3), 150),
                ],
            ),
        ] {
            let def = &pool.card_defs[id(name).0 as usize];
            assert_eq!(def.supertype, Supertype::Creature, "{name}");
            assert_eq!(def.stage, Some(Stage::Basic), "{name}");
            assert_eq!(def.element, element, "{name}");
            assert_ne!(def.element, Colorless, "{name}");
            assert_eq!(def.hp, hp, "{name}");
            assert_eq!(def.weakness, weakness, "{name}");
            assert_eq!(def.resistance, resistance, "{name}");
            assert_eq!(def.retreat_cost, retreat, "{name}");
            assert_eq!(def.prize_value, prizes, "{name}");
            assert_eq!(def.has_rule_box, prizes == 2, "{name}");
            assert_eq!(def.trait_mask, traits, "{name}");
            assert!(!def.is_tera && !def.is_ace_spec, "{name}");
            assert!(def.ability.is_none() && def.evolves_from_species.is_none());
            let got: Vec<_> = def
                .attacks
                .iter()
                .flatten()
                .map(|a| (a.cost, a.base_damage))
                .collect();
            assert_eq!(got, attacks, "{name}");
        }
        for name in ["Iron Leaves ex", "Chien-Pao"] {
            let trig = pool.card_defs[id(name).0 as usize].trigger.unwrap();
            assert_eq!(trig.kind, TriggerKind::OnBenchFromHand, "{name}");
            assert!(trig.optional, "{name}");
            assert_eq!(
                trig.named_group_bit, None,
                "{name}: per-copy, no named group"
            );
        }
        let trumpet = &pool.card_defs[id("Glass Trumpet").0 as usize];
        assert_eq!(trumpet.supertype, Supertype::Trainer);
        assert_eq!(trumpet.trainer_kind, Some(CoreTrainerKind::Item));
        assert!(!trumpet.is_ace_spec && trumpet.trainer_program.is_some());

        let jirachi = &pool.card_defs[id("Jirachi ex").0 as usize];
        assert_eq!(
            program_of(jirachi.attacks[1].unwrap().program)[0],
            Instr::DealRawActiveDamage {
                base: 150,
                ignore_defender_effects: true,
            }
        );
    }

    // -----------------------------------------------------------------------
    // Iron Leaves ex
    // -----------------------------------------------------------------------

    fn iron_leaves_board(
        active_energy: &'static [(CardDefId, i32)],
        bench_energy: &'static [(CardDefId, i32)],
    ) -> [SettledBoardSlot<'static>; MAX_BOARD_SLOTS] {
        let mut board = [SettledBoardSlot::default(); MAX_BOARD_SLOTS];
        board[0] = SettledBoardSlot {
            attached_energy: active_energy,
            ..basic("Dunsparce")
        };
        board[1] = SettledBoardSlot {
            attached_energy: bench_energy,
            ..basic("Chien-Pao")
        };
        board[OPP_ACTIVE] = basic("Lillie's Clefairy ex");
        board
    }

    #[test]
    fn iron_leaves_switches_in_and_pulls_chosen_energy_from_other_creatures() {
        let active_energy: &'static [(CardDefId, i32)] =
            Box::leak(Box::new([card("Grass Energy"), card("Water Energy")]));
        let bench_energy: &'static [(CardDefId, i32)] =
            Box::leak(Box::new([card("Psychic Energy")]));
        let board = iron_leaves_board(active_energy, bench_energy);
        let hand = [card("Iron Leaves ex")];
        let mut game = Game::new(
            &board,
            Zones {
                hand: &hand,
                ..Zones::default()
            },
        );
        let leaves = id("Iron Leaves ex");
        game.act(Action::PlayBasicToBench { def_id: leaves });
        assert_eq!(game.view().prompt_kind, PromptKind::VmConfirmTrigger);
        assert_eq!(
            game.legal(),
            vec![
                Action::ChooseCount { count: 0 },
                Action::ChooseCount { count: 1 }
            ]
        );

        // Declining leaves the board untouched.
        let mut declined = Game {
            spec: game.spec.clone(),
            state: game.state.snapshot(),
        };
        declined.act(Action::ChooseCount { count: 0 });
        assert_eq!(declined.view().phase, Phase::Main);
        assert_eq!(declined.slot_def(0), Some(id("Dunsparce")));
        assert_eq!(declined.slot_def(2), Some(leaves));
        assert!(declined.energy(2).is_empty());

        // Accepting swaps it into the Active Spot, then offers the other creatures'
        // Energy (the old Active now sits on the Bench) plus `Done`.
        game.act(Action::ChooseCount { count: 1 });
        assert_eq!(game.slot_def(0), Some(leaves));
        assert_eq!(game.slot_def(2), Some(id("Dunsparce")));
        assert_eq!(game.view().prompt_kind, PromptKind::VmChooseSlot);
        let legal = game.legal();
        assert_eq!(
            sorted_actions(legal),
            sorted_actions(vec![
                Action::ChooseSlot { slot: 1 },
                Action::ChooseSlot { slot: 2 },
                Action::Done,
            ])
        );
        // Two distinct Energy on the old Active: choose which one to move.
        game.act(Action::ChooseSlot { slot: 2 });
        assert_eq!(game.view().prompt_kind, PromptKind::VmChooseCardDef);
        game.act(Action::ChooseCardDef {
            def_id: id("Water Energy"),
        });
        game.act(Action::ChooseSlot { slot: 1 });
        // Stop early: the Grass Energy stays behind.
        assert!(game.legal().contains(&Action::Done));
        game.act(Action::Done);
        assert_eq!(game.view().phase, Phase::Main);
        assert_eq!(
            game.energy(0),
            sorted(vec![id("Water Energy"), id("Psychic Energy")])
        );
        assert_eq!(game.energy(2), vec![id("Grass Energy")]);
        assert!(game.energy(1).is_empty());
    }

    fn sorted_actions(mut v: Vec<Action>) -> Vec<String> {
        let mut s: Vec<String> = v.drain(..).map(|a| format!("{a:?}")).collect();
        s.sort();
        s
    }

    #[test]
    fn iron_leaves_switch_happens_even_with_no_energy_to_move() {
        let board = iron_leaves_board(&[], &[]);
        let hand = [card("Iron Leaves ex")];
        let mut game = Game::new(
            &board,
            Zones {
                hand: &hand,
                ..Zones::default()
            },
        );
        game.act(Action::PlayBasicToBench {
            def_id: id("Iron Leaves ex"),
        });
        game.act(Action::ChooseCount { count: 1 });
        assert_eq!(game.view().phase, Phase::Main);
        assert_eq!(game.slot_def(0), Some(id("Iron Leaves ex")));
        assert_eq!(game.slot_def(2), Some(id("Dunsparce")));
    }

    #[test]
    fn prism_edge_hits_180_then_cannot_attack_next_turn_only() {
        let energy: &'static [(CardDefId, i32)] = Box::leak(Box::new([
            card("Grass Energy"),
            card("Grass Energy"),
            card("Water Energy"),
        ]));
        let mut board = [SettledBoardSlot::default(); MAX_BOARD_SLOTS];
        board[0] = SettledBoardSlot {
            attached_energy: energy,
            ..basic("Iron Leaves ex")
        };
        board[OPP_ACTIVE] = basic("Lillie's Clefairy ex");
        board[OPP_ACTIVE + 1] = basic("Dunsparce");
        let mut game = Game::new(&board, Zones::default());
        game.act(Action::Attack { attack_idx: 0 });
        assert_eq!(game.damage(OPP_ACTIVE), 180);

        // Opponent's turn passes; on the attacker's next turn it cannot attack.
        assert_eq!(game.view().active_seat, Seat::P1);
        game.act(Action::EndTurn);
        assert_eq!(game.view().active_seat, Seat::P0);
        assert_eq!(game.view().phase, Phase::Main);
        assert!(!game.legal().contains(&Action::Attack { attack_idx: 0 }));
        game.act(Action::EndTurn);
        game.act(Action::EndTurn);
        assert_eq!(game.view().active_seat, Seat::P0);
        assert!(game.legal().contains(&Action::Attack { attack_idx: 0 }));
    }

    // -----------------------------------------------------------------------
    // Chien-Pao
    // -----------------------------------------------------------------------

    fn chien_pao_bench_game(stadium: Option<Seat>) -> Game {
        let mut board = [SettledBoardSlot::default(); MAX_BOARD_SLOTS];
        board[0] = basic("Dunsparce");
        board[OPP_ACTIVE] = basic("Lillie's Clefairy ex");
        let hand: &'static [(CardDefId, i32)] = Box::leak(Box::new([card("Chien-Pao")]));
        Game::new(
            &board,
            Zones {
                hand,
                stadium: stadium.map(|s| (id("Forest of Vitality"), 0, s)),
                ..Zones::default()
            },
        )
    }

    #[test]
    fn snow_sink_discards_either_players_stadium_only_when_accepted() {
        let pao = id("Chien-Pao");
        let forest = id("Forest of Vitality");
        for owner in [Seat::P0, Seat::P1] {
            let mut game = chien_pao_bench_game(Some(owner));
            game.act(Action::PlayBasicToBench { def_id: pao });
            assert_eq!(game.view().prompt_kind, PromptKind::VmConfirmTrigger);

            let mut declined = Game {
                spec: game.spec.clone(),
                state: game.state.snapshot(),
            };
            declined.act(Action::ChooseCount { count: 0 });
            assert_eq!(declined.view().stadium, Some((forest, owner)));

            game.act(Action::ChooseCount { count: 1 });
            let view = game.view();
            assert_eq!(view.phase, Phase::Main);
            assert_eq!(view.stadium, None);
            let discard = if owner == Seat::P0 {
                &view.own_discard
            } else {
                &view.opp_discard
            };
            assert_eq!(
                discard,
                &vec![forest],
                "{owner:?}'s Stadium goes to its owner"
            );
        }
    }

    #[test]
    fn snow_sink_is_not_offered_without_a_stadium() {
        let mut game = chien_pao_bench_game(None);
        game.act(Action::PlayBasicToBench {
            def_id: id("Chien-Pao"),
        });
        let view = game.view();
        assert_eq!(view.phase, Phase::Main);
        assert_eq!(
            view.board[1].as_ref().unwrap().root_def,
            Some(id("Chien-Pao"))
        );
    }

    #[test]
    fn icicle_loop_hits_120_then_returns_one_chosen_energy_to_hand() {
        let energy: &'static [(CardDefId, i32)] = Box::leak(Box::new([
            card("Water Energy"),
            card("Water Energy"),
            card("Grass Energy"),
        ]));
        let mut board = [SettledBoardSlot::default(); MAX_BOARD_SLOTS];
        board[0] = SettledBoardSlot {
            attached_energy: energy,
            ..basic("Chien-Pao")
        };
        board[OPP_ACTIVE] = basic("Lillie's Clefairy ex");
        let mut game = Game::new(&board, Zones::default());
        game.act(Action::Attack { attack_idx: 0 });
        assert_eq!(game.damage(OPP_ACTIVE), 120);
        assert_eq!(game.view().prompt_kind, PromptKind::VmChooseCardDef);
        // Mandatory: exactly one Energy card, no early `Done`.
        assert_eq!(
            sorted_actions(game.legal()),
            sorted_actions(vec![
                Action::ChooseCardDef {
                    def_id: id("Water Energy")
                },
                Action::ChooseCardDef {
                    def_id: id("Grass Energy")
                },
            ])
        );
        game.act(Action::ChooseCardDef {
            def_id: id("Grass Energy"),
        });
        let view = game.view();
        assert_eq!(view.active_seat, Seat::P1, "only one Energy returns");
        assert_eq!(count(&view.own_hand, id("Grass Energy")), 1);
        assert_eq!(game.energy(0), vec![id("Water Energy"); 2]);
    }

    // -----------------------------------------------------------------------
    // Glass Trumpet
    // -----------------------------------------------------------------------

    fn trumpet_board(active: &str) -> [SettledBoardSlot<'static>; MAX_BOARD_SLOTS] {
        let mut board = [SettledBoardSlot::default(); MAX_BOARD_SLOTS];
        board[0] = basic(active);
        board[1] = basic("Dunsparce");
        board[2] = basic("Meowth ex");
        board[3] = basic("Chien-Pao");
        board[OPP_ACTIVE] = basic("Teal Mask Ogerpon ex");
        board
    }

    const TRUMPET_DISCARD: [&str; 3] = ["Grass Energy", "Water Energy", "Enriching Energy"];

    fn trumpet_game(
        board: &[SettledBoardSlot<'_>; MAX_BOARD_SLOTS],
        discard: &[(CardDefId, i32)],
    ) -> Game {
        let hand = [card("Glass Trumpet")];
        Game::new(
            board,
            Zones {
                hand: &hand,
                discard,
                ..Zones::default()
            },
        )
    }

    #[test]
    fn glass_trumpet_needs_own_tera_a_benched_colorless_and_basic_energy_in_discard() {
        let play = Action::PlayTrainer {
            def_id: id("Glass Trumpet"),
        };
        let discard: Vec<_> = TRUMPET_DISCARD.iter().map(|n| card(n)).collect();

        // Own Tera Active: playable.
        let game = trumpet_game(&trumpet_board("Teal Mask Ogerpon ex"), &discard);
        assert!(game.legal().contains(&play));
        // Only the opponent has a Tera creature: not playable.
        let game = trumpet_game(&trumpet_board("Iron Leaves ex"), &discard);
        assert!(!game.legal().contains(&play));
        // No Basic Energy in the discard pile (Special Energy does not count).
        let game = trumpet_game(
            &trumpet_board("Teal Mask Ogerpon ex"),
            &[card("Enriching Energy")],
        );
        assert!(!game.legal().contains(&play));
        // No Benched Colorless creature (the Colorless Active does not count).
        let mut board = trumpet_board("Teal Mask Ogerpon ex");
        board[1] = SettledBoardSlot::default();
        board[2] = SettledBoardSlot::default();
        let game = trumpet_game(&board, &discard);
        assert!(!game.legal().contains(&play));
        let mut board = trumpet_board("Dunsparce");
        board[1] = basic("Teal Mask Ogerpon ex");
        board[2] = SettledBoardSlot::default();
        let game = trumpet_game(&board, &discard);
        assert!(!game.legal().contains(&play));
    }

    #[test]
    fn glass_trumpet_attaches_one_discarded_basic_energy_to_each_of_two_distinct_colorless() {
        let discard: Vec<_> = TRUMPET_DISCARD.iter().map(|n| card(n)).collect();
        let board = trumpet_board("Teal Mask Ogerpon ex");
        let mut game = trumpet_game(&board, &discard);
        game.act(Action::PlayTrainer {
            def_id: id("Glass Trumpet"),
        });
        assert_eq!(game.view().prompt_kind, PromptKind::VmChooseSlot);
        // Only Benched Colorless creatures; at least one must be chosen.
        assert_eq!(
            sorted_actions(game.legal()),
            sorted_actions(vec![
                Action::ChooseSlot { slot: 1 },
                Action::ChooseSlot { slot: 2 }
            ])
        );
        game.act(Action::ChooseSlot { slot: 1 });
        assert_eq!(
            sorted_actions(game.legal()),
            sorted_actions(vec![
                Action::ChooseCardDef {
                    def_id: id("Grass Energy")
                },
                Action::ChooseCardDef {
                    def_id: id("Water Energy")
                },
            ])
        );
        game.act(Action::ChooseCardDef {
            def_id: id("Water Energy"),
        });
        // The first host cannot be chosen twice.
        assert_eq!(
            sorted_actions(game.legal()),
            sorted_actions(vec![Action::ChooseSlot { slot: 2 }, Action::Done])
        );
        game.act(Action::ChooseSlot { slot: 2 });
        game.act(Action::ChooseCardDef {
            def_id: id("Grass Energy"),
        });
        let view = game.view();
        assert_eq!(view.phase, Phase::Main);
        assert_eq!(game.energy(1), vec![id("Water Energy")]);
        assert_eq!(game.energy(2), vec![id("Grass Energy")]);
        assert!(game.energy(3).is_empty() && game.energy(0).is_empty());
        assert_eq!(
            sorted(view.own_discard.clone()),
            sorted(vec![id("Enriching Energy"), id("Glass Trumpet")])
        );
    }

    #[test]
    fn glass_trumpet_may_stop_after_one_target() {
        let discard = [card("Grass Energy"), card("Grass Energy")];
        let board = trumpet_board("Teal Mask Ogerpon ex");
        let mut game = trumpet_game(&board, &discard);
        game.act(Action::PlayTrainer {
            def_id: id("Glass Trumpet"),
        });
        game.act(Action::ChooseSlot { slot: 2 });
        game.act(Action::ChooseCardDef {
            def_id: id("Grass Energy"),
        });
        game.act(Action::Done);
        assert_eq!(game.view().phase, Phase::Main);
        assert_eq!(game.energy(2), vec![id("Grass Energy")]);
        assert!(game.energy(1).is_empty());
        assert_eq!(count(&game.view().own_discard, id("Grass Energy")), 1);
    }

    // -----------------------------------------------------------------------
    // Jirachi ex
    // -----------------------------------------------------------------------

    fn jirachi_board(
        energy: &'static [(CardDefId, i32)],
    ) -> [SettledBoardSlot<'static>; MAX_BOARD_SLOTS] {
        let mut board = [SettledBoardSlot::default(); MAX_BOARD_SLOTS];
        board[0] = SettledBoardSlot {
            attached_energy: energy,
            ..basic("Jirachi ex")
        };
        board[OPP_ACTIVE] = basic("Lillie's Clefairy ex");
        board
    }

    #[test]
    fn wish_granter_draws_up_to_seven_and_never_discards() {
        let energy: &'static [(CardDefId, i32)] = Box::leak(Box::new([card("Grass Energy")]));
        for (hand_size, expected) in [(0usize, 7usize), (3, 7), (7, 7), (9, 9)] {
            let hand = vec![card("Water Energy"); hand_size];
            let mut game = Game::new(
                &jirachi_board(energy),
                Zones {
                    hand: &hand,
                    ..Zones::default()
                },
            );
            let deck_before = game.view().own_deck_len as usize;
            game.act(Action::Attack { attack_idx: 0 });
            let view = game.state.player_view(&game.spec, Seat::P0);
            assert_eq!(view.own_hand.len(), expected, "hand {hand_size}");
            assert_eq!(
                deck_before - view.own_deck_len as usize,
                expected - hand_size,
                "hand {hand_size}"
            );
            assert_eq!(game.damage(OPP_ACTIVE), 0);
        }
    }

    #[test]
    fn swift_ignores_weakness_and_defender_damage_reduction() {
        let energy: &'static [(CardDefId, i32)] = Box::leak(Box::new([
            card("Grass Energy"),
            card("Grass Energy"),
            card("Grass Energy"),
        ]));
        // The defender is weak to Metal (2x would KO its 190 HP) and carries a lasting
        // 30-damage reduction; neither applies.
        let def =
            &compile_standard_card_pool().unwrap().card_defs[id("Lillie's Clefairy ex").0 as usize];
        assert_eq!(def.weakness, Some(Element::Metal));
        assert_eq!(def.trait_mask, TRAIT_LILLIE);
        let reduction = [SettledEffect {
            kind: EffectKind::ReduceDamageTakenHost,
            subject_seat: Seat::P1,
            subject_slot: Some(OPP_ACTIVE as u8),
            expiry_turn: 10,
            expiry_phase: Phase::TurnStartDraw,
            param: 30,
            extra: 0,
            source_slot: None,
        }];
        for effects in [&[][..], &reduction[..]] {
            let mut game = Game::new(
                &jirachi_board(energy),
                Zones {
                    effects,
                    ..Zones::default()
                },
            );
            game.act(Action::Attack { attack_idx: 1 });
            assert_eq!(game.damage(OPP_ACTIVE), 150);
        }
    }
}
