//! Independently verified Standard printings for the Wave 3b shard (Basic Box / Raging Bolt).
//!
//! Every card here is authored from its public Limitless printing page (cited in
//! `ruling.source`) and the official 2026-02 rulebook. A card is registered only when
//! every printed effect maps exactly onto an existing IR primitive.
//!
//! Left out pending missing IR primitives:
//! - Fan Rotom (SCR/118): Fan Call searches for Colorless creatures of *any* Stage with
//!   100 HP or less; `CardFilter::BasicCreatureMaxHpOfElement` admits Basics only, and
//!   the registered pool already holds a Colorless Stage 1 with exactly 100 HP. Needs an
//!   any-Stage `CardFilter` with element + HP cap.
//! - Clemont's Quick Wit (SSP/167): `HealBoardFiltered` covers the effect, but a card
//!   that would do nothing cannot be played, so the precondition needs "own damaged
//!   Lightning creature in play"; there is no `BoardFilter` combining `Damaged` with an
//!   element.

use crate::author::{CardDraft, attack, cost_c, cost_p, pick, plain_attack, prog, trigger};
use crate::traits::{TRAIT_FUTURE, TRAIT_TERA};
use crate::{CardProvenance, CardVerificationStatus, PrintingAlias, StandardCardEntry};
use prizeline_core::TriggerKind;
use prizeline_core::bytecode::HostLockKind;
use prizeline_core::{
    BoardFilter, CardFilter, Condition, Element, EnergyCost, PassiveEffect, PickDest, PickZone,
    RelSeat,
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

/// A lock placed on the opposing Active lasts through the opponent's next turn only.
const UNTIL_END_OF_OPP_NEXT_TURN: u8 = 2;

/// Energy cards Torrential Pump shuffles back as its optional cost.
const TORRENTIAL_PUMP_SHUFFLE: u8 = 3;

/// Orichalcum Fang base damage and its bonus after a Knock Out by attack damage.
const ORICHALCUM_FANG_BASE: u16 = 50;
const ORICHALCUM_FANG_BONUS: u16 = 120;

/// Cards Aarune may take from the deck.
const AARUNE_MAX_PICKS: u8 = 3;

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
    StandardCardEntry {
        canonical_name: "Wellspring Mask Ogerpon ex",
        canonical_set: "TWM",
        canonical_number: "64",
        element: Some(ElementType::Water),
        hp: 210,
        prize_value: 2,
        trait_mask: TRAIT_TERA,
        has_rule_box: true,
        is_tera: true,
        categories: &[
            EffectCategory::PreventBenchAttackDamage,
            EffectCategory::ActiveAttackDamage,
            EffectCategory::PlayRestrictionLock,
            EffectCategory::SelfBounceOrShuffle,
            EffectCategory::BenchSnipeDamage,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/TWM/64",
            "Basic Water Tera ex, 210 HP, weak Lightning, retreat 1; the Tera rule shields it from all attack damage while Benched. [C] deals 20 and the defending Active cannot retreat during the opponent's next turn. [W][C][C] deals 100, then the attacker may return 3 of its attached Energy cards to its owner's deck (shuffled); only if it does, 120 more goes to one chosen opposing Benched creature (no Weakness/Resistance on the Bench). Aliases TWM/194, TWM/213, PRE/27, PRE/152 checked identical.",
        ),
        ..BASIC_CREATURE
    },
    StandardCardEntry {
        canonical_name: "Iron Crown ex",
        canonical_set: "TEF",
        canonical_number: "81",
        element: Some(ElementType::Psychic),
        hp: 220,
        prize_value: 2,
        trait_mask: TRAIT_FUTURE,
        has_rule_box: true,
        categories: &[
            EffectCategory::ContinuousStatModifier,
            EffectCategory::BenchSnipeDamage,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/TEF/81; https://pkmncards.com/card/iron-crown-ex-temporal-forces-tef-191/ (Future tag)",
            "Future Basic Psychic ex, 220 HP, weak Darkness, resists Fighting, retreat 2. Ability: attacks by the owner's Future creatures other than any copy of this card deal 20 more to the opposing Active before Weakness/Resistance (each copy in play adds its own 20). [P][C][C] deals 50 to each of 2 different chosen opposing creatures, ignoring Weakness, Resistance, and every effect on those targets. Aliases SVP/146, TEF/191, TEF/206, TEF/216, PRE/158 checked identical.",
        ),
        ..BASIC_CREATURE
    },
    StandardCardEntry {
        canonical_name: "Koraidon ex",
        canonical_set: "ASC",
        canonical_number: "121",
        element: Some(ElementType::Fighting),
        hp: 230,
        prize_value: 2,
        trait_mask: TRAIT_TERA,
        has_rule_box: true,
        is_tera: true,
        categories: &[
            EffectCategory::PreventBenchAttackDamage,
            EffectCategory::ActiveAttackDamage,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/ASC/121; https://pkmncards.com/?s=koraidon+ex+ascended (tags: ex, Tera; no Ancient)",
            "Basic Fighting Tera ex, 230 HP, weak Psychic, retreat 2; the Tera rule shields it from all attack damage while Benched. [F][C] deals 50, or 170 when one of the attacker's creatures was Knocked Out by attack damage during the opponent's previous turn. [F][F][C] deals 200 and this creature cannot use that same attack during its owner's next turn. No other English printing.",
        ),
        ..BASIC_CREATURE
    },
    StandardCardEntry {
        canonical_name: "Zeraora",
        canonical_set: "DRI",
        canonical_number: "78",
        element: Some(ElementType::Lightning),
        hp: 100,
        categories: &[
            EffectCategory::ActiveAttackDamage,
            EffectCategory::EnergyRemoval,
            EffectCategory::BenchSnipeDamage,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/DRI/78",
            "Basic Lightning, 100 HP, weak Fighting, retreat 1. [C] deals 20. [L][L][L] discards every Energy attached to the attacker, then deals 210 to one chosen opposing Benched ex (no Weakness/Resistance on the Bench; Bench protection still applies). Every rule-box creature in the registered pool is an ex. No other English printing.",
        ),
        ..BASIC_CREATURE
    },
    StandardCardEntry {
        canonical_name: "Elgyem",
        canonical_set: "BLK",
        canonical_number: "40",
        element: Some(ElementType::Psychic),
        hp: 60,
        categories: &[EffectCategory::ActiveAttackDamage],
        provenance: verified(
            "https://limitlesstcg.com/cards/BLK/40",
            "Basic Psychic, 60 HP, weak Darkness, resists Fighting, retreat 1. [P] relocates one Energy attached to an opposing creature onto a different opposing creature (mandatory when possible, no damage). [C][C][C] deals 40. Alias BLK/120 checked identical.",
        ),
        ..BASIC_CREATURE
    },
    StandardCardEntry {
        canonical_name: "Aarune",
        canonical_set: "DLR",
        canonical_number: "89",
        supertype: CardSupertype::Trainer,
        stage: None,
        trainer_kind: Some(TrainerKind::Supporter),
        categories: &[EffectCategory::DeckSearchAndShuffle],
        provenance: verified(
            "https://limitlesstcg.com/cards/DLR/89",
            "Supporter: look through the deck for up to 3 cards, each a Supporter or a Stadium in any mix, show them, add them to hand, and shuffle the deck. Aliases DLR/125, DLR/139 checked identical.",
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
    // Wellspring Mask Ogerpon ex
    alias("TWM", "194", "TWM", "64"),
    alias("TWM", "213", "TWM", "64"),
    alias("PRE", "27", "TWM", "64"),
    alias("PRE", "152", "TWM", "64"),
    // Iron Crown ex
    alias("SVP", "146", "TEF", "81"),
    alias("TEF", "191", "TEF", "81"),
    alias("TEF", "206", "TEF", "81"),
    alias("TEF", "216", "TEF", "81"),
    alias("PRE", "158", "TEF", "81"),
    // Elgyem
    alias("BLK", "120", "BLK", "40"),
    // Aarune
    alias("DLR", "125", "DLR", "89"),
    alias("DLR", "139", "DLR", "89"),
];

pub fn author_card(entry: &StandardCardEntry) -> Option<Result<CardDraft, BuildError>> {
    use Element::{Darkness, Fighting, Fire, Grass, Lightning, Metal, Psychic, Water};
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
            ("TWM", "64") => CardDraft {
                weakness: Some(Lightning),
                retreat: 1,
                attacks: vec![
                    attack(cost_c(1), 20, |b| {
                        b.deal_active_damage(20).apply_host_lock(
                            HostLockKind::CantRetreatOppActive,
                            UNTIL_END_OF_OPP_NEXT_TURN,
                        );
                    })?,
                    attack(EnergyCost::single(Water, 1, 2), 100, |b| {
                        // Mode 0 declines; mode 1 (offered only while 3 Energy cards are
                        // attached) pays the shuffle and earns the Bench hit.
                        let decline = b.declare_label();
                        let pump = b.declare_label();
                        let done = b.declare_label();
                        b.deal_active_damage(100)
                            .choose_mode_to_when(&[
                                (None, decline),
                                (
                                    Some(Condition::HostAttachedEnergyCardsAtLeast {
                                        filter: CardFilter::AnyEnergy,
                                        min: TORRENTIAL_PUMP_SHUFFLE,
                                    }),
                                    pump,
                                ),
                            ])
                            .bind_label(decline)
                            .jump_to(done)
                            .bind_label(pump)
                            .move_host_energy(
                                TORRENTIAL_PUMP_SHUFFLE,
                                TORRENTIAL_PUMP_SHUFFLE,
                                CardFilter::AnyEnergy,
                                false,
                                true,
                            )
                            .bench_snipe_filtered(120, BoardFilter::BenchOnly, false, 1)
                            .bind_label(done);
                    })?,
                ],
                ..CardDraft::default()
            },
            ("TEF", "81") => CardDraft {
                weakness: Some(Darkness),
                resistance: Some(Fighting),
                retreat: 2,
                // Excluding the source's species skips every copy of this card.
                passive: PassiveEffect::DamageBoostForTraitExcludingSelf {
                    trait_mask: TRAIT_FUTURE,
                    amount: 20,
                },
                attacks: vec![attack(EnergyCost::single(Psychic, 1, 2), 0, |b| {
                    b.bench_snipe_filtered(50, BoardFilter::Any, true, 2);
                })?],
                ..CardDraft::default()
            },
            ("ASC", "121") => CardDraft {
                weakness: Some(Psychic),
                retreat: 2,
                attacks: vec![
                    attack(
                        EnergyCost::single(Fighting, 1, 1),
                        ORICHALCUM_FANG_BASE,
                        |b| {
                            b.if_else(
                                Condition::OppAttackDamageKoLastTurn,
                                |b| {
                                    b.deal_active_damage(
                                        ORICHALCUM_FANG_BASE + ORICHALCUM_FANG_BONUS,
                                    );
                                },
                                |b| {
                                    b.deal_active_damage(ORICHALCUM_FANG_BASE);
                                },
                            );
                        },
                    )?,
                    attack(EnergyCost::single(Fighting, 2, 1), 200, |b| {
                        b.deal_active_damage(200).apply_host_lock(
                            HostLockKind::CantUseAttackSlot,
                            UNTIL_END_OF_NEXT_OWN_TURN,
                        );
                    })?,
                ],
                ..CardDraft::default()
            },
            ("DRI", "78") => CardDraft {
                weakness: Some(Fighting),
                retreat: 1,
                attacks: vec![
                    plain_attack(cost_c(1), 20)?,
                    attack(EnergyCost::single(Lightning, 3, 0), 0, |b| {
                        b.move_host_energy(0, u8::MAX, CardFilter::AnyEnergy, false, false)
                            .bench_snipe_filtered(210, BoardFilter::BenchAndRuleBox, false, 1);
                    })?,
                ],
                ..CardDraft::default()
            },
            ("BLK", "40") => CardDraft {
                weakness: Some(Darkness),
                resistance: Some(Fighting),
                retreat: 1,
                attacks: vec![
                    attack(cost_p(), 0, |b| {
                        b.move_opp_energy_between_opp_slots();
                    })?,
                    plain_attack(cost_c(3), 40)?,
                ],
                ..CardDraft::default()
            },
            ("DLR", "89") => CardDraft {
                trainer: Some(prog(|b| {
                    b.precondition(Condition::DeckNonEmpty(Actor));
                    pick(
                        b,
                        PickZone::Deck,
                        CardFilter::SupporterOrStadium,
                        0,
                        AARUNE_MAX_PICKS,
                        PickDest::ActorHand,
                        true,
                    );
                    b.shuffle_deck(Actor);
                })?),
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
        SettledMainHistory, SettledMainSnapshot, Stage, Supertype, TrainerKind as CoreTrainerKind,
        active_slot,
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
        flags: [u8; 2],
        history: SettledMainHistory,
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
                flags: zones.flags,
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
            let (state, _) = MatchState::from_settled_main_snapshot_with_history(
                &spec,
                &snapshot,
                zones.history,
            )
            .unwrap();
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

        /// Resolve every pending chance node (deck shuffles) with outcome 0.
        fn settle(&mut self) {
            while self.state.phase() == Phase::AwaitChance {
                self.state.apply_chance(&self.spec, 0).unwrap();
                self.state.verify_invariants().unwrap();
            }
        }

        fn fork(&self) -> Self {
            Self {
                spec: self.spec.clone(),
                state: self.state.snapshot(),
            }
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

        assert_eq!(PRINTING_ALIASES.len(), 22);
        for a in PRINTING_ALIASES {
            let target = lookup_card(&PrintingId::new(a.set, a.number))
                .unwrap_or_else(|| panic!("alias {} {} unresolved", a.set, a.number));
            assert_eq!(
                (target.canonical_set, target.canonical_number),
                (a.canonical_set, a.canonical_number)
            );
        }
        // Blocked printings stay unregistered rather than approximated.
        for (set, number) in [("SCR", "118"), ("SSP", "167")] {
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

    // -----------------------------------------------------------------------
    // Wave 5d (M7b) printings: shared helpers
    // -----------------------------------------------------------------------

    fn leak(names: &[&str]) -> &'static [(CardDefId, i32)] {
        Box::leak(
            names
                .iter()
                .map(|n| card(n))
                .collect::<Vec<_>>()
                .into_boxed_slice(),
        )
    }

    fn with_energy(name: &str, energy: &[&str]) -> SettledBoardSlot<'static> {
        SettledBoardSlot {
            attached_energy: leak(energy),
            ..basic(name)
        }
    }

    fn slots(v: &[usize]) -> Vec<String> {
        sorted_actions(
            v.iter()
                .map(|&slot| Action::ChooseSlot { slot: slot as u8 })
                .collect(),
        )
    }

    fn defs(names: &[&str]) -> Vec<String> {
        sorted_actions(
            names
                .iter()
                .map(|n| Action::ChooseCardDef { def_id: id(n) })
                .collect(),
        )
    }

    #[test]
    fn wave5d_printings_enter_a_standard_deck_with_their_aliases() {
        let deck = parse_and_validate_standard_deck(
            "\
1 Wellspring Mask Ogerpon ex TWM 64
1 Wellspring Mask Ogerpon ex TWM 194
1 Wellspring Mask Ogerpon ex PRE 27
1 Wellspring Mask Ogerpon ex PRE 152
2 Iron Crown ex TEF 81
1 Iron Crown ex SVP 146
1 Iron Crown ex PRE 158
4 Koraidon ex ASC 121
4 Zeraora DRI 78
3 Elgyem BLK 40
1 Elgyem BLK 120
2 Aarune DLR 89
1 Aarune DLR 125
1 Aarune DLR 139
36 Psychic Energy SVE 5",
        )
        .unwrap();
        let ids = resolved_deck_def_ids(&deck);
        for name in [
            "Wellspring Mask Ogerpon ex",
            "Iron Crown ex",
            "Koraidon ex",
            "Zeraora",
            "Elgyem",
            "Aarune",
        ] {
            assert_eq!(count(&ids, id(name)), 4, "{name}");
        }
        for (set, number) in [
            ("TWM", "213"),
            ("TEF", "191"),
            ("TEF", "206"),
            ("TEF", "216"),
        ] {
            assert!(lookup_card(&PrintingId::new(set, number)).is_some());
        }
        assert!(matches!(
            parse_and_validate_standard_deck(
                "4 Iron Crown ex TEF 81\n1 Iron Crown ex TEF 216\n55 Psychic Energy SVE 5"
            ),
            Err(crate::DecklistError::TooManyCopies { .. })
        ));
    }

    #[test]
    fn wave5d_compiled_stats_match_the_printings() {
        use Element::{Darkness, Fighting, Lightning, Psychic, Water};
        let pool = compile_standard_card_pool().unwrap();
        for (name, element, hp, weakness, resistance, retreat, prizes, traits, tera, attacks) in [
            (
                "Wellspring Mask Ogerpon ex",
                Water,
                210,
                Some(Lightning),
                None,
                1,
                2,
                TRAIT_TERA,
                true,
                vec![
                    (EnergyCost::colorless(1), 20),
                    (EnergyCost::single(Water, 1, 2), 100),
                ],
            ),
            (
                "Iron Crown ex",
                Psychic,
                220,
                Some(Darkness),
                Some(Fighting),
                2,
                2,
                TRAIT_FUTURE,
                false,
                vec![(EnergyCost::single(Psychic, 1, 2), 0)],
            ),
            (
                "Koraidon ex",
                Fighting,
                230,
                Some(Psychic),
                None,
                2,
                2,
                TRAIT_TERA,
                true,
                vec![
                    (EnergyCost::single(Fighting, 1, 1), 50),
                    (EnergyCost::single(Fighting, 2, 1), 200),
                ],
            ),
            (
                "Zeraora",
                Lightning,
                100,
                Some(Fighting),
                None,
                1,
                1,
                0,
                false,
                vec![
                    (EnergyCost::colorless(1), 20),
                    (EnergyCost::single(Lightning, 3, 0), 0),
                ],
            ),
            (
                "Elgyem",
                Psychic,
                60,
                Some(Darkness),
                Some(Fighting),
                1,
                1,
                0,
                false,
                vec![
                    (EnergyCost::single(Psychic, 1, 0), 0),
                    (EnergyCost::colorless(3), 40),
                ],
            ),
        ] {
            let def = &pool.card_defs[id(name).0 as usize];
            assert_eq!(def.supertype, Supertype::Creature, "{name}");
            assert_eq!(def.stage, Some(Stage::Basic), "{name}");
            assert_eq!(def.element, element, "{name}");
            assert_eq!(def.hp, hp, "{name}");
            assert_eq!(def.weakness, weakness, "{name}");
            assert_eq!(def.resistance, resistance, "{name}");
            assert_eq!(def.retreat_cost, retreat, "{name}");
            assert_eq!(def.prize_value, prizes, "{name}");
            assert_eq!(def.has_rule_box, prizes == 2, "{name}");
            assert_eq!(def.trait_mask, traits, "{name}");
            assert_eq!(def.is_tera, tera, "{name}");
            assert!(
                !def.is_ace_spec && def.evolves_from_species.is_none(),
                "{name}"
            );
            assert!(def.ability.is_none() && def.trigger.is_none(), "{name}");
            let got: Vec<_> = def
                .attacks
                .iter()
                .flatten()
                .map(|a| (a.cost, a.base_damage))
                .collect();
            assert_eq!(got, attacks, "{name}");
        }
        let crown = &pool.card_defs[id("Iron Crown ex").0 as usize];
        assert_eq!(
            crown.passive,
            PassiveEffect::DamageBoostForTraitExcludingSelf {
                trait_mask: TRAIT_FUTURE,
                amount: 20,
            }
        );
        for name in [
            "Wellspring Mask Ogerpon ex",
            "Koraidon ex",
            "Zeraora",
            "Elgyem",
        ] {
            let def = &pool.card_defs[id(name).0 as usize];
            assert_eq!(def.passive, PassiveEffect::None, "{name}");
        }
        let aarune = &pool.card_defs[id("Aarune").0 as usize];
        assert_eq!(aarune.supertype, Supertype::Trainer);
        assert_eq!(aarune.trainer_kind, Some(CoreTrainerKind::Supporter));
        assert!(!aarune.is_ace_spec && aarune.trainer_program.is_some());

        // Torrential Pump's shuffle mode is gated on 3 attached Energy cards.
        let pump = program_of(
            pool.card_defs[id("Wellspring Mask Ogerpon ex").0 as usize].attacks[1]
                .unwrap()
                .program,
        );
        assert!(pump.iter().any(|i| matches!(
            i,
            Instr::ChooseMode {
                count: 2,
                mode_conds: [
                    None,
                    Some(Condition::HostAttachedEnergyCardsAtLeast {
                        filter: CardFilter::AnyEnergy,
                        min: 3,
                    }),
                    None
                ],
                ..
            }
        )));
    }

    #[test]
    fn zeraora_benched_ex_filter_relies_on_rule_box_meaning_ex() {
        // `BenchAndRuleBox` selects exactly the printed "Benched ex" targets only while
        // every registered rule-box creature is an ex; a new rule-box class breaks this.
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
    }

    #[test]
    fn fan_call_stays_blocked_because_a_colorless_evolution_has_100_hp() {
        // Fan Call admits Colorless creatures of any Stage with HP <= 100; a Basic-only
        // filter would wrongly exclude this pool member.
        let pool = compile_standard_card_pool().unwrap();
        assert!(
            pool.card_defs
                .iter()
                .any(|d| d.supertype == Supertype::Creature
                    && d.element == Element::Colorless
                    && d.stage != Some(Stage::Basic)
                    && d.hp <= 100)
        );
    }

    // -----------------------------------------------------------------------
    // Wellspring Mask Ogerpon ex
    // -----------------------------------------------------------------------

    #[test]
    fn sob_hits_20_and_pins_the_defender_through_the_opponents_next_turn_only() {
        let mut board = [SettledBoardSlot::default(); MAX_BOARD_SLOTS];
        board[0] = with_energy("Wellspring Mask Ogerpon ex", &["Water Energy"]);
        board[OPP_ACTIVE] = with_energy("Chien-Pao", &["Water Energy"]);
        board[OPP_ACTIVE + 1] = basic("Dunsparce");
        let mut game = Game::new(&board, Zones::default());
        game.act(Action::Attack { attack_idx: 0 });
        assert_eq!(game.damage(OPP_ACTIVE), 20);
        assert_eq!(game.view().active_seat, Seat::P1);
        let retreat = Action::Retreat {
            bench_slot: (OPP_ACTIVE + 1) as u8,
        };
        assert!(!game.legal().contains(&retreat));
        game.act(Action::EndTurn);
        game.act(Action::EndTurn);
        assert_eq!(game.view().active_seat, Seat::P1);
        assert!(game.legal().contains(&retreat));
    }

    fn pump_game() -> Game {
        let mut board = [SettledBoardSlot::default(); MAX_BOARD_SLOTS];
        board[0] = with_energy(
            "Wellspring Mask Ogerpon ex",
            &[
                "Water Energy",
                "Water Energy",
                "Psychic Energy",
                "Grass Energy",
            ],
        );
        board[OPP_ACTIVE] = basic("Lillie's Clefairy ex");
        board[OPP_ACTIVE + 1] = basic("Iron Leaves ex");
        board[OPP_ACTIVE + 2] = basic("Teal Mask Ogerpon ex");
        let mut game = Game::new(&board, Zones::default());
        game.act(Action::Attack { attack_idx: 1 });
        assert_eq!(game.damage(OPP_ACTIVE), 100);
        assert_eq!(game.view().prompt_kind, PromptKind::VmChooseCount);
        assert_eq!(
            game.legal(),
            vec![
                Action::ChooseCount { count: 0 },
                Action::ChooseCount { count: 1 }
            ]
        );
        game
    }

    #[test]
    fn torrential_pump_declined_keeps_energy_and_skips_the_bench_hit() {
        let mut game = pump_game();
        let deck_before = game.view().own_deck_len;
        game.act(Action::ChooseCount { count: 0 });
        assert_eq!(game.view().active_seat, Seat::P1);
        assert_eq!(game.energy(0).len(), 4);
        let view = game.state.player_view(&game.spec, Seat::P0);
        assert_eq!(view.own_deck_len, deck_before);
        assert_eq!(game.damage(OPP_ACTIVE + 1), 0);
        assert_eq!(game.damage(OPP_ACTIVE + 2), 0);
    }

    /// Accept the shuffle, return Water + Psychic + Grass, then report the Bench choices.
    fn pump_accept(game: &mut Game) -> Vec<String> {
        game.act(Action::ChooseCount { count: 1 });
        for name in ["Water Energy", "Psychic Energy", "Grass Energy"] {
            assert_eq!(game.view().prompt_kind, PromptKind::VmChooseCardDef);
            assert!(!game.legal().contains(&Action::Done), "exactly 3 must go");
            game.act(Action::ChooseCardDef { def_id: id(name) });
            game.settle();
        }
        assert_eq!(game.view().prompt_kind, PromptKind::VmChooseSlot);
        sorted_actions(game.legal())
    }

    #[test]
    fn torrential_pump_shuffles_exactly_three_then_hits_one_benched_creature_for_120() {
        let mut game = pump_game();
        let deck_before = game.view().own_deck_len;
        // The opposing Active is never a legal Bench target.
        assert_eq!(
            pump_accept(&mut game),
            slots(&[OPP_ACTIVE + 1, OPP_ACTIVE + 2])
        );
        assert_eq!(game.energy(0), vec![id("Water Energy")]);
        assert_eq!(game.view().own_deck_len, deck_before + 3);
        game.act(Action::ChooseSlot {
            slot: (OPP_ACTIVE + 1) as u8,
        });
        assert_eq!(game.view().active_seat, Seat::P1);
        assert_eq!(game.damage(OPP_ACTIVE), 100);
        assert_eq!(game.damage(OPP_ACTIVE + 1), 120);
        assert_eq!(game.damage(OPP_ACTIVE + 2), 0);
    }

    #[test]
    fn torrential_pump_bench_hit_is_prevented_on_a_benched_tera() {
        let mut game = pump_game();
        pump_accept(&mut game);
        game.act(Action::ChooseSlot {
            slot: (OPP_ACTIVE + 2) as u8,
        });
        assert_eq!(game.damage(OPP_ACTIVE + 2), 0);
        assert_eq!(game.damage(OPP_ACTIVE + 1), 0);
        assert_eq!(game.energy(0).len(), 1, "the cost is still paid");
    }

    #[test]
    fn torrential_pump_may_still_shuffle_with_no_opposing_bench() {
        let mut board = [SettledBoardSlot::default(); MAX_BOARD_SLOTS];
        board[0] = with_energy(
            "Wellspring Mask Ogerpon ex",
            &["Water Energy", "Water Energy", "Water Energy"],
        );
        board[OPP_ACTIVE] = basic("Lillie's Clefairy ex");
        let mut game = Game::new(&board, Zones::default());
        game.act(Action::Attack { attack_idx: 1 });
        game.act(Action::ChooseCount { count: 1 });
        while game.view().prompt_kind == PromptKind::VmChooseCardDef {
            game.act(Action::ChooseCardDef {
                def_id: id("Water Energy"),
            });
            game.settle();
        }
        assert_eq!(game.view().active_seat, Seat::P1);
        assert!(game.energy(0).is_empty());
        assert_eq!(game.damage(OPP_ACTIVE), 100);
    }

    // -----------------------------------------------------------------------
    // Iron Crown ex
    // -----------------------------------------------------------------------

    fn crown_board(
        active: SettledBoardSlot<'static>,
        crowns_on_bench: usize,
    ) -> [SettledBoardSlot<'static>; MAX_BOARD_SLOTS] {
        let mut board = [SettledBoardSlot::default(); MAX_BOARD_SLOTS];
        board[0] = active;
        for slot in board.iter_mut().skip(1).take(crowns_on_bench) {
            *slot = basic("Iron Crown ex");
        }
        board[OPP_ACTIVE] = basic("Koraidon ex");
        board
    }

    fn crown_active() -> SettledBoardSlot<'static> {
        with_energy(
            "Iron Crown ex",
            &["Psychic Energy", "Psychic Energy", "Psychic Energy"],
        )
    }

    #[test]
    fn cobalt_command_adds_20_per_copy_to_other_future_attackers_only() {
        let leaves = || {
            with_energy(
                "Iron Leaves ex",
                &["Grass Energy", "Grass Energy", "Water Energy"],
            )
        };
        let pao = || {
            with_energy(
                "Chien-Pao",
                &["Water Energy", "Water Energy", "Water Energy"],
            )
        };
        for (active, crowns, expected) in [
            (leaves(), 0, 180),
            (leaves(), 1, 200),
            (leaves(), 2, 220),
            (pao(), 2, 120),
        ] {
            let mut game = Game::new(&crown_board(active, crowns), Zones::default());
            game.act(Action::Attack { attack_idx: 0 });
            assert_eq!(game.damage(OPP_ACTIVE), expected, "{crowns} crowns");
        }
    }

    #[test]
    fn cobalt_command_never_boosts_an_iron_crown() {
        let mut board = crown_board(crown_active(), 1);
        board[OPP_ACTIVE + 1] = basic("Chien-Pao");
        let mut game = Game::new(&board, Zones::default());
        game.act(Action::Attack { attack_idx: 0 });
        game.act(Action::ChooseSlot {
            slot: OPP_ACTIVE as u8,
        });
        game.act(Action::ChooseSlot {
            slot: (OPP_ACTIVE + 1) as u8,
        });
        assert_eq!(game.damage(OPP_ACTIVE), 50);
        assert_eq!(game.damage(OPP_ACTIVE + 1), 50);
    }

    #[test]
    fn twin_shotels_hits_two_distinct_targets_through_weakness_and_defender_effects() {
        let mut board = crown_board(crown_active(), 0);
        board[OPP_ACTIVE + 1] = basic("Teal Mask Ogerpon ex");
        board[OPP_ACTIVE + 2] = basic("Chien-Pao");
        // The Active is weak to Psychic and carries a lasting 30 reduction; the Benched
        // Tera would normally be shielded. None of that applies.
        let def = &compile_standard_card_pool().unwrap().card_defs[id("Koraidon ex").0 as usize];
        assert_eq!(def.weakness, Some(Element::Psychic));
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
        let mut game = Game::new(
            &board,
            Zones {
                effects: &reduction,
                ..Zones::default()
            },
        );
        game.act(Action::Attack { attack_idx: 0 });
        assert_eq!(
            sorted_actions(game.legal()),
            slots(&[OPP_ACTIVE, OPP_ACTIVE + 1, OPP_ACTIVE + 2])
        );
        game.act(Action::ChooseSlot {
            slot: OPP_ACTIVE as u8,
        });
        // Damage resolves only after both picks, and a target cannot repeat.
        assert_eq!(game.damage(OPP_ACTIVE), 0);
        assert_eq!(
            sorted_actions(game.legal()),
            slots(&[OPP_ACTIVE + 1, OPP_ACTIVE + 2])
        );
        game.act(Action::ChooseSlot {
            slot: (OPP_ACTIVE + 1) as u8,
        });
        assert_eq!(game.view().active_seat, Seat::P1);
        assert_eq!(game.damage(OPP_ACTIVE), 50);
        assert_eq!(game.damage(OPP_ACTIVE + 1), 50);
        assert_eq!(game.damage(OPP_ACTIVE + 2), 0);
    }

    #[test]
    fn twin_shotels_hits_once_when_only_one_target_exists() {
        let board = crown_board(crown_active(), 0);
        let mut game = Game::new(&board, Zones::default());
        game.act(Action::Attack { attack_idx: 0 });
        game.act(Action::ChooseSlot {
            slot: OPP_ACTIVE as u8,
        });
        assert_eq!(game.view().active_seat, Seat::P1);
        assert_eq!(game.damage(OPP_ACTIVE), 50);
    }

    // -----------------------------------------------------------------------
    // Koraidon ex
    // -----------------------------------------------------------------------

    fn koraidon_slot() -> SettledBoardSlot<'static> {
        with_energy(
            "Koraidon ex",
            &["Fighting Energy", "Fighting Energy", "Water Energy"],
        )
    }

    fn koraidon_game(flags: [u8; 2], history: SettledMainHistory) -> Game {
        let mut board = [SettledBoardSlot::default(); MAX_BOARD_SLOTS];
        board[0] = koraidon_slot();
        board[1] = basic("Dunsparce");
        board[OPP_ACTIVE] = basic("Iron Leaves ex");
        Game::new(
            &board,
            Zones {
                flags,
                history,
                ..Zones::default()
            },
        )
    }

    #[test]
    fn orichalcum_fang_adds_120_only_after_a_knock_out_by_attack_damage() {
        use prizeline_core::state::SEAT_FLAG_KO_DURING_OPP_LAST_TURN as KO;
        let by_attack = SettledMainHistory {
            ko_by_attack: [true, false],
            ..SettledMainHistory::default()
        };
        for (flags, history, expected) in [
            ([0, 0], SettledMainHistory::default(), 50),
            // A Knock Out last turn that did not come from attack damage.
            ([KO, 0], SettledMainHistory::default(), 50),
            ([KO, 0], by_attack, 170),
        ] {
            let mut game = koraidon_game(flags, history);
            game.act(Action::Attack { attack_idx: 0 });
            assert_eq!(game.damage(OPP_ACTIVE), expected, "{flags:?} {history:?}");
        }
    }

    #[test]
    fn orichalcum_fang_reads_a_real_attack_knock_out_from_the_previous_turn() {
        let mut board = [SettledBoardSlot::default(); MAX_BOARD_SLOTS];
        board[0] = basic("Dunsparce");
        board[1] = koraidon_slot();
        board[OPP_ACTIVE] = with_energy(
            "Iron Leaves ex",
            &["Grass Energy", "Grass Energy", "Water Energy"],
        );
        board[OPP_ACTIVE + 1] = basic("Dunsparce");
        let mut game = Game::new(&board, Zones::default());
        game.act(Action::EndTurn);
        // The opposing attack knocks out the Active; Koraidon is the only promotion.
        game.act(Action::Attack { attack_idx: 0 });
        let legal = game.legal();
        assert_eq!(legal, vec![Action::ChooseSlot { slot: 1 }], "{legal:?}");
        game.act(Action::ChooseSlot { slot: 1 });
        game.settle();
        assert_eq!(game.view().active_seat, Seat::P0);
        assert_eq!(game.view().phase, Phase::Main);
        assert_eq!(game.slot_def(0), Some(id("Koraidon ex")));
        let mut no_bonus_next_turn = game.fork();
        game.act(Action::Attack { attack_idx: 0 });
        assert_eq!(game.damage(OPP_ACTIVE), 170);

        // The window covers only the opponent's previous turn.
        no_bonus_next_turn.act(Action::EndTurn);
        no_bonus_next_turn.act(Action::EndTurn);
        assert_eq!(no_bonus_next_turn.view().active_seat, Seat::P0);
        no_bonus_next_turn.act(Action::Attack { attack_idx: 0 });
        assert_eq!(no_bonus_next_turn.damage(OPP_ACTIVE), 50);
    }

    #[test]
    fn impact_blow_hits_200_then_locks_only_itself_for_the_next_own_turn() {
        let mut game = koraidon_game([0, 0], SettledMainHistory::default());
        game.act(Action::Attack { attack_idx: 1 });
        assert_eq!(game.damage(OPP_ACTIVE), 200);
        game.act(Action::EndTurn);
        assert_eq!(game.view().active_seat, Seat::P0);
        let legal = game.legal();
        assert!(!legal.contains(&Action::Attack { attack_idx: 1 }));
        assert!(legal.contains(&Action::Attack { attack_idx: 0 }));
        game.act(Action::EndTurn);
        game.act(Action::EndTurn);
        assert!(game.legal().contains(&Action::Attack { attack_idx: 1 }));
    }

    // -----------------------------------------------------------------------
    // Zeraora
    // -----------------------------------------------------------------------

    fn zeraora_game(bench: &[&str]) -> Game {
        let mut board = [SettledBoardSlot::default(); MAX_BOARD_SLOTS];
        board[0] = with_energy(
            "Zeraora",
            &[
                "Lightning Energy",
                "Lightning Energy",
                "Lightning Energy",
                "Water Energy",
            ],
        );
        board[OPP_ACTIVE] = basic("Iron Leaves ex");
        for (i, name) in bench.iter().enumerate() {
            board[OPP_ACTIVE + 1 + i] = basic(name);
        }
        let mut game = Game::new(&board, Zones::default());
        game.act(Action::Attack { attack_idx: 1 });
        assert!(
            game.energy(0).is_empty(),
            "every attached Energy is discarded"
        );
        let discard = game.state.player_view(&game.spec, Seat::P0).own_discard;
        assert_eq!(count(&discard, id("Lightning Energy")), 3);
        assert_eq!(count(&discard, id("Water Energy")), 1);
        game
    }

    #[test]
    fn thunder_raid_offers_only_benched_ex_and_deals_210_there() {
        let mut game = zeraora_game(&["Iron Crown ex", "Chien-Pao", "Koraidon ex"]);
        // Neither the Active ex nor the Benched non-ex is offered.
        assert_eq!(
            sorted_actions(game.legal()),
            slots(&[OPP_ACTIVE + 1, OPP_ACTIVE + 3])
        );
        let mut tera = game.fork();
        game.act(Action::ChooseSlot {
            slot: (OPP_ACTIVE + 1) as u8,
        });
        assert_eq!(game.view().active_seat, Seat::P1);
        assert_eq!(game.damage(OPP_ACTIVE + 1), 210);
        assert_eq!(game.damage(OPP_ACTIVE), 0);
        assert_eq!(game.damage(OPP_ACTIVE + 2), 0);
        // A Benched Tera ex is a legal target but its Bench shield still applies.
        tera.act(Action::ChooseSlot {
            slot: (OPP_ACTIVE + 3) as u8,
        });
        assert_eq!(tera.damage(OPP_ACTIVE + 3), 0);
    }

    #[test]
    fn thunder_raid_still_discards_energy_without_a_benched_ex() {
        let game = zeraora_game(&["Chien-Pao"]);
        assert_eq!(game.view().active_seat, Seat::P1);
        assert_eq!(game.damage(OPP_ACTIVE), 0);
        assert_eq!(game.damage(OPP_ACTIVE + 1), 0);
    }

    #[test]
    fn zeraora_scratch_deals_20_and_keeps_energy() {
        let mut board = [SettledBoardSlot::default(); MAX_BOARD_SLOTS];
        board[0] = with_energy("Zeraora", &["Water Energy"]);
        board[OPP_ACTIVE] = basic("Iron Leaves ex");
        let mut game = Game::new(&board, Zones::default());
        game.act(Action::Attack { attack_idx: 0 });
        assert_eq!(game.damage(OPP_ACTIVE), 20);
        assert_eq!(game.energy(0), vec![id("Water Energy")]);
    }

    // -----------------------------------------------------------------------
    // Elgyem
    // -----------------------------------------------------------------------

    #[test]
    fn slight_shift_moves_one_chosen_opposing_energy_to_another_opposing_creature() {
        let mut board = [SettledBoardSlot::default(); MAX_BOARD_SLOTS];
        board[0] = with_energy("Elgyem", &["Psychic Energy"]);
        board[OPP_ACTIVE] = with_energy("Chien-Pao", &["Water Energy", "Grass Energy"]);
        board[OPP_ACTIVE + 1] = with_energy("Dunsparce", &["Psychic Energy"]);
        board[OPP_ACTIVE + 2] = basic("Iron Leaves ex");
        let mut game = Game::new(&board, Zones::default());
        game.act(Action::Attack { attack_idx: 0 });
        // Mandatory: any opposing creature with Energy may be the source, no `Done`.
        assert_eq!(game.view().prompt_kind, PromptKind::VmChooseSlot);
        assert_eq!(
            sorted_actions(game.legal()),
            slots(&[OPP_ACTIVE, OPP_ACTIVE + 1])
        );
        game.act(Action::ChooseSlot {
            slot: OPP_ACTIVE as u8,
        });
        assert_eq!(
            sorted_actions(game.legal()),
            defs(&["Water Energy", "Grass Energy"])
        );
        game.act(Action::ChooseCardDef {
            def_id: id("Grass Energy"),
        });
        // Any other opposing creature, never the source itself.
        assert_eq!(
            sorted_actions(game.legal()),
            slots(&[OPP_ACTIVE + 1, OPP_ACTIVE + 2])
        );
        game.act(Action::ChooseSlot {
            slot: (OPP_ACTIVE + 2) as u8,
        });
        assert_eq!(game.view().active_seat, Seat::P1);
        assert_eq!(game.energy(OPP_ACTIVE), vec![id("Water Energy")]);
        assert_eq!(game.energy(OPP_ACTIVE + 2), vec![id("Grass Energy")]);
        assert_eq!(game.energy(OPP_ACTIVE + 1), vec![id("Psychic Energy")]);
        assert_eq!(game.damage(OPP_ACTIVE), 0);
    }

    #[test]
    fn slight_shift_does_nothing_against_a_lone_opposing_active() {
        let mut board = [SettledBoardSlot::default(); MAX_BOARD_SLOTS];
        board[0] = with_energy("Elgyem", &["Psychic Energy"]);
        board[OPP_ACTIVE] = with_energy("Chien-Pao", &["Water Energy"]);
        let mut game = Game::new(&board, Zones::default());
        game.act(Action::Attack { attack_idx: 0 });
        assert_eq!(game.view().active_seat, Seat::P1);
        assert_eq!(game.energy(OPP_ACTIVE), vec![id("Water Energy")]);
    }

    #[test]
    fn elgyem_beam_deals_40() {
        let mut board = [SettledBoardSlot::default(); MAX_BOARD_SLOTS];
        board[0] = with_energy("Elgyem", &["Water Energy", "Water Energy", "Water Energy"]);
        board[OPP_ACTIVE] = basic("Iron Leaves ex");
        let mut game = Game::new(&board, Zones::default());
        game.act(Action::Attack { attack_idx: 1 });
        assert_eq!(game.damage(OPP_ACTIVE), 40);
    }

    // -----------------------------------------------------------------------
    // Aarune
    // -----------------------------------------------------------------------

    fn aarune_game() -> Game {
        let mut board = [SettledBoardSlot::default(); MAX_BOARD_SLOTS];
        board[0] = basic("Dunsparce");
        board[OPP_ACTIVE] = basic("Iron Leaves ex");
        let deck_top = leak(&[
            "Boss's Orders",
            "Buddy-Buddy Poffin",
            "Forest of Vitality",
            "Lillie's Determination",
            "Boss's Orders",
        ]);
        let hand = leak(&["Aarune"]);
        let mut game = Game::new(
            &board,
            Zones {
                deck_top,
                hand,
                ..Zones::default()
            },
        );
        game.act(Action::PlayTrainer {
            def_id: id("Aarune"),
        });
        game
    }

    #[test]
    fn aarune_takes_up_to_three_supporters_or_stadiums_in_any_mix() {
        let mut game = aarune_game();
        assert_eq!(game.view().prompt_kind, PromptKind::VmChooseCardDef);
        let mut offered = defs(&[
            "Boss's Orders",
            "Forest of Vitality",
            "Lillie's Determination",
        ]);
        offered.push(format!("{:?}", Action::Done));
        offered.sort();
        // Items and Energy are never offered.
        assert_eq!(sorted_actions(game.legal()), offered);
        for name in ["Boss's Orders", "Forest of Vitality", "Boss's Orders"] {
            game.act(Action::ChooseCardDef { def_id: id(name) });
        }
        game.settle();
        let view = game.view();
        assert_eq!(view.phase, Phase::Main);
        assert_eq!(
            sorted(view.own_hand.clone()),
            sorted(vec![
                id("Boss's Orders"),
                id("Boss's Orders"),
                id("Forest of Vitality")
            ])
        );
        assert_eq!(view.own_discard, vec![id("Aarune")]);
    }

    #[test]
    fn aarune_may_stop_early() {
        let mut game = aarune_game();
        game.act(Action::ChooseCardDef {
            def_id: id("Lillie's Determination"),
        });
        game.act(Action::Done);
        game.settle();
        let view = game.view();
        assert_eq!(view.phase, Phase::Main);
        assert_eq!(view.own_hand, vec![id("Lillie's Determination")]);
    }

    #[test]
    fn aarune_requires_a_nonempty_deck_and_shuffles() {
        let pool = compile_standard_card_pool().unwrap();
        let pid = pool.card_defs[id("Aarune").0 as usize].trainer_program;
        let prog = &pool.programs[pid.unwrap().0 as usize];
        assert_eq!(
            prog.preconditions,
            vec![Condition::DeckNonEmpty(RelSeat::Actor)]
        );
        assert!(prog.instrs.contains(&Instr::ShuffleDeck {
            seat: RelSeat::Actor
        }));
    }
}
