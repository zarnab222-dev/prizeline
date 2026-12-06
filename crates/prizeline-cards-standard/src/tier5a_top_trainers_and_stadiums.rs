//! Independently verified Standard printings for Wave 6 shard 5a (top Trainers & Stadiums).
//!
//! Every card is authored from its public Limitless printing page (cited in `ruling.source`)
//! and the official 2026-02 rulebook; notes paraphrase mechanics, never printed text.
//!
//! Exactness arguments that are not visible from the IR alone (each pinned by a test):
//! - "ex" (and Kieran's "ex or V") map to `RuleBox`: every Rule Box creature in the compiled
//!   2026-02 Standard pool is an ex and none is a V (`rule_box_means_ex_and_no_v_is_registered`).
//! - Team Rocket's Factory reads the played-Supporter trait mask; every registered Supporter
//!   carries `TRAIT_TEAM_ROCKET` iff its name starts with "Team Rocket's"
//!   (`team_rocket_supporter_trait_matches_the_name`).
//! - AZ's Tranquility heals the outgoing ex *before* the switch. The actor's own switch can
//!   neither be shielded nor declined once a Benched creature exists (the precondition), the
//!   heal is position-independent, and switch triggers are queued until the program ends, so
//!   nothing observes the order; the healed body is exactly the creature moved to the Bench.
//! - Clemont's Quick Wit and Dark Bell gate playability on having at least one creature the
//!   effect can act on (project convention: a card that would do nothing cannot be played).

use crate::traits::TRAIT_TEAM_ROCKET;
use crate::{
    CardProvenance, PrintingAlias, StandardCardEntry, alias,
    author::{CardDraft, ability, pick, prog, trigger},
    verified,
};
use prizeline_core::bytecode::{Comparison, SlotAction, SlotTarget};
use prizeline_core::predicates::{Position as SlotPosition, Predicates, SlotPred};
use prizeline_core::spec::CostScope;
use prizeline_core::{
    BoardFilter, COND_CONFUSED, CardFilter, Condition, Element, PassiveEffect, PickDest, PickZone,
    RelSeat::{Actor, Opponent},
    TriggerKind,
};
use prizeline_dsl::{
    BuildError, CardSupertype, EffectCategory as Effect, ProgramBuilder, TrainerKind, VerifyError,
};

const fn trainer(
    canonical_name: &'static str,
    canonical_set: &'static str,
    canonical_number: &'static str,
    kind: TrainerKind,
    categories: &'static [Effect],
    provenance: CardProvenance,
) -> StandardCardEntry {
    StandardCardEntry {
        canonical_name,
        canonical_set,
        canonical_number,
        supertype: CardSupertype::Trainer,
        stage: None,
        trainer_kind: Some(kind),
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
    }
}

pub const ENTRIES: &[StandardCardEntry] = &[
    trainer(
        "Kieran",
        "TWM",
        "154",
        TrainerKind::Supporter,
        &[Effect::SwitchActive, Effect::ContinuousStatModifier],
        verified(
            "https://limitlesstcg.com/cards/TWM/154",
            "Pick one mode: swap the user's Active with a Benched creature they pick (offered only with a Bench), or for the rest of this turn the user's attacks deal 30 extra damage to an opposing Active ex or V, added before Weakness/Resistance.",
        ),
    ),
    trainer(
        "Black Belt's Training",
        "JTG",
        "143",
        TrainerKind::Supporter,
        &[Effect::ContinuousStatModifier],
        verified(
            "https://limitlesstcg.com/cards/JTG/143",
            "For the rest of this turn the user's attacks deal 40 extra damage to an opposing Active ex (V creatures excluded), added before Weakness/Resistance.",
        ),
    ),
    StandardCardEntry {
        trait_mask: TRAIT_TEAM_ROCKET,
        ..trainer(
            "Team Rocket's Factory",
            "DRI",
            "173",
            TrainerKind::Stadium,
            &[Effect::DrawCards],
            verified(
                "https://limitlesstcg.com/cards/DRI/173",
                "Stadium usable once in each player's own turn, by whichever player's turn it is, only after that player has played a Team Rocket's Supporter from hand this turn: they may draw two cards.",
            ),
        )
    },
    trainer(
        "Xerosic's Machinations",
        "SFA",
        "64",
        TrainerKind::Supporter,
        &[],
        verified(
            "https://limitlesstcg.com/cards/SFA/64",
            "The opponent picks and discards hand cards until three remain; playable only while the opponent holds more than three cards.",
        ),
    ),
    trainer(
        "Nighttime Mine",
        "ASC",
        "197",
        TrainerKind::Stadium,
        &[Effect::ContinuousStatModifier],
        verified(
            "https://limitlesstcg.com/cards/ASC/197",
            "While this Stadium is in play, attacks of every Tera creature on both sides need one additional Colorless Energy.",
        ),
    ),
    trainer(
        "Gladion's Final Battle",
        "PBL",
        "77",
        TrainerKind::Supporter,
        &[Effect::ContinuousStatModifier],
        verified(
            "https://limitlesstcg.com/cards/PBL/77",
            "Playable only as the final card in hand. For the rest of this turn, attacks by the user's creatures without a Rule Box deal 80 extra damage to the opposing Active, added before Weakness/Resistance.",
        ),
    ),
    trainer(
        "Dark Bell",
        "PBL",
        "75",
        TrainerKind::Item,
        &[Effect::ApplySpecialCondition],
        verified(
            "https://limitlesstcg.com/cards/PBL/75",
            "Each Active creature, on either side, that is not Darkness becomes Confused; unplayable when both Actives are Darkness.",
        ),
    ),
    trainer(
        "Clemont's Quick Wit",
        "SSP",
        "167",
        TrainerKind::Supporter,
        &[],
        verified(
            "https://limitlesstcg.com/cards/SSP/167",
            "Remove up to 60 damage from every Lightning creature the user has in play; needs at least one damaged friendly Lightning creature.",
        ),
    ),
    trainer(
        "Powerglass",
        "SFA",
        "63",
        TrainerKind::Tool,
        &[Effect::ReactiveTrigger, Effect::DiscardRecovery],
        verified(
            "https://limitlesstcg.com/cards/SFA/63",
            "Tool. When its owner's turn ends (after any attack, before Checkup), if the holder is in the Active Spot, the owner may move one Basic Energy from their discard onto the holder.",
        ),
    ),
    trainer(
        "AZ's Tranquility",
        "CRI",
        "76",
        TrainerKind::Supporter,
        &[Effect::SwitchActive],
        verified(
            "https://limitlesstcg.com/cards/CRI/76",
            "Needs a friendly Benched creature. Swap the user's Active with a Benched creature they pick; when the creature sent to the Bench is an ex, remove up to 80 damage from it.",
        ),
    ),
];

pub const PRINTING_ALIASES: &[PrintingAlias] = &[
    alias("TWM", "206", "TWM", "154"),
    alias("TWM", "218", "TWM", "154"),
    alias("PRE", "113", "TWM", "154"),
    alias("PRE", "174", "TWM", "154"),
    alias("JTG", "144", "JTG", "143"),
    alias("JTG", "145", "JTG", "143"),
    alias("SVP", "219", "JTG", "143"),
    alias("SVP", "220", "JTG", "143"),
    alias("PRE", "96", "JTG", "143"),
    alias("PRE", "97", "JTG", "143"),
    alias("PRE", "98", "JTG", "143"),
    alias("PRE", "99", "JTG", "143"),
    alias("ASC", "255", "JTG", "143"),
    alias("ASC", "203", "DRI", "173"),
    alias("SFA", "89", "SFA", "64"),
    alias("PBL", "108", "PBL", "77"),
    alias("PBL", "118", "PBL", "77"),
    alias("PBL", "106", "PBL", "75"),
    alias("SSP", "229", "SSP", "167"),
    alias("SSP", "243", "SSP", "167"),
    alias("SFA", "97", "SFA", "63"),
    alias("CRI", "106", "CRI", "76"),
    alias("CRI", "120", "CRI", "76"),
];

/// Opposing Active ex (or V; none is registered). Pinned by `rule_box_means_ex_and_no_v_is_registered`.
const ACTIVE_EX: BoardFilter = BoardFilter::ActiveAndRuleBox;

/// Every element a non-Darkness creature can have.
const NON_DARKNESS: [Element; 9] = [
    Element::Colorless,
    Element::Grass,
    Element::Fire,
    Element::Water,
    Element::Lightning,
    Element::Psychic,
    Element::Fighting,
    Element::Metal,
    Element::Dragon,
];

fn trainer_draft(f: impl FnOnce(&mut ProgramBuilder)) -> Result<CardDraft, BuildError> {
    Ok(CardDraft {
        trainer: Some(prog(f)?),
        ..CardDraft::default()
    })
}

fn slot_pred(preds: &mut Predicates, pred: SlotPred) -> Result<BoardFilter, BuildError> {
    preds
        .slot(pred)
        .map_err(|e| BuildError::Verify(VerifyError::InvalidPredicate(e)))
}

fn predicated_trainer(
    draft: CardDraft,
    preds: &Predicates,
    f: impl FnOnce(&mut ProgramBuilder),
) -> Result<CardDraft, BuildError> {
    let mut b = ProgramBuilder::new();
    f(&mut b);
    Ok(CardDraft {
        trainer: Some(b.build_with_predicates(preds)?),
        ..draft
    })
}

fn dark_bell(draft: CardDraft, preds: &mut Predicates) -> Result<CardDraft, BuildError> {
    let mut unconfused = Vec::with_capacity(NON_DARKNESS.len());
    for e in NON_DARKNESS {
        unconfused.push(slot_pred(
            preds,
            SlotPred {
                position: SlotPosition::Active,
                element: Some(e),
                missing_condition_mask: COND_CONFUSED,
                ..SlotPred::default()
            },
        )?);
    }
    predicated_trainer(draft, preds, |b| {
        b.any_preconditions([Actor, Opponent].into_iter().flat_map(|seat| {
            unconfused
                .iter()
                .map(move |&filter| Condition::ActiveMatches { seat, filter })
        }));
        for seat in [Actor, Opponent] {
            b.unless(active_is(seat, Element::Darkness), |b| {
                b.apply_condition(seat, COND_CONFUSED);
            });
        }
    })
}

fn clemonts_quick_wit(draft: CardDraft, preds: &mut Predicates) -> Result<CardDraft, BuildError> {
    let damaged_lightning = slot_pred(
        preds,
        SlotPred {
            element: Some(Element::Lightning),
            damaged: Some(true),
            ..SlotPred::default()
        },
    )?;
    predicated_trainer(draft, preds, |b| {
        b.precondition(Condition::HasBoardMatching {
            seat: Actor,
            filter: damaged_lightning,
        })
        .heal_board_filtered(BoardFilter::HasElement(Element::Lightning), 60);
    })
}

fn gladions_final_battle(
    draft: CardDraft,
    preds: &mut Predicates,
) -> Result<CardDraft, BuildError> {
    let no_rule_box = slot_pred(
        preds,
        SlotPred {
            rule_box: Some(false),
            ..SlotPred::default()
        },
    )?;
    predicated_trainer(draft, preds, |b| {
        b.precondition(Condition::HandSizeExactExcludingSelf(0))
            .add_turn_damage_boost(no_rule_box, BoardFilter::ActiveOnly, 80);
    })
}

const fn active_is(seat: prizeline_core::RelSeat, element: Element) -> Condition {
    Condition::ActiveMatches {
        seat,
        filter: BoardFilter::HasElement(element),
    }
}

pub fn author_card(entry: &StandardCardEntry) -> Option<Result<CardDraft, BuildError>> {
    let build = || -> Result<Option<CardDraft>, BuildError> {
        let draft = match (entry.canonical_set, entry.canonical_number) {
            ("TWM", "154") => trainer_draft(|b| {
                let switch = b.declare_label();
                let boost = b.declare_label();
                b.choose_mode_to_when(&[
                    (Some(Condition::HasBenchCreature(Actor)), switch),
                    (None, boost),
                ])
                .bind_label(switch)
                .switch_active(Actor)
                .halt()
                .bind_label(boost)
                .add_turn_damage_boost(BoardFilter::Any, ACTIVE_EX, 30);
            })?,
            ("JTG", "143") => trainer_draft(|b| {
                b.add_turn_damage_boost(BoardFilter::Any, ACTIVE_EX, 40);
            })?,
            ("DRI", "173") => CardDraft {
                stadium_ability: Some(ability(None, false, |b| {
                    b.preconditions([
                        Condition::SupporterPlayedThisTurn {
                            trait_mask: TRAIT_TEAM_ROCKET,
                        },
                        Condition::DeckNonEmpty(Actor),
                    ])
                    .draw(Actor, 2);
                })?),
                ..CardDraft::default()
            },
            ("SFA", "64") => trainer_draft(|b| {
                b.precondition(Condition::HandSize {
                    seat: Opponent,
                    cmp: Comparison::Gt,
                    n: 3,
                })
                .discard_hand_down_to(Opponent, 3);
            })?,
            ("ASC", "197") => CardDraft {
                passive: PassiveEffect::AttackCostModifier {
                    scope: CostScope::Stadium(BoardFilter::Tera),
                    colorless_delta: 1,
                    any_type_reduction: 0,
                    ignore_colorless: false,
                },
                ..CardDraft::default()
            },
            ("PBL", "77") => CardDraft {
                with_predicates: Some(gladions_final_battle),
                ..CardDraft::default()
            },
            ("PBL", "75") => CardDraft {
                with_predicates: Some(dark_bell),
                ..CardDraft::default()
            },
            ("SSP", "167") => CardDraft {
                with_predicates: Some(clemonts_quick_wit),
                ..CardDraft::default()
            },
            ("SFA", "63") => CardDraft {
                trigger: Some(trigger(TriggerKind::OnOwnerEndOfTurn, true, None, |b| {
                    b.preconditions([
                        Condition::HostIsActive,
                        Condition::HasZoneMatching {
                            seat: Actor,
                            zone: PickZone::Discard,
                            filter: CardFilter::BasicEnergy,
                            min: 1,
                        },
                    ]);
                    pick(
                        b,
                        PickZone::Discard,
                        CardFilter::BasicEnergy,
                        1,
                        1,
                        PickDest::AttachToHost,
                        true,
                    );
                })?),
                ..CardDraft::default()
            },
            ("CRI", "76") => trainer_draft(|b| {
                b.precondition(Condition::HasBenchCreature(Actor))
                    .switch_active(Actor)
                    .slot_op(SlotTarget::Selected, SlotAction::HealIfRuleBox(80));
            })?,
            _ => return Ok(None),
        };
        Ok(Some(draft))
    };
    build().transpose()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_harness::*;
    use crate::{
        all_standard_cards, compile_standard_card_pool, parse_and_validate_standard_deck,
        worlds_2026::resolved_deck_def_ids,
    };
    use prizeline_core::{Action, CardDefId, Phase, Seat, SettledBoardSlot, Supertype};
    use prizeline_dsl::{EnergyKind, verify_ruling_ref};

    const CONFIRM: Action = Action::ChooseCount { count: 1 };
    const DECLINE: Action = Action::ChooseCount { count: 0 };
    const MODE_SWITCH: Action = Action::ChooseCount { count: 0 };
    const MODE_BOOST: Action = Action::ChooseCount { count: 1 };

    #[derive(Default)]
    struct Zones<'a> {
        hand: &'a [&'a str],
        discard: &'a [&'a str],
        opp_hand: &'a [&'a str],
        stadium: Option<(&'a str, Seat)>,
    }

    fn game(board: Board<'_>, zones: &Zones<'_>) -> Game {
        let mut pos = Position::on(board);
        pos.run_seed = 23;
        pos.hand = [cards(zones.hand), cards(zones.opp_hand)];
        pos.discard[0] = cards(zones.discard);
        pos.stadium = zones.stadium.map(|(name, owner)| (card(name), owner));
        pos.game()
    }

    fn damaged(name: &str, damage: u16) -> SettledBoardSlot<'static> {
        SettledBoardSlot {
            damage,
            ..basic(name)
        }
    }

    fn confused(g: &Game, slot: usize) -> bool {
        g.slot(slot).special_conditions & COND_CONFUSED != 0
    }

    /// Damage `attacker` (one Colorless attack, Grass Energy attached, no Bench) deals to
    /// `defender` after optionally playing `supporter` (which must not prompt).
    fn attack_damage(attacker: &str, defender: &str, supporter: Option<&str>) -> u16 {
        let energy = [card("Grass Energy")];
        let mut board = board_with(attacker, defender);
        board[0] = slot(attacker, &energy);
        let hand: Vec<&str> = supporter.into_iter().chain(["Ultra Ball"]).collect();
        let mut g = game(
            board,
            &Zones {
                hand: &hand,
                ..Zones::default()
            },
        );
        if let Some(name) = supporter {
            g.act(play(name));
            assert_eq!(g.view().phase, Phase::Main);
        }
        g.act(ATTACK_0);
        g.damage(OPP)
    }

    #[test]
    fn every_printing_is_verified_and_every_alias_imports() {
        assert_eq!(ENTRIES.len(), 10);
        assert_shard_verified(ENTRIES, PRINTING_ALIASES);
        let pool = compile_standard_card_pool().unwrap();
        for entry in ENTRIES {
            verify_ruling_ref(&entry.provenance.ruling).unwrap();
            assert_eq!(
                entry.provenance.ruling.source,
                format!(
                    "https://limitlesstcg.com/cards/{}/{}",
                    entry.canonical_set, entry.canonical_number
                )
            );
            let text = &pool.card_text[id(entry.canonical_name).0 as usize];
            assert!(!text.contains("No effect."), "{text}");
        }
        let deck = parse_and_validate_standard_deck(
            "4 Rellor TEF 23\n\
             1 Kieran TWM 154\n1 Kieran TWM 206\n1 Kieran TWM 218\n1 Kieran PRE 174\n\
             1 Black Belt's Training JTG 145\n1 Black Belt's Training SVP 220\n1 Black Belt's Training PRE 98\n1 Black Belt's Training ASC 255\n\
             1 Team Rocket's Factory DRI 173\n1 Team Rocket's Factory ASC 203\n\
             1 Xerosic's Machinations SFA 64\n1 Xerosic's Machinations SFA 89\n\
             1 Nighttime Mine ASC 197\n\
             1 Gladion's Final Battle PBL 77\n1 Gladion's Final Battle PBL 108\n1 Gladion's Final Battle PBL 118\n\
             1 Dark Bell PBL 75\n1 Dark Bell PBL 106\n\
             1 Clemont's Quick Wit SSP 167\n1 Clemont's Quick Wit SSP 229\n1 Clemont's Quick Wit SSP 243\n\
             1 Powerglass SFA 63\n1 Powerglass SFA 97\n\
             1 AZ's Tranquility CRI 76\n1 AZ's Tranquility CRI 106\n1 AZ's Tranquility CRI 120\n\
             30 Grass Energy MEE 9",
        )
        .unwrap();
        let deck = resolved_deck_def_ids(&deck);
        let expected = [
            ("Kieran", 4),
            ("Black Belt's Training", 4),
            ("Team Rocket's Factory", 2),
            ("Xerosic's Machinations", 2),
            ("Nighttime Mine", 1),
            ("Gladion's Final Battle", 3),
            ("Dark Bell", 2),
            ("Clemont's Quick Wit", 3),
            ("Powerglass", 2),
            ("AZ's Tranquility", 3),
        ];
        let mut at = 4;
        for (name, n) in expected {
            assert!(deck[at..at + n].iter().all(|&d| d == id(name)), "{name}");
            at += n;
        }
        assert_eq!(at, 30);
    }

    #[test]
    fn compiled_faces_match_the_printings() {
        use prizeline_core::TrainerKind as K;
        let pool = compile_standard_card_pool().unwrap();
        let def = |name: &str| pool.card_defs[id(name).0 as usize];
        for (name, kind) in [
            ("Kieran", K::Supporter),
            ("Black Belt's Training", K::Supporter),
            ("Team Rocket's Factory", K::Stadium),
            ("Xerosic's Machinations", K::Supporter),
            ("Nighttime Mine", K::Stadium),
            ("Gladion's Final Battle", K::Supporter),
            ("Dark Bell", K::Item),
            ("Clemont's Quick Wit", K::Supporter),
            ("Powerglass", K::Tool),
            ("AZ's Tranquility", K::Supporter),
        ] {
            let d = def(name);
            assert_eq!(d.supertype, Supertype::Trainer, "{name}");
            assert_eq!(d.trainer_kind, Some(kind), "{name}");
            assert!(!d.is_ace_spec && !d.has_rule_box, "{name}");
            let program_backed = !matches!(kind, K::Stadium | K::Tool);
            assert_eq!(d.trainer_program.is_some(), program_backed, "{name}");
        }
        assert!(def("Team Rocket's Factory").stadium_ability.is_some());
        assert_eq!(
            def("Nighttime Mine").passive,
            PassiveEffect::AttackCostModifier {
                scope: CostScope::Stadium(BoardFilter::Tera),
                colorless_delta: 1,
                any_type_reduction: 0,
                ignore_colorless: false,
            }
        );
        let glass = def("Powerglass").trigger.unwrap();
        assert_eq!(
            (glass.kind, glass.optional),
            (TriggerKind::OnOwnerEndOfTurn, true)
        );
        assert_eq!(def("Powerglass").passive, PassiveEffect::None);
    }

    #[test]
    fn rule_box_means_ex_and_no_v_is_registered() {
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
            assert!(
                !e.canonical_name.ends_with(" V")
                    && !e.canonical_name.ends_with(" VSTAR")
                    && !e.canonical_name.ends_with(" VMAX"),
                "{} would need a V filter for Kieran",
                e.canonical_name
            );
        }
    }

    #[test]
    fn team_rocket_supporter_trait_matches_the_name() {
        let mut rockets = 0;
        for e in all_standard_cards()
            .iter()
            .filter(|e| e.trainer_kind == Some(TrainerKind::Supporter))
        {
            let named = e.canonical_name.starts_with("Team Rocket's");
            assert_eq!(
                e.trait_mask & TRAIT_TEAM_ROCKET != 0,
                named,
                "{}",
                e.canonical_name
            );
            rockets += usize::from(named);
        }
        assert!(rockets > 0);
    }

    // --- Kieran ---------------------------------------------------------------------------

    #[test]
    fn kieran_boost_hits_only_an_opposing_active_ex_before_weakness() {
        let base = attack_damage("Rellor", "Meowth ex", None);
        assert_eq!(base, 30);
        // Without a Bench the switch mode is unavailable, so the boost is applied directly.
        assert_eq!(attack_damage("Rellor", "Meowth ex", Some("Kieran")), 60);
        assert_eq!(attack_damage("Rellor", "Dhelmise", Some("Kieran")), 30);
        // Fighting into a Fighting-weak ex: (20 + 30) x 2.
        assert_eq!(attack_damage("Mankey", "Meowth ex", None), 40);
        assert_eq!(attack_damage("Mankey", "Meowth ex", Some("Kieran")), 100);
    }

    #[test]
    fn kieran_offers_both_modes_with_a_bench_and_the_switch_mode_grants_no_boost() {
        let energy = [card("Grass Energy")];
        let mut board = board_with("Rellor", "Meowth ex");
        board[0] = slot("Rellor", &energy);
        board[OWN_BENCH] = basic("Zeraora");
        let zones = Zones {
            hand: &["Kieran"],
            ..Zones::default()
        };
        let mut g = game(board, &zones);
        g.act(play("Kieran"));
        // Mode 0 switches, mode 1 boosts.
        assert_eq!(g.legal_actions(), [MODE_SWITCH, MODE_BOOST]);
        let mut boosted = g.fork();
        g.act(MODE_SWITCH);
        assert_eq!(g.legal_actions(), [target(OWN_BENCH)]);
        g.act(target(OWN_BENCH));
        assert_eq!(g.slot_def(0), Some(id("Zeraora")));
        assert_eq!(g.slot_def(OWN_BENCH), Some(id("Rellor")));

        boosted.act(MODE_BOOST);
        assert_eq!(boosted.view().phase, Phase::Main);
        assert_eq!(boosted.slot_def(0), Some(id("Rellor")));
        boosted.act(ATTACK_0);
        assert_eq!(boosted.damage(OPP), 60);
    }

    // --- Black Belt's Training ------------------------------------------------------------

    #[test]
    fn black_belts_training_adds_forty_to_an_active_ex_before_weakness() {
        assert_eq!(
            attack_damage("Rellor", "Meowth ex", Some("Black Belt's Training")),
            70
        );
        assert_eq!(
            attack_damage("Rellor", "Dhelmise", Some("Black Belt's Training")),
            30
        );
        assert_eq!(
            attack_damage("Mankey", "Meowth ex", Some("Black Belt's Training")),
            120
        );
    }

    // --- Gladion's Final Battle -----------------------------------------------------------

    #[test]
    fn gladions_final_battle_must_be_the_last_card_in_hand() {
        let board = board_with("Rellor", "Dhelmise");
        let g = game(
            board,
            &Zones {
                hand: &["Gladion's Final Battle", "Ultra Ball"],
                ..Zones::default()
            },
        );
        assert!(!g.legal(play("Gladion's Final Battle")));
        let g = game(
            board,
            &Zones {
                hand: &["Gladion's Final Battle"],
                ..Zones::default()
            },
        );
        assert!(g.legal(play("Gladion's Final Battle")));
    }

    fn gladion_damage(attacker: &str, energy: &[Card], defender: &str) -> u16 {
        let mut board = board_with(attacker, defender);
        board[0] = slot(attacker, energy);
        let mut g = game(
            board,
            &Zones {
                hand: &["Gladion's Final Battle"],
                ..Zones::default()
            },
        );
        g.act(play("Gladion's Final Battle"));
        assert_eq!(g.view().own_hand, Vec::<CardDefId>::new());
        g.act(ATTACK_0);
        g.damage(OPP)
    }

    #[test]
    fn gladions_final_battle_boosts_only_non_rule_box_attackers() {
        let one = [card("Grass Energy")];
        let three = [card("Grass Energy"); 3];
        // Any opposing Active, ex or not.
        assert_eq!(gladion_damage("Rellor", &one, "Dhelmise"), 110);
        assert_eq!(gladion_damage("Rellor", &one, "Meowth ex"), 110);
        // Before Weakness: (20 + 80) x 2 into a 260 HP Fighting-weak ex.
        assert_eq!(gladion_damage("Mankey", &one, "Bloodmoon Ursaluna ex"), 200);
        // A Rule Box attacker gets nothing.
        assert_eq!(gladion_damage("Meowth ex", &three, "Dhelmise"), 60);
    }

    // --- Team Rocket's Factory ------------------------------------------------------------

    fn factory_game(deck: &[&str], hand: &[&str]) -> Game {
        let mut pos = Position::on(board_with("Rellor", "Dhelmise"));
        pos.run_seed = 29;
        pos.pad = Pad::Discard;
        pos.deck[0] = cards(deck);
        pos.hand[0] = cards(hand);
        pos.stadium = Some((card("Team Rocket's Factory"), Seat::P1));
        pos.game()
    }

    fn play_petrel(g: &mut Game, take: Option<&str>) {
        g.act(play("Team Rocket's Petrel"));
        match take {
            Some(name) => g.act(choose(name)),
            None => g.act(Action::Done),
        };
        g.settle();
        assert_eq!(g.view().phase, Phase::Main);
    }

    #[test]
    fn team_rockets_factory_needs_a_team_rocket_supporter_played_this_turn() {
        let deck = ["Ultra Ball", "Hassel", "Lucian", "Rellor"];
        let g = factory_game(&deck, &["Black Belt's Training", "Team Rocket's Petrel"]);
        assert!(!g.legal(STADIUM_ACTION));
        // A Supporter outside the Team Rocket's family does not unlock it.
        let mut other = g.fork();
        other.act(play("Black Belt's Training"));
        assert!(!other.legal(STADIUM_ACTION));

        let mut g = g;
        play_petrel(&mut g, None);
        assert!(g.legal(STADIUM_ACTION));
        let hand = g.view().own_hand.len();
        let deck_len = g.view().own_deck_len;
        g.act(STADIUM_ACTION);
        assert_eq!(g.view().phase, Phase::Main);
        assert_eq!(g.view().own_hand.len(), hand + 2);
        assert_eq!(g.view().own_deck_len, deck_len - 2);
        // Once per turn.
        assert!(!g.legal(STADIUM_ACTION));
    }

    #[test]
    fn team_rockets_factory_draws_what_is_left_and_is_unusable_on_an_empty_deck() {
        let mut g = factory_game(&["Ultra Ball", "Hassel"], &["Team Rocket's Petrel"]);
        play_petrel(&mut g, Some("Ultra Ball"));
        assert_eq!(g.view().own_deck_len, 1);
        g.act(STADIUM_ACTION);
        assert_eq!(g.view().own_deck_len, 0);
        assert_eq!(
            sorted(g.view().own_hand),
            sorted(vec![id("Ultra Ball"), id("Hassel")])
        );

        let mut g = factory_game(&["Ultra Ball"], &["Team Rocket's Petrel"]);
        play_petrel(&mut g, Some("Ultra Ball"));
        assert_eq!(g.view().own_deck_len, 0);
        assert!(!g.legal(STADIUM_ACTION));
    }

    // --- Xerosic's Machinations -----------------------------------------------------------

    #[test]
    fn xerosics_machinations_needs_more_than_three_opposing_hand_cards() {
        let board = board_with("Rellor", "Dhelmise");
        for (opp_hand, legal) in [
            (&["Ultra Ball", "Hassel", "Lucian"][..], false),
            (&["Ultra Ball", "Hassel", "Lucian", "Rellor"][..], true),
        ] {
            let g = game(
                board,
                &Zones {
                    hand: &["Xerosic's Machinations"],
                    opp_hand,
                    ..Zones::default()
                },
            );
            assert_eq!(g.legal(play("Xerosic's Machinations")), legal);
        }
    }

    #[test]
    fn xerosics_machinations_lets_the_opponent_discard_down_to_three() {
        let mut g = game(
            board_with("Rellor", "Dhelmise"),
            &Zones {
                hand: &["Xerosic's Machinations", "Ultra Ball"],
                opp_hand: &["Ultra Ball", "Hassel", "Lucian", "Rellor", "Dhelmise"],
                ..Zones::default()
            },
        );
        g.act(play("Xerosic's Machinations"));
        assert!(!g.legal(Action::Done));
        g.act_p1(choose("Hassel"));
        g.act_p1(choose("Dhelmise"));
        assert_eq!(g.state.chooser(), Seat::P0);
        assert_eq!(g.view().phase, Phase::Main);
        let opp = g.opp_view();
        assert_eq!(
            sorted(opp.own_hand),
            sorted(vec![id("Ultra Ball"), id("Lucian"), id("Rellor")])
        );
        assert_eq!(
            sorted(opp.own_discard),
            sorted(vec![id("Hassel"), id("Dhelmise")])
        );
        // The user draws nothing and keeps the rest of their hand.
        assert_eq!(g.view().own_hand, [id("Ultra Ball")]);
    }

    // --- Nighttime Mine -------------------------------------------------------------------

    #[test]
    fn nighttime_mine_adds_one_colorless_to_tera_attacks_only() {
        let one = [card("Water Energy")];
        let two = [card("Water Energy"); 2];
        for (stadium, energy, tera_can_attack) in [
            (None, &one[..], true),
            (Some(("Nighttime Mine", Seat::P1)), &one[..], false),
            (Some(("Nighttime Mine", Seat::P0)), &two[..], true),
        ] {
            let mut board = board_with("Wellspring Mask Ogerpon ex", "Dhelmise");
            board[0] = slot("Wellspring Mask Ogerpon ex", energy);
            let g = game(
                board,
                &Zones {
                    stadium,
                    ..Zones::default()
                },
            );
            assert_eq!(
                g.legal(ATTACK_0),
                tera_can_attack,
                "{stadium:?} {}",
                energy.len()
            );
        }
        // A non-Tera attacker is untouched.
        let energy = [card("Grass Energy")];
        let mut board = board_with("Rellor", "Dhelmise");
        board[0] = slot("Rellor", &energy);
        let g = game(
            board,
            &Zones {
                stadium: Some(("Nighttime Mine", Seat::P0)),
                ..Zones::default()
            },
        );
        assert!(g.legal(ATTACK_0));
    }

    #[test]
    fn nighttime_mine_also_taxes_the_opponents_tera_attacks() {
        let one = [card("Water Energy")];
        let two = [card("Water Energy"); 2];
        for (energy, can_attack) in [(&one[..], false), (&two[..], true)] {
            let mut board = board_with("Rellor", "Wellspring Mask Ogerpon ex");
            board[OPP] = slot("Wellspring Mask Ogerpon ex", energy);
            let mut g = game(
                board,
                &Zones {
                    stadium: Some(("Nighttime Mine", Seat::P0)),
                    ..Zones::default()
                },
            );
            g.act(Action::EndTurn);
            g.settle();
            assert_eq!(g.state.chooser(), Seat::P1);
            assert_eq!(g.legal(ATTACK_0), can_attack, "{}", energy.len());
        }
    }

    // --- Dark Bell ------------------------------------------------------------------------

    #[test]
    fn dark_bell_confuses_every_non_darkness_active() {
        for (own, opp, own_conf, opp_conf) in [
            ("Rellor", "Dhelmise", true, true),
            ("Yveltal", "Dhelmise", false, true),
            ("Rellor", "Yveltal", true, false),
        ] {
            let mut g = game(
                board_with(own, opp),
                &Zones {
                    hand: &["Dark Bell"],
                    ..Zones::default()
                },
            );
            g.act(play("Dark Bell"));
            assert_eq!(g.view().phase, Phase::Main);
            assert_eq!(
                (confused(&g, 0), confused(&g, OPP)),
                (own_conf, opp_conf),
                "{own} {opp}"
            );
            assert_eq!(g.view().own_discard, [id("Dark Bell")]);
        }
    }

    #[test]
    fn dark_bell_is_unplayable_when_both_actives_are_darkness() {
        let g = game(
            board_with("Yveltal", "N's Zorua"),
            &Zones {
                hand: &["Dark Bell"],
                ..Zones::default()
            },
        );
        assert!(!g.legal(play("Dark Bell")));
    }

    // --- Clemont's Quick Wit --------------------------------------------------------------

    #[test]
    fn clemonts_quick_wit_needs_a_damaged_friendly_lightning_creature() {
        for (own, own_bench, opp) in [
            // Only a non-Lightning creature is damaged.
            (damaged("Rellor", 40), basic("Zeraora"), basic("Dhelmise")),
            // Only the opponent's Lightning creature is damaged.
            (
                basic("Zeraora"),
                basic("Rellor"),
                damaged("Tapu Koko ex", 50),
            ),
        ] {
            let mut board = empty_board();
            board[0] = own;
            board[OWN_BENCH] = own_bench;
            board[OPP] = opp;
            let g = game(
                board,
                &Zones {
                    hand: &["Clemont's Quick Wit"],
                    ..Zones::default()
                },
            );
            assert!(!g.legal(play("Clemont's Quick Wit")));
        }
    }

    #[test]
    fn clemonts_quick_wit_heals_sixty_from_each_friendly_lightning_creature() {
        let mut board = empty_board();
        board[0] = damaged("Zeraora", 80);
        board[OWN_BENCH] = damaged("Zekrom", 30);
        board[OWN_BENCH + 1] = damaged("Rellor", 40);
        board[OWN_BENCH + 2] = basic("Iono's Wattrel");
        board[OPP] = damaged("Tapu Koko ex", 50);
        let mut g = game(
            board,
            &Zones {
                hand: &["Clemont's Quick Wit"],
                ..Zones::default()
            },
        );
        g.act(play("Clemont's Quick Wit"));
        assert_eq!(g.view().phase, Phase::Main);
        assert_eq!(g.damage(0), 20);
        assert_eq!(g.damage(OWN_BENCH), 0);
        assert_eq!(g.damage(OWN_BENCH + 1), 40);
        assert_eq!(g.damage(OWN_BENCH + 2), 0);
        assert_eq!(g.damage(OPP), 50);
    }

    // --- Powerglass -----------------------------------------------------------------------

    fn powerglass_game(on_bench: bool, discard: &[&str]) -> Game {
        let tool = [card("Powerglass")];
        let mut board = board_with("Rellor", "Dhelmise");
        let host = if on_bench { OWN_BENCH } else { 0 };
        if on_bench {
            board[OWN_BENCH] = basic("Zeraora");
        }
        board[host] = SettledBoardSlot {
            attached_tools: &tool,
            ..board[host]
        };
        game(
            board,
            &Zones {
                discard,
                ..Zones::default()
            },
        )
    }

    #[test]
    fn powerglass_may_attach_a_basic_energy_from_discard_to_its_active_host_at_turn_end() {
        let mut g = powerglass_game(false, &["Ultra Ball", "Grass Energy", "Water Energy"]);
        g.act(Action::EndTurn);
        assert_eq!(g.legal_actions(), [DECLINE, CONFIRM]);
        let mut declined = g.fork();
        g.act(CONFIRM);
        assert!(!g.legal(choose("Ultra Ball")) && !g.legal(Action::Done));
        g.act(choose("Water Energy"));
        g.settle();
        assert_eq!(g.state.chooser(), Seat::P1);
        assert_eq!(g.energy(0), [id("Water Energy")]);
        assert_eq!(
            sorted(g.view().own_discard),
            sorted(vec![id("Ultra Ball"), id("Grass Energy")])
        );

        declined.act(DECLINE);
        declined.settle();
        assert_eq!(declined.state.chooser(), Seat::P1);
        assert!(declined.energy(0).is_empty());
        assert_eq!(declined.view().own_discard.len(), 3);
    }

    #[test]
    fn powerglass_does_nothing_on_the_bench_or_without_basic_energy_in_discard() {
        for (on_bench, discard) in [
            (true, &["Grass Energy"][..]),
            (false, &["Ultra Ball", "Hassel"][..]),
        ] {
            let mut g = powerglass_game(on_bench, discard);
            g.act(Action::EndTurn);
            g.settle();
            assert_eq!(g.state.chooser(), Seat::P1, "{on_bench} {discard:?}");
            assert!(g.energy(0).is_empty());
            assert_eq!(g.view().own_discard.len(), discard.len());
        }
        // A Special Energy in the discard is not a Basic Energy.
        let special = all_standard_cards()
            .iter()
            .find(|e| e.energy_kind == Some(EnergyKind::Special))
            .unwrap()
            .canonical_name;
        let mut g = powerglass_game(false, &[special]);
        g.act(Action::EndTurn);
        g.settle();
        assert_eq!(g.state.chooser(), Seat::P1);
        assert!(g.energy(0).is_empty());
    }

    // --- AZ's Tranquility -----------------------------------------------------------------

    #[test]
    fn azs_tranquility_needs_a_bench() {
        let g = game(
            board_with("Meowth ex", "Dhelmise"),
            &Zones {
                hand: &["AZ's Tranquility"],
                ..Zones::default()
            },
        );
        assert!(!g.legal(play("AZ's Tranquility")));
    }

    fn az_after(active: SettledBoardSlot<'static>, chosen: usize) -> Game {
        let mut board = board_with("Rellor", "Dhelmise");
        board[0] = active;
        board[OWN_BENCH] = damaged("Zeraora", 30);
        board[OWN_BENCH + 1] = damaged("Latias ex", 90);
        let mut g = game(
            board,
            &Zones {
                hand: &["AZ's Tranquility"],
                ..Zones::default()
            },
        );
        g.act(play("AZ's Tranquility"));
        assert_eq!(
            g.legal_actions(),
            [target(OWN_BENCH), target(OWN_BENCH + 1)]
        );
        g.act(target(chosen));
        assert_eq!(g.view().phase, Phase::Main);
        g
    }

    #[test]
    fn azs_tranquility_heals_eighty_from_an_ex_it_moved_to_the_bench() {
        let g = az_after(damaged("Meowth ex", 120), OWN_BENCH);
        assert_eq!(g.slot_def(0), Some(id("Zeraora")));
        assert_eq!(g.slot_def(OWN_BENCH), Some(id("Meowth ex")));
        assert_eq!(g.damage(OWN_BENCH), 40);
        // The incoming Active and the other Benched ex are untouched.
        assert_eq!(g.damage(0), 30);
        assert_eq!(g.damage(OWN_BENCH + 1), 90);

        // The heal follows the outgoing ex into whichever Bench slot it lands in (floored at
        // zero) and never touches the incoming ex.
        let g = az_after(damaged("Meowth ex", 50), OWN_BENCH + 1);
        assert_eq!(g.slot_def(0), Some(id("Latias ex")));
        assert_eq!(g.damage(0), 90);
        assert_eq!(g.damage(OWN_BENCH + 1), 0);
    }

    #[test]
    fn azs_tranquility_heals_nothing_when_the_outgoing_creature_is_not_ex() {
        let g = az_after(damaged("Rellor", 40), OWN_BENCH + 1);
        assert_eq!(g.slot_def(OWN_BENCH + 1), Some(id("Rellor")));
        assert_eq!(g.damage(OWN_BENCH + 1), 40);
        assert_eq!(g.damage(0), 90);
    }
}
