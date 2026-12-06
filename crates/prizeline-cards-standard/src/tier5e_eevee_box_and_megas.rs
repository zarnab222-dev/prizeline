//! Verified Wave 6 Standard printings (Eevee box and Mega ex).
//!
//! Every mechanic lowers onto an M7c primitive; nothing is approximated:
//! - Boosted Evolution (SSP 143) is `EvolveIgnoringTimingWhileActive`.
//! - Rainbow DNA (PRE 75) is `evolution_alias` keyed on the Eevee species with a rule-box filter,
//!   which is exact because every rule-box creature in the pool is an ex (pinned in Wave 4b).
//!   The engine applies the alias only to evolutions played from hand, under normal timing.
//! - Burning Charge (PRE 14) seals the deck search before choosing the single host
//!   (`AttachAllToOneChosenSlot`).
//! - Verdant Storm (PRE 6) scales on `BoardEnergy` across the whole opposing board, counting
//!   provided Energy units like the existing scales; Moss Agate heals the Bench only.
//! - Angelite (SSP 86) is `BounceSlots` to the owner's deck, gated by `AttackUnusedLastOwnTurn`
//!   on its own definition and slot. The official advanced rulebook (D-04, E-20) has a lone
//!   opposing Benched creature returned by itself.
//! - Magical Charm and Charm are Defending-creature `OppOutgoingDamagePenalty` locks, applied
//!   before Weakness and Resistance and cleared when the creature switches or evolves.
//! - Nullifying Zero (POR 47) is `TargetedHits` with an independent coin per opposing creature;
//!   Weakness and Resistance apply only to the Active.
//! - Sniper's Eye (POR 12) is an `AttackCostModifier` that ignores Colorless, gated on the
//!   opponent holding exactly four cards.

use crate::{
    PrintingAlias, PrintingId, StandardCardEntry, alias, all_standard_cards,
    author::{CardDraft, attack, cost_c, plain_attack},
    resolve_printing,
    traits::{TRAIT_MEGA, TRAIT_TERA},
    verified,
};
use prizeline_core::bytecode::{
    Comparison, DamageScale, HitKind, HostLockKind, SlotAction, SlotTarget, TargetedHits,
};
use prizeline_core::spec::CostScope;
use prizeline_core::{
    BoardFilter, CardDefId, CardFilter, Condition, Element, EnergyCost, PassiveEffect,
    RelSeat::{Actor, Opponent},
};
use prizeline_dsl::{BuildError, CardSupertype, CreatureStage, EffectCategory as Effect, ElementType};

/// Lasting effects expire at the start of turn `now + turns_ahead`.
const DURING_OPP_NEXT_TURN: u8 = 2;
const UNTIL_END_OF_NEXT_OWN_TURN: u8 = 3;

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
    categories: &[Effect::ActiveAttackDamage],
    provenance: verified("", ""),
};

const TERA_EX: StandardCardEntry = StandardCardEntry {
    prize_value: 2,
    trait_mask: TRAIT_TERA,
    has_rule_box: true,
    is_tera: true,
    ..BASIC
};

const MEGA_EX: StandardCardEntry = StandardCardEntry {
    prize_value: 3,
    trait_mask: TRAIT_MEGA,
    has_rule_box: true,
    ..BASIC
};

pub const ENTRIES: &[StandardCardEntry] = &[
    StandardCardEntry {
        canonical_name: "Eevee",
        canonical_set: "SSP",
        canonical_number: "143",
        element: Some(ElementType::Colorless),
        hp: 50,
        categories: &[Effect::ContinuousStatModifier, Effect::ActiveAttackDamage],
        provenance: verified(
            "https://limitlesstcg.com/cards/SSP/143",
            "Basic Colorless, 50 HP, Fighting weakness, retreat 1. While Active it may evolve on its owner's first turn or the turn it came into play. Two Colorless deal 30 and 10 to itself.",
        ),
        ..BASIC
    },
    StandardCardEntry {
        canonical_name: "Eevee ex",
        canonical_set: "PRE",
        canonical_number: "75",
        element: Some(ElementType::Colorless),
        hp: 200,
        categories: &[Effect::PreventBenchAttackDamage, Effect::ActiveAttackDamage],
        provenance: verified(
            "https://limitlesstcg.com/cards/PRE/75",
            "Basic Colorless Tera ex, 200 HP, Fighting weakness, retreat 1. Any ex that evolves from Eevee may evolve from it when played from hand, with normal timing. Fire, Water and Lightning deal 200.",
        ),
        ..TERA_EX
    },
    StandardCardEntry {
        canonical_name: "Flareon ex",
        canonical_set: "PRE",
        canonical_number: "14",
        stage: Some(CreatureStage::Stage1),
        element: Some(ElementType::Fire),
        hp: 270,
        categories: &[
            Effect::PreventBenchAttackDamage,
            Effect::DeckSearchAndShuffle,
            Effect::ActiveAttackDamage,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/PRE/14",
            "Stage 1 Fire Tera ex from Eevee, 270 HP, Water weakness, retreat 2. Fire plus one Colorless deal 130, then up to two Basic Energy found in the deck go onto one friendly creature and the deck is shuffled. Fire, Water and Lightning deal 280 and the attacker cannot attack during its owner's next turn.",
        ),
        ..TERA_EX
    },
    StandardCardEntry {
        canonical_name: "Leafeon ex",
        canonical_set: "PRE",
        canonical_number: "6",
        stage: Some(CreatureStage::Stage1),
        element: Some(ElementType::Grass),
        hp: 270,
        categories: &[Effect::PreventBenchAttackDamage, Effect::ActiveAttackDamage],
        provenance: verified(
            "https://limitlesstcg.com/cards/PRE/6",
            "Stage 1 Grass Tera ex from Eevee, 270 HP, Fire weakness, retreat 2. Grass plus one Colorless deal 60 per Energy attached across the opponent's whole board. Grass, Fire and Water deal 230 and heal 100 from each friendly Benched creature.",
        ),
        ..TERA_EX
    },
    StandardCardEntry {
        canonical_name: "Sylveon ex",
        canonical_set: "SSP",
        canonical_number: "86",
        stage: Some(CreatureStage::Stage1),
        element: Some(ElementType::Psychic),
        hp: 270,
        categories: &[
            Effect::PreventBenchAttackDamage,
            Effect::PlayRestrictionLock,
            Effect::ActiveAttackDamage,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/SSP/86",
            "Stage 1 Psychic Tera ex from Eevee, 270 HP, Metal weakness, retreat 2. Psychic plus two Colorless deal 160 and the Defending creature's attacks deal 100 less, before Weakness and Resistance, next turn. Water, Lightning and Psychic shuffle two chosen opposing Benched creatures with their attachments into that deck, unless a friendly creature used this attack during the previous own turn.",
        ),
        ..TERA_EX
    },
    StandardCardEntry {
        canonical_name: "Buneary",
        canonical_set: "MEG",
        canonical_number: "107",
        element: Some(ElementType::Colorless),
        hp: 70,
        provenance: verified(
            "https://limitlesstcg.com/cards/MEG/107",
            "Basic Colorless, 70 HP, Fighting weakness, retreat 1. One Colorless makes the Defending creature's attacks deal 20 less, before Weakness and Resistance, next turn. One Colorless deals 10.",
        ),
        ..BASIC
    },
    StandardCardEntry {
        canonical_name: "Mega Lopunny ex",
        canonical_set: "PFL",
        canonical_number: "84",
        stage: Some(CreatureStage::Stage1),
        element: Some(ElementType::Colorless),
        hp: 330,
        provenance: verified(
            "https://limitlesstcg.com/cards/PFL/84",
            "Stage 1 Colorless Mega ex from Buneary, 330 HP, Fighting weakness, retreat 1. One Colorless deals 60, or 230 if it moved from the Bench to the Active Spot this turn. Two Colorless deal 160 ignoring effects on the opposing Active.",
        ),
        ..MEGA_EX
    },
    StandardCardEntry {
        canonical_name: "Mega Abomasnow ex",
        canonical_set: "MEG",
        canonical_number: "36",
        stage: Some(CreatureStage::Stage1),
        element: Some(ElementType::Water),
        hp: 350,
        provenance: verified(
            "https://limitlesstcg.com/cards/MEG/36",
            "Stage 1 Water Mega ex from Snover, 350 HP, Metal weakness, retreat 4. Two Water mill six from the attacker's own deck and deal 100 per Basic Water Energy milled. Three Water deal 200 and the attacker takes 30 less, after Weakness and Resistance, next turn.",
        ),
        ..MEGA_EX
    },
    StandardCardEntry {
        canonical_name: "Mega Zygarde ex",
        canonical_set: "POR",
        canonical_number: "47",
        element: Some(ElementType::Fighting),
        hp: 310,
        categories: &[
            Effect::CoinFlipChance,
            Effect::BenchSnipeDamage,
            Effect::ActiveAttackDamage,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/POR/47",
            "Basic Fighting Mega ex, 310 HP, Grass weakness, retreat 2. Three Fighting deal 200 and the attacker takes 30 less, after Weakness and Resistance, next turn. Five Fighting flip once per opposing creature, dealing 150 on heads, with Weakness and Resistance only for the Active.",
        ),
        ..MEGA_EX
    },
    StandardCardEntry {
        canonical_name: "Decidueye ex",
        canonical_set: "POR",
        canonical_number: "12",
        stage: Some(CreatureStage::Stage2),
        element: Some(ElementType::Grass),
        hp: 320,
        prize_value: 2,
        has_rule_box: true,
        categories: &[
            Effect::ContinuousStatModifier,
            Effect::EnergyRemoval,
            Effect::ActiveAttackDamage,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/POR/12",
            "Stage 2 Grass ex from Dartrix, 320 HP, Fire weakness, retreat 2. While the opponent holds exactly four cards its attacks ignore every Colorless in their costs. Grass plus three Colorless deal 240 and discard one Energy from the opposing Active.",
        ),
        ..BASIC
    },
];

pub const PRINTING_ALIASES: &[PrintingAlias] = &[
    alias("SVP", "173", "SSP", "143"),
    alias("PRE", "74", "SSP", "143"),
    alias("SVP", "174", "PRE", "75"),
    alias("PRE", "167", "PRE", "75"),
    alias("PRE", "146", "PRE", "14"),
    alias("PRE", "144", "PRE", "6"),
    alias("PRE", "41", "SSP", "86"),
    alias("PRE", "156", "SSP", "86"),
    alias("PFL", "115", "PFL", "84"),
    alias("PFL", "128", "PFL", "84"),
    alias("MEG", "157", "MEG", "36"),
    alias("MEP", "71", "POR", "47"),
    alias("POR", "104", "POR", "47"),
    alias("POR", "120", "POR", "47"),
    alias("POR", "124", "POR", "47"),
    alias("POR", "100", "POR", "12"),
];

/// Species id the pool compiler assigns to `name` (first registration, one-based).
fn species_of(name: &str) -> u16 {
    let idx = all_standard_cards()
        .iter()
        .position(|e| e.canonical_name == name)
        .expect("registered species");
    idx as u16 + 1
}

fn def_of(set: &str, number: &str) -> CardDefId {
    CardDefId(resolve_printing(&PrintingId::new(set, number)).expect("registered printing") as u16)
}

pub fn author_card(entry: &StandardCardEntry) -> Option<Result<CardDraft, BuildError>> {
    use Element::{Fighting, Fire, Grass, Lightning, Metal, Psychic, Water};

    let build = || -> Result<Option<CardDraft>, BuildError> {
        let rwl = EnergyCost::triple(Fire, 1, Water, 1, Lightning, 1, 0);
        let take_30_less = |b: &mut prizeline_dsl::ProgramBuilder, damage| {
            b.deal_active_damage(damage)
                .apply_host_lock(HostLockKind::ReduceDamageTaken(30), DURING_OPP_NEXT_TURN);
        };
        let draft = match (entry.canonical_set, entry.canonical_number) {
            ("SSP", "143") => CardDraft {
                weakness: Some(Fighting),
                retreat: 1,
                attacks: vec![attack(cost_c(2), 30, |b| {
                    b.deal_active_damage(30).self_attack_damage(10);
                })?],
                ..CardDraft::default()
            }
            .gated_passive(None, PassiveEffect::EvolveIgnoringTimingWhileActive),
            ("PRE", "75") => CardDraft {
                weakness: Some(Fighting),
                retreat: 1,
                evolution_alias: Some((species_of("Eevee"), CardFilter::RuleBoxCreature)),
                attacks: vec![plain_attack(rwl, 200)?],
                ..CardDraft::default()
            },
            ("PRE", "14") => CardDraft {
                evolves_from: Some("Eevee"),
                weakness: Some(Water),
                retreat: 2,
                attacks: vec![
                    attack(EnergyCost::single(Fire, 1, 1), 130, |b| {
                        b.deal_active_damage(130).attach_all_to_one_chosen_slot(
                            CardFilter::BasicEnergy,
                            2,
                            BoardFilter::Any,
                        );
                    })?,
                    attack(rwl, 280, |b| {
                        b.deal_active_damage(280)
                            .apply_host_lock(HostLockKind::CantAttack, UNTIL_END_OF_NEXT_OWN_TURN);
                    })?,
                ],
                ..CardDraft::default()
            },
            ("PRE", "6") => CardDraft {
                evolves_from: Some("Eevee"),
                weakness: Some(Fire),
                retreat: 2,
                attacks: vec![
                    attack(EnergyCost::single(Grass, 1, 1), 0, |b| {
                        b.deal_scaled_damage(
                            0,
                            60,
                            DamageScale::BoardEnergy {
                                seat: Opponent,
                                filter: BoardFilter::Any,
                                element: None,
                            },
                            false,
                        );
                    })?,
                    attack(EnergyCost::triple(Grass, 1, Fire, 1, Water, 1, 0), 230, |b| {
                        b.deal_active_damage(230)
                            .heal_board_filtered(BoardFilter::BenchOnly, 100);
                    })?,
                ],
                ..CardDraft::default()
            },
            ("SSP", "86") => CardDraft {
                evolves_from: Some("Eevee"),
                weakness: Some(Metal),
                retreat: 2,
                attacks: vec![
                    attack(EnergyCost::single(Psychic, 1, 2), 160, |b| {
                        b.deal_active_damage(160).apply_host_lock(
                            HostLockKind::OppOutgoingDamagePenalty(100),
                            DURING_OPP_NEXT_TURN,
                        );
                    })?,
                    attack(EnergyCost::triple(Water, 1, Lightning, 1, Psychic, 1, 0), 0, |b| {
                        b.precondition(Condition::AttackUnusedLastOwnTurn {
                            def: def_of("SSP", "86"),
                            slot: 1,
                        })
                        .bounce_slots(Opponent, BoardFilter::BenchOnly, 2, false, true);
                    })?,
                ],
                ..CardDraft::default()
            },
            ("MEG", "107") => CardDraft {
                weakness: Some(Fighting),
                retreat: 1,
                attacks: vec![
                    attack(cost_c(1), 0, |b| {
                        b.apply_host_lock(
                            HostLockKind::OppOutgoingDamagePenalty(20),
                            DURING_OPP_NEXT_TURN,
                        );
                    })?,
                    plain_attack(cost_c(1), 10)?,
                ],
                ..CardDraft::default()
            },
            ("PFL", "84") => CardDraft {
                evolves_from: Some("Buneary"),
                weakness: Some(Fighting),
                retreat: 1,
                attacks: vec![
                    attack(cost_c(1), 60, |b| {
                        let boosted = b.declare_label();
                        let done = b.declare_label();
                        b.jump_if_to(Condition::HostMovedToActiveThisTurn, boosted)
                            .deal_active_damage(60)
                            .jump_to(done)
                            .bind_label(boosted)
                            .deal_active_damage(230)
                            .bind_label(done);
                    })?,
                    attack(cost_c(2), 160, |b| {
                        b.deal_active_damage_opts(160, true, true, true);
                    })?,
                ],
                ..CardDraft::default()
            },
            ("MEG", "36") => CardDraft {
                evolves_from: Some("Snover"),
                weakness: Some(Metal),
                retreat: 4,
                attacks: vec![
                    attack(EnergyCost::single(Water, 2, 0), 0, |b| {
                        b.discard_top_deck_count_matching(
                            Actor,
                            6,
                            CardFilter::BasicEnergyOfElement(Water),
                        )
                        .deal_scaled_damage(0, 100, DamageScale::LastCount, false);
                    })?,
                    attack(EnergyCost::single(Water, 3, 0), 200, |b| take_30_less(b, 200))?,
                ],
                ..CardDraft::default()
            },
            ("POR", "47") => CardDraft {
                weakness: Some(Grass),
                retreat: 2,
                attacks: vec![
                    attack(EnergyCost::single(Fighting, 3, 0), 200, |b| take_30_less(b, 200))?,
                    attack(EnergyCost::single(Fighting, 5, 0), 0, |b| {
                        b.targeted_hits(TargetedHits {
                            seat: Opponent,
                            filter: BoardFilter::Any,
                            picks: 1,
                            distinct: true,
                            all_matching: true,
                            per_slot_coin: true,
                            base: 150,
                            per_unit: 0,
                            scale: DamageScale::None,
                            kind: HitKind::Damage {
                                apply_wr: true,
                                ignore_effects: false,
                            },
                        });
                    })?,
                ],
                ..CardDraft::default()
            },
            ("POR", "12") => CardDraft {
                evolves_from: Some("Dartrix"),
                weakness: Some(Fire),
                retreat: 2,
                attacks: vec![attack(EnergyCost::single(Grass, 1, 3), 240, |b| {
                    b.deal_active_damage(240).slot_op(
                        SlotTarget::OppActive,
                        SlotAction::DiscardEnergy {
                            special_only: false,
                        },
                    );
                })?],
                ..CardDraft::default()
            }
            .gated_passive(
                Some(Condition::HandSize {
                    seat: Opponent,
                    cmp: Comparison::Eq,
                    n: 4,
                }),
                PassiveEffect::AttackCostModifier {
                    scope: CostScope::Host,
                    colorless_delta: 0,
                    any_type_reduction: 0,
                    ignore_colorless: true,
                },
            ),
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
    use crate::test_harness::{by_printing as printing, card as named, *};
    use prizeline_core::{Action, EffectKind, Phase, Seat, SettledBoardSlot, SettledEffect, Stage};

    fn slot<'a>(root: Card, under: &'a [Card], energy: &'a [Card]) -> SettledBoardSlot<'a> {
        SettledBoardSlot {
            root: Some(root),
            under_evolutions: under,
            attached_energy: energy,
            turn_entered: 1,
            ..Default::default()
        }
    }

    fn eevee() -> Card {
        printing("SSP", "143")
    }
    fn eevee_ex() -> Card {
        printing("PRE", "75")
    }
    fn flareon() -> Card {
        printing("PRE", "14")
    }
    fn leafeon() -> Card {
        printing("PRE", "6")
    }
    fn sylveon() -> Card {
        printing("SSP", "86")
    }
    fn buneary() -> Card {
        printing("MEG", "107")
    }
    fn lopunny() -> Card {
        printing("PFL", "84")
    }
    fn abomasnow() -> Card {
        printing("MEG", "36")
    }
    fn zygarde() -> Card {
        printing("POR", "47")
    }
    fn decidueye() -> Card {
        printing("POR", "12")
    }
    fn energy(name: &str, n: usize) -> Vec<Card> {
        vec![named(name); n]
    }
    fn evolve(card: Card, slot: usize) -> Action {
        Action::Evolve {
            def_id: card.0,
            slot: slot as u8,
        }
    }

    fn snover() -> [Card; 1] {
        [named("Snover")]
    }
    fn mega_abomasnow_body(energy: &[Card]) -> SettledBoardSlot<'_> {
        static UNDER: std::sync::OnceLock<[Card; 1]> = std::sync::OnceLock::new();
        slot(abomasnow(), UNDER.get_or_init(snover), energy)
    }

    #[test]
    fn compiled_printings_match_printed_stats_costs_species_and_sources() {
        use Element::{Colorless, Fighting, Fire, Grass, Lightning, Metal, Psychic, Water};
        use Stage::{Basic, Stage1, Stage2};
        assert_shard_verified(ENTRIES, PRINTING_ALIASES);
        let pool = compile_standard_card_pool().unwrap();
        let rwl = EnergyCost::triple(Fire, 1, Water, 1, Lightning, 1, 0);
        let one = |e, n, c| EnergyCost::single(e, n, c);
        type Row = (
            &'static str,
            &'static str,
            Stage,
            Element,
            u16,
            Element,
            u8,
            Option<&'static str>,
            u8,
            u32,
            bool,
            Vec<(EnergyCost, u16)>,
        );
        let rows: Vec<Row> = vec![
            ("SSP", "143", Basic, Colorless, 50, Fighting, 1, None, 1, 0, false, vec![(cost_c(2), 30)]),
            ("PRE", "75", Basic, Colorless, 200, Fighting, 1, None, 2, TRAIT_TERA, true, vec![(rwl, 200)]),
            (
                "PRE", "14", Stage1, Fire, 270, Water, 2, Some("Eevee"), 2, TRAIT_TERA, true,
                vec![(one(Fire, 1, 1), 130), (rwl, 280)],
            ),
            (
                "PRE", "6", Stage1, Grass, 270, Fire, 2, Some("Eevee"), 2, TRAIT_TERA, true,
                vec![(one(Grass, 1, 1), 0), (EnergyCost::triple(Grass, 1, Fire, 1, Water, 1, 0), 230)],
            ),
            (
                "SSP", "86", Stage1, Psychic, 270, Metal, 2, Some("Eevee"), 2, TRAIT_TERA, true,
                vec![(one(Psychic, 1, 2), 160), (EnergyCost::triple(Water, 1, Lightning, 1, Psychic, 1, 0), 0)],
            ),
            ("MEG", "107", Basic, Colorless, 70, Fighting, 1, None, 1, 0, false, vec![(cost_c(1), 0), (cost_c(1), 10)]),
            (
                "PFL", "84", Stage1, Colorless, 330, Fighting, 1, Some("Buneary"), 3, TRAIT_MEGA, false,
                vec![(cost_c(1), 60), (cost_c(2), 160)],
            ),
            (
                "MEG", "36", Stage1, Water, 350, Metal, 4, Some("Snover"), 3, TRAIT_MEGA, false,
                vec![(one(Water, 2, 0), 0), (one(Water, 3, 0), 200)],
            ),
            (
                "POR", "47", Basic, Fighting, 310, Grass, 2, None, 3, TRAIT_MEGA, false,
                vec![(one(Fighting, 3, 0), 200), (one(Fighting, 5, 0), 0)],
            ),
            ("POR", "12", Stage2, Grass, 320, Fire, 2, Some("Dartrix"), 2, 0, false, vec![(one(Grass, 1, 3), 240)]),
        ];
        assert_eq!(rows.len(), ENTRIES.len());
        for (set, num, stage, element, hp, weak, retreat, base, prizes, traits, tera, attacks) in rows {
            let def = &pool.card_defs[printing(set, num).0.0 as usize];
            assert_eq!((def.stage, def.element, def.hp), (Some(stage), element, hp), "{set}-{num}");
            assert_eq!((def.weakness, def.resistance, def.retreat_cost), (Some(weak), None, retreat));
            assert_eq!(
                def.evolves_from_species,
                base.map(|name| pool.card_defs[named(name).0.0 as usize].species_id)
            );
            assert_eq!((def.prize_value, def.trait_mask, def.is_tera), (prizes, traits, tera));
            assert_eq!(def.has_rule_box, prizes > 1);
            assert!(!def.is_ace_spec);
            assert_eq!(
                def.attacks.iter().flatten().map(|a| (a.cost, a.base_damage)).collect::<Vec<_>>(),
                attacks
            );
        }
        // The new Eevee shares the species of the earlier printing, so every Eeveelution
        // evolves from either copy.
        let sfa = &pool.card_defs[printing("SFA", "50").0.0 as usize];
        let ssp = &pool.card_defs[eevee().0.0 as usize];
        assert_ne!(sfa.id, ssp.id);
        assert_eq!(sfa.species_id, ssp.species_id);
        let alias = pool.card_defs[eevee_ex().0.0 as usize].evolution_alias;
        assert_eq!(alias, Some((ssp.species_id, CardFilter::RuleBoxCreature)));
        for a in PRINTING_ALIASES {
            assert_eq!(printing(a.set, a.number), printing(a.canonical_set, a.canonical_number));
        }
    }

    #[test]
    fn rule_box_is_exactly_ex_so_the_rainbow_dna_filter_admits_only_ex() {
        for e in all_standard_cards() {
            if e.has_rule_box {
                assert!(e.canonical_name.ends_with(" ex"), "{}", e.canonical_name);
            }
        }
    }

    #[test]
    fn boosted_evolution_ignores_timing_only_while_active() {
        let flare = flareon();
        // (turn, root, active?, entered this turn?) -> may evolve
        let cases = [
            (3, eevee(), true, true, true),
            (3, eevee(), false, true, false),
            (3, printing("SFA", "50"), true, true, false),
            (1, eevee(), true, true, true),
            (1, printing("SFA", "50"), true, true, false),
            (3, eevee(), false, false, true),
        ];
        for (turn, root, active, fresh, legal) in cases {
            let mut board = empty_board();
            let body = SettledBoardSlot {
                turn_entered: if fresh { turn } else { 1 },
                ..slot(root, &[], &[])
            };
            let at = if active { 0 } else { OWN_BENCH };
            if active {
                board[0] = body;
            } else {
                board[0] = slot(buneary(), &[], &[]);
                board[OWN_BENCH] = body;
            }
            board[OPP] = mega_abomasnow_body(&[]);
            let mut pos = Position::on(board);
            pos.turn = turn;
            pos.hand[0] = vec![flare];
            let g = pos.game();
            assert_eq!(g.legal(evolve(flare, at)), legal, "turn {turn}, {root:?}, active {active}");
        }
    }

    #[test]
    fn reckless_charge_hits_for_thirty_and_ten_to_itself() {
        let colorless = energy("Psychic Energy", 2);
        let mut board = empty_board();
        board[0] = slot(eevee(), &[], &colorless);
        board[OPP] = mega_abomasnow_body(&[]);
        let mut g = Position::on(board).game();
        g.act(ATTACK_0);
        assert_eq!(g.damage(OPP), 30);
        assert_eq!(g.damage(0), 10);
    }

    fn haunter_from_eevee(defs: &mut [prizeline_core::CardDef]) {
        let eevee_species = defs[printing("SFA", "50").0.0 as usize].species_id;
        defs[printing("PFL", "55").0.0 as usize].evolves_from_species = Some(eevee_species);
    }

    #[test]
    fn rainbow_dna_admits_every_ex_from_eevee_from_hand_with_normal_timing() {
        let non_ex = printing("PFL", "55");
        let evolutions = [flareon(), leafeon(), sylveon(), non_ex];
        for (turn, fresh) in [(3, false), (3, true), (1, false)] {
            let mut board = empty_board();
            board[0] = slot(printing("SFA", "50"), &[], &[]);
            board[OWN_BENCH] = SettledBoardSlot {
                turn_entered: if fresh { turn } else { 1 },
                ..slot(eevee_ex(), &[], &[])
            };
            board[OPP] = mega_abomasnow_body(&[]);
            let mut pos = Position::on(board);
            pos.turn = turn;
            pos.hand[0] = evolutions.to_vec();
            pos.patch_defs = Some(haunter_from_eevee);
            let g = pos.game();
            let timing_ok = turn > 2 && !fresh;
            for evo in evolutions {
                // Plain Eevee accepts every evolution, ex or not.
                assert_eq!(g.legal(evolve(evo, 0)), turn > 2, "{evo:?} onto Eevee");
                // Eevee ex accepts only the ex ones, and only with normal timing.
                assert_eq!(
                    g.legal(evolve(evo, OWN_BENCH)),
                    timing_ok && evo != non_ex,
                    "{evo:?} onto Eevee ex at turn {turn}, fresh {fresh}"
                );
            }
            if timing_ok {
                let mut g = g;
                g.act(evolve(sylveon(), OWN_BENCH));
                let body = g.slot(OWN_BENCH);
                assert_eq!(body.root_def, Some(sylveon().0));
                assert_eq!(body.under_evolutions, [eevee_ex().0]);
            }
        }
    }

    #[test]
    fn coruscating_quartz_needs_fire_water_and_lightning() {
        for (third, legal) in [("Lightning Energy", true), ("Psychic Energy", false)] {
            let attached = [named("Fire Energy"), named("Water Energy"), named(third)];
            let mut board = empty_board();
            board[0] = slot(eevee_ex(), &[], &attached);
            board[OPP] = mega_abomasnow_body(&[]);
            let mut g = Position::on(board).game();
            assert_eq!(g.legal(ATTACK_0), legal);
            if legal {
                g.act(ATTACK_0);
                assert_eq!(g.damage(OPP), 200);
            }
        }
    }

    #[test]
    fn burning_charge_puts_up_to_two_basic_energy_on_one_chosen_creature() {
        let fire = named("Fire Energy");
        let water = named("Water Energy");
        let attached = [fire, named("Psychic Energy")];
        let under = [eevee()];
        let mut board = empty_board();
        board[0] = slot(flareon(), &under, &attached);
        board[OWN_BENCH] = slot(printing("SFA", "50"), &[], &[]);
        board[OPP] = mega_abomasnow_body(&[]);
        let mut pos = Position::on(board);
        pos.deck[0] = vec![fire, water, named("Buddy-Buddy Poffin")];
        let mut g = pos.game();
        g.act(ATTACK_0);
        assert_eq!(g.damage(OPP), 130);
        g.act(choose_card(fire));
        g.act(choose_card(water));
        assert!(g.legal(target(0)) && g.legal(target(OWN_BENCH)));
        g.act(target(OWN_BENCH));
        g.settle();
        assert_eq!(g.energy(OWN_BENCH), sorted(vec![fire.0, water.0]));
        assert_eq!(g.energy(0), sorted(vec![fire.0, named("Psychic Energy").0]));
    }

    #[test]
    fn carnelian_locks_the_attacker_through_its_next_turn_only() {
        let attached = [named("Fire Energy"), named("Water Energy"), named("Lightning Energy")];
        let under = [eevee()];
        let mut board = empty_board();
        board[0] = slot(flareon(), &under, &attached);
        board[OPP] = mega_abomasnow_body(&[]);
        let mut g = Position::on(board).game();
        g.act(ATTACK_1);
        assert_eq!(g.damage(OPP), 280);
        g.act_p1(Action::EndTurn);
        assert!(!g.legal(ATTACK_0) && !g.legal(ATTACK_1));
        g.act(Action::EndTurn);
        g.act_p1(Action::EndTurn);
        assert!(g.legal(ATTACK_0) && g.legal(ATTACK_1));
    }

    #[test]
    fn verdant_storm_counts_energy_across_the_whole_opposing_board() {
        let water = named("Water Energy");
        let under = [eevee()];
        let attached = [named("Grass Energy"), named("Psychic Energy")];
        for (active_energy, bench_energy, expected) in [(0, 0, 0), (2, 0, 120), (2, 1, 180), (0, 3, 180)] {
            let active = energy("Water Energy", active_energy);
            let bench = vec![water; bench_energy];
            let mut board = empty_board();
            board[0] = slot(leafeon(), &under, &attached);
            board[OPP] = mega_abomasnow_body(&active);
            board[OPP_BENCH] = slot(named("Snover"), &[], &bench);
            // Friendly Energy never counts.
            board[OWN_BENCH] = slot(printing("SFA", "50"), &[], &active);
            let mut g = Position::on(board).game();
            g.act(ATTACK_0);
            assert_eq!(g.damage(OPP), expected, "{active_energy}+{bench_energy}");
        }
    }

    #[test]
    fn moss_agate_heals_each_friendly_bench_creature_but_not_the_active() {
        let attached = [named("Grass Energy"), named("Fire Energy"), named("Water Energy")];
        let under = [eevee()];
        let mut board = empty_board();
        board[0] = SettledBoardSlot { damage: 100, ..slot(leafeon(), &under, &attached) };
        board[OWN_BENCH] = SettledBoardSlot { damage: 150, ..slot(eevee_ex(), &[], &[]) };
        board[OWN_BENCH + 1] = SettledBoardSlot { damage: 30, ..slot(buneary(), &[], &[]) };
        board[OPP] = mega_abomasnow_body(&[]);
        board[OPP_BENCH] = SettledBoardSlot { damage: 50, ..slot(named("Snover"), &[], &[]) };
        let mut g = Position::on(board).game();
        g.act(ATTACK_1);
        assert_eq!(g.damage(OPP), 230);
        assert_eq!(g.damage(0), 100);
        assert_eq!(g.damage(OWN_BENCH), 50);
        assert_eq!(g.damage(OWN_BENCH + 1), 0);
        assert_eq!(g.damage(OPP_BENCH), 50);
    }

    /// P0 attacks with `attack`; P1's Mega Abomasnow ex answers with Frost Barrier (200).
    fn answered_by_frost_barrier(mut board: Board<'_>, attack: Action) -> (Game, u16) {
        let water: &'static [Card] = Box::leak(energy("Water Energy", 3).into_boxed_slice());
        board[OPP] = mega_abomasnow_body(water);
        let mut g = Position::on(board).game();
        g.act(attack);
        let dealt = g.damage(OPP);
        g.act_p1(ATTACK_1);
        (g, dealt)
    }

    #[test]
    fn magical_charm_cuts_the_defenders_next_attack_by_one_hundred() {
        let attached = [named("Psychic Energy"); 3];
        let under = [eevee()];
        let mut board = empty_board();
        board[0] = slot(sylveon(), &under, &attached);
        let (g, dealt) = answered_by_frost_barrier(board, ATTACK_0);
        assert_eq!(dealt, 160);
        assert_eq!(g.damage(0), 100);
    }

    #[test]
    fn charm_cuts_the_defenders_next_attack_by_twenty_and_skip_hits_ten() {
        let attached = [named("Psychic Energy")];
        let mut board = empty_board();
        board[0] = slot(buneary(), &[], &attached);
        // Buneary has 70 HP; Snover's Icy Snow (two Water, 30) is answered.
        let water = energy("Water Energy", 2);
        board[OPP] = slot(named("Snover"), &[], &water);
        let mut g = Position::on(board).game();
        g.act(ATTACK_0);
        assert_eq!(g.damage(OPP), 0);
        g.act_p1(ATTACK_1);
        assert_eq!(g.damage(0), 10);
        let mut board = empty_board();
        board[0] = slot(buneary(), &[], &attached);
        board[OPP] = slot(named("Snover"), &[], &water);
        let mut g = Position::on(board).game();
        g.act(ATTACK_1);
        assert_eq!(g.damage(OPP), 10);
    }

    #[test]
    fn the_charm_penalty_binds_to_the_defender_not_the_opposing_seat() {
        let attached = [named("Psychic Energy")];
        let fuel = energy("Water Energy", 3);
        let water = energy("Water Energy", 2);
        let mut board = empty_board();
        board[0] = slot(buneary(), &[], &attached);
        board[OPP] = slot(named("Snover"), &[], &fuel);
        board[OPP_BENCH] = slot(named("Snover"), &[], &water);
        let mut g = Position::on(board).game();
        g.act(ATTACK_0);
        g.act_p1(Action::Retreat { bench_slot: OPP_BENCH as u8 });
        while g.state.phase() == Phase::AwaitPrompt && g.state.chooser() == Seat::P1 {
            let legal = g.legal_actions();
            g.act(legal[0]);
        }
        g.act_p1(ATTACK_1);
        assert_eq!(g.damage(0), 30);
    }

    fn angelite_board<'a>(sylveon_energy: &'a [Card], opp_bench: usize) -> Board<'a> {
        let mut board = empty_board();
        board[0] = slot(sylveon(), &[], sylveon_energy);
        board[0].under_evolutions = Box::leak(Box::new([eevee()]));
        board[OPP] = mega_abomasnow_body(&[]);
        let benched = [named("Snover"), buneary(), eevee_ex()];
        for (i, card) in benched.into_iter().take(opp_bench).enumerate() {
            board[OPP_BENCH + i] = slot(card, &[], &[]);
            board[OPP_BENCH + i].attached_energy = Box::leak(Box::new([named("Water Energy")]));
        }
        board
    }

    #[test]
    fn angelite_shuffles_two_chosen_benched_creatures_with_attachments_into_their_deck() {
        let attached = [named("Water Energy"), named("Lightning Energy"), named("Psychic Energy")];
        let mut g = Position::on(angelite_board(&attached, 3)).game();
        let deck_before = g.opp_view().own_deck_len;
        g.act(ATTACK_1);
        assert!(!g.legal(target(OPP)));
        g.act(target(OPP_BENCH));
        assert!(!g.legal(target(OPP_BENCH)));
        g.act(target(OPP_BENCH + 2));
        g.settle();
        assert_eq!(g.slot_def(OPP_BENCH), None);
        assert_eq!(g.slot_def(OPP_BENCH + 2), None);
        assert_eq!(g.slot_def(OPP_BENCH + 1), Some(buneary().0));
        assert_eq!(g.damage(OPP), 0);
        // Two creatures and their two Water Energy went back; P1 then drew one.
        assert_eq!(g.opp_view().own_deck_len, deck_before + 4 - 1);
    }

    #[test]
    fn angelite_takes_a_lone_benched_creature_and_whiffs_on_an_empty_bench() {
        let attached = [named("Water Energy"), named("Lightning Energy"), named("Psychic Energy")];
        for bench in [0, 1] {
            let mut g = Position::on(angelite_board(&attached, bench)).game();
            g.act(ATTACK_1);
            if bench == 1 {
                g.act(target(OPP_BENCH));
                g.settle();
            }
            assert_eq!(g.slot_def(OPP_BENCH), None);
            assert_eq!(g.state.active_seat(), Seat::P1);
        }
    }

    #[test]
    fn angelite_is_locked_the_turn_after_any_friendly_use_only() {
        let attached = [named("Water Energy"), named("Lightning Energy"), named("Psychic Energy")];
        let mut g = Position::on(angelite_board(&attached, 0)).game();
        g.act(ATTACK_1);
        g.act_p1(Action::EndTurn);
        assert!(g.legal(ATTACK_0));
        assert!(!g.legal(ATTACK_1));
        g.act(Action::EndTurn);
        g.act_p1(Action::EndTurn);
        assert!(g.legal(ATTACK_1));
        // Magical Charm on the previous turn does not lock Angelite.
        let mut g = Position::on(angelite_board(&attached, 0)).game();
        g.act(ATTACK_0);
        g.act_p1(Action::EndTurn);
        assert!(g.legal(ATTACK_1));
        // A seeded history entry from a different Sylveon ex copy locks it as well.
        let mut pos = Position::on(angelite_board(&attached, 0));
        pos.effects = vec![SettledEffect {
            kind: EffectKind::AttackHistory,
            subject_seat: Seat::P0,
            subject_slot: None,
            expiry_turn: 4,
            expiry_phase: Phase::TurnStartDraw,
            param: sylveon().0.0,
            extra: 1,
            source_slot: None,
        }];
        assert!(!pos.game().legal(ATTACK_1));
    }

    #[test]
    fn gale_thrust_adds_170_only_after_moving_up_from_the_bench_this_turn() {
        let colorless = [named("Psychic Energy")];
        let under = [buneary()];
        for moved in [false, true] {
            let mut board = empty_board();
            board[0] = SettledBoardSlot {
                moved_to_active_this_turn: moved,
                ..slot(lopunny(), &under, &colorless)
            };
            board[OPP] = mega_abomasnow_body(&[]);
            let mut g = Position::on(board).game();
            g.act(ATTACK_0);
            assert_eq!(g.damage(OPP), if moved { 230 } else { 60 });
        }
        // A real retreat sets the flag.
        let mut board = empty_board();
        let fuel = [named("Psychic Energy")];
        board[0] = slot(buneary(), &[], &fuel);
        board[OWN_BENCH] = slot(lopunny(), &under, &colorless);
        board[OPP] = mega_abomasnow_body(&[]);
        let mut g = Position::on(board).game();
        g.act(Action::Retreat { bench_slot: OWN_BENCH as u8 });
        assert_eq!(g.slot_def(0), Some(lopunny().0));
        g.act(ATTACK_0);
        assert_eq!(g.damage(OPP), 230);
    }

    #[test]
    fn spiky_hopper_ignores_effects_on_the_opposing_active() {
        let colorless = energy("Psychic Energy", 2);
        let under = [buneary()];
        let reduction = [SettledEffect {
            kind: EffectKind::ReduceDamageTakenHost,
            subject_seat: Seat::P1,
            subject_slot: Some(OPP as u8),
            expiry_turn: 10,
            expiry_phase: Phase::TurnStartDraw,
            param: 30,
            extra: 0,
            source_slot: None,
        }];
        for (attack, effects, expected) in [
            (ATTACK_1, &[][..], 160),
            (ATTACK_1, &reduction[..], 160),
            (ATTACK_0, &reduction[..], 30),
        ] {
            let mut board = empty_board();
            board[0] = slot(lopunny(), &under, &colorless);
            board[OPP] = mega_abomasnow_body(&[]);
            let mut pos = Position::on(board);
            pos.effects = effects.to_vec();
            let mut g = pos.game();
            g.act(attack);
            assert_eq!(g.damage(OPP), expected);
        }
    }

    #[test]
    fn hammer_lanche_mills_six_and_counts_only_basic_water_energy() {
        let water = named("Water Energy");
        let other = named("Psychic Energy");
        let attached = energy("Water Energy", 2);
        let decks: [(Vec<Card>, u16); 3] = [
            (vec![water, other, water, named("Snover"), water, other, water], 300),
            (vec![other; 7], 0),
            (vec![water, water], 200),
        ];
        for (deck, expected) in decks {
            let short = deck.len() < 6;
            let mut board = empty_board();
            board[0] = mega_abomasnow_body(&attached);
            board[OPP] = slot(zygarde(), &[], &[]);
            let mut pos = Position::on(board);
            pos.deck[0] = deck;
            if short {
                pos.pad = Pad::Discard;
            }
            let mut g = pos.game();
            let discard_before = g.view().own_discard.len();
            let deck_before = g.view().own_deck_len;
            g.act(ATTACK_0);
            assert_eq!(g.damage(OPP), expected);
            let milled = usize::from(deck_before.min(6));
            assert_eq!(g.view().own_discard.len(), discard_before + milled);
        }
    }

    #[test]
    fn frost_barrier_and_gaia_wave_take_thirty_less_during_the_next_opposing_turn() {
        // Mega Abomasnow ex vs Mega Abomasnow ex: 200 dealt, 170 taken back.
        let water = energy("Water Energy", 3);
        let mut board = empty_board();
        board[0] = mega_abomasnow_body(&water);
        let (g, dealt) = answered_by_frost_barrier(board, ATTACK_1);
        assert_eq!((dealt, g.damage(0)), (200, 170));
        // Mega Zygarde ex vs Mega Abomasnow ex: same shape.
        let fighting = energy("Fighting Energy", 3);
        let mut board = empty_board();
        board[0] = slot(zygarde(), &[], &fighting);
        let (g, dealt) = answered_by_frost_barrier(board, ATTACK_0);
        assert_eq!((dealt, g.damage(0)), (200, 170));
    }

    #[test]
    fn nullifying_zero_flips_per_opposing_creature_with_weakness_only_on_the_active() {
        let fighting = energy("Fighting Energy", 5);
        let lopunny_under = [buneary()];
        let mut board = empty_board();
        board[0] = slot(zygarde(), &[], &fighting);
        // Active Mega Lopunny ex is weak to Fighting; the benched copy is not doubled.
        board[OPP] = slot(lopunny(), &lopunny_under, &[]);
        board[OPP_BENCH] = slot(lopunny(), &lopunny_under, &[]);
        board[OPP_BENCH + 1] = slot(eevee_ex(), &[], &[]);
        board[OPP_BENCH + 2] = mega_abomasnow_body(&[]);
        board[OPP_BENCH + 3] = mega_abomasnow_body(&[]);
        let mut g = Position::on(board).game();
        g.act(ATTACK_1);
        g.resolve(&[HEADS, HEADS, HEADS, TAILS, HEADS]);
        assert_eq!(g.damage(OPP), 300);
        assert_eq!(g.damage(OPP_BENCH), 150);
        // Tera ex on the Bench takes no attack damage.
        assert_eq!(g.damage(OPP_BENCH + 1), 0);
        assert_eq!(g.damage(OPP_BENCH + 2), 0);
        assert_eq!(g.damage(OPP_BENCH + 3), 150);
        let mut g = Position::on(board).game();
        g.act(ATTACK_1);
        g.resolve(&[TAILS; 5]);
        for s in [OPP, OPP_BENCH, OPP_BENCH + 1, OPP_BENCH + 2, OPP_BENCH + 3] {
            assert_eq!(g.damage(s), 0);
        }
    }

    fn decidueye_game(opp_hand: usize, extra: usize, opp_energy: &[Card]) -> Game {
        let mut attached = vec![named("Grass Energy")];
        attached.extend(energy("Psychic Energy", extra));
        let attached: &'static [Card] = Box::leak(attached.into_boxed_slice());
        let under: &'static [Card] = Box::leak(Box::new([named("Dartrix"), named("Rowlet")]));
        let opp_energy: &'static [Card] = Box::leak(opp_energy.to_vec().into_boxed_slice());
        let mut board = empty_board();
        board[0] = slot(decidueye(), under, attached);
        board[OPP] = mega_abomasnow_body(opp_energy);
        let mut pos = Position::on(board);
        pos.hand[1] = vec![named("Psychic Energy"); opp_hand];
        pos.game()
    }

    #[test]
    fn snipers_eye_ignores_colorless_only_against_exactly_four_cards() {
        for (hand, extra, legal) in [(4, 0, true), (3, 0, false), (5, 0, false), (3, 3, true), (4, 2, true)] {
            let g = decidueye_game(hand, extra, &[]);
            assert_eq!(g.legal(ATTACK_0), legal, "hand {hand}, extra {extra}");
        }
    }

    #[test]
    fn crushing_arrow_discards_one_energy_from_the_opposing_active() {
        let water = named("Water Energy");
        let mut g = decidueye_game(4, 0, &[water, water]);
        g.act(ATTACK_0);
        assert_eq!(g.damage(OPP), 240);
        assert_eq!(g.energy(OPP), [water.0]);
        let psychic = named("Psychic Energy");
        let mut g = decidueye_game(4, 0, &[water, psychic]);
        g.act(ATTACK_0);
        assert!(g.legal(choose_card(water)) && g.legal(choose_card(psychic)));
        g.act(choose_card(psychic));
        assert_eq!(g.energy(OPP), [water.0]);
        let mut g = decidueye_game(4, 0, &[]);
        g.act(ATTACK_0);
        assert_eq!(g.damage(OPP), 240);
        assert_eq!(g.state.active_seat(), Seat::P1);
    }
}
