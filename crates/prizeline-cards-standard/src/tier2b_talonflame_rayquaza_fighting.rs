//! Tier 2B Standard shard: Talonflame ex, Mega Kangaskhan ex, Bloodmoon Ursaluna ex,
//! Fighting line techs (Riolu PRE-50, Makuhita/Hariyama), Ignition Energy,
//! Ciphermaniac's Codebreaking, Dusk Ball, and Secret Box.
//!
//! Every entry is independently authored from public official card printings
//! (Limitless TCG card pages cited per printing in `ruling_ref`) and the
//! `Standard2026_02` rulebook. Effects are typed bytecode built through
//! `ProgramBuilder`; no printed card prose is stored here.
//!
//! Printings whose printed rules require an engine/IR primitive not yet present
//! in `prizeline-core` are omitted rather than approximated:
//! - `Mega Rayquaza ex` (`DLR-84`): needs top-N deck look that attaches a Basic
//!   Energy directly to host + shuffles remaining looked-at cards to bottom of
//!   deck, and a multi-element `DamageScale` summing Fire + Lightning Energy.
//! - `Ethan's Ho-Oh ex` (`DRI-39`): needs `BoardFilter::BenchWithTrait(u32)` and
//!   a board-wide heal instruction (`HealBoard`).
//! - `Iron Thorns ex` (`TWM-77`): *Volt Cyclone* requires moving 1 Energy from
//!   the attacking Active host specifically to Bench (`MoveAttachedEnergy` lets
//!   the player move Energy from any friendly slot).
//! - `Blowtorch` (`PFL-86`): needs `BoardFilter::HasTool`, target-guarded mode
//!   selection, and mandatory `min: 1` on `Instr::DiscardTools`.
//! - `Ethan's Adventure` (`DRI-165`): needs a combined `CardFilter` matching
//!   Ethan's creatures OR Basic Fire Energy for a single `0..=3` pick.
//! - `Rocky Fighting Energy` (`POR-87`): needs an element-gated
//!   `PassiveEffect::PreventOppAttackEffectsIfElement { element }`.
//! - `Solrock` (`MEG-75`): *Cosmic Beam* ignores Weakness and Resistance, which
//!   `deal_attack_damage` always applies on Active targets.
//! - `Wally's Compassion` (`MEG-132`): returns attached Energy to the owner's
//!   **hand** (not discard, unlike `HealSlotAndDiscardAttachedEnergy`) and
//!   requires `BoardFilter::DamagedWithTrait(TRAIT_MEGA)`.

use crate::author::{CardDraft, ability, attack, cost_c, pick, plain_attack, prog, trigger};
use crate::traits::TRAIT_MEGA;
use crate::{
    CardProvenance, CardVerificationStatus, PrintingAlias, StandardCardEntry,
};
use prizeline_core::bytecode::{DamageScale, HostLockKind, TopDeckRest};
use prizeline_core::spec::EnergyProvision;
use prizeline_core::{
    BoardFilter, CardFilter, Condition, Element, EnergyCost, PassiveEffect, PickDest, PickZone,
    RelSeat, TriggerKind,
};
use prizeline_dsl::{
    BuildError, CardSupertype, CreatureStage, EffectCategory, ElementType, EnergyKind, RulingRef,
    TrainerKind,
};

/// Disjoint named-group bit for `Mega Kangaskhan ex`'s once-per-turn Active draw
/// ability (Shard 2B budget: bits 4, 5).
const RUN_ERRAND_GROUP_BIT: u8 = 4;

/// "During your next turn": expires at the start of the actor's turn after next.
const UNTIL_END_OF_NEXT_OWN_TURN: u8 = 3;

const fn verified_ref(source: &'static str, note: &'static str) -> CardProvenance {
    CardProvenance {
        status: CardVerificationStatus::Verified,
        ruling: RulingRef { source, note },
    }
}

const BASE: StandardCardEntry = StandardCardEntry {
    canonical_name: "",
    canonical_set: "",
    canonical_number: "",
    supertype: CardSupertype::Creature,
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
    categories: &[],
    provenance: verified_ref("", ""),
};

const fn trainer_entry(
    name: &'static str,
    set: &'static str,
    number: &'static str,
    kind: TrainerKind,
    is_ace_spec: bool,
    categories: &'static [EffectCategory],
    provenance: CardProvenance,
) -> StandardCardEntry {
    StandardCardEntry {
        canonical_name: name,
        canonical_set: set,
        canonical_number: number,
        supertype: CardSupertype::Trainer,
        trainer_kind: Some(kind),
        is_ace_spec,
        categories,
        provenance,
        ..BASE
    }
}

pub const ENTRIES: &[StandardCardEntry] = &[
    // --- Pokemon ---
    StandardCardEntry {
        canonical_name: "Talonflame ex",
        canonical_set: "DLR",
        canonical_number: "88",
        stage: Some(CreatureStage::Stage2),
        element: Some(ElementType::Colorless),
        hp: 280,
        prize_value: 2,
        has_rule_box: true,
        categories: &[
            EffectCategory::ActiveAttackDamage,
            EffectCategory::DeckSearchAndShuffle,
        ],
        provenance: verified_ref(
            "https://limitlesstcg.com/cards/DLR/88; official-rulebook-2026-02",
            "Stage 2 Colorless ex 280 HP (2 prizes); may be benched directly from hand while owner has a Colorless Mega ex in play; [C][C] 150 + optional unrevealed search for up to 2 cards and shuffle; weak Lightning, resist Fighting, retreat 0",
        ),
        ..BASE
    },
    StandardCardEntry {
        canonical_name: "Bloodmoon Ursaluna ex",
        canonical_set: "TWM",
        canonical_number: "141",
        stage: Some(CreatureStage::Basic),
        element: Some(ElementType::Colorless),
        hp: 260,
        prize_value: 2,
        has_rule_box: true,
        categories: &[
            EffectCategory::ContinuousStatModifier,
            EffectCategory::ActiveAttackDamage,
            EffectCategory::PlayRestrictionLock,
        ],
        provenance: verified_ref(
            "https://limitlesstcg.com/cards/TWM/141; official-rulebook-2026-02",
            "Basic Colorless ex 260 HP (2 prizes); passive reduces Colorless attack cost by 1 per Prize taken by opponent; [C][C][C][C][C] 240 and cannot attack on owner's next turn; weak Fighting, retreat 3",
        ),
        ..BASE
    },
    StandardCardEntry {
        canonical_name: "Mega Kangaskhan ex",
        canonical_set: "MEG",
        canonical_number: "104",
        stage: Some(CreatureStage::Basic),
        element: Some(ElementType::Colorless),
        hp: 300,
        prize_value: 3,
        trait_mask: TRAIT_MEGA,
        has_rule_box: true,
        categories: &[
            EffectCategory::DrawCards,
            EffectCategory::ActiveAttackDamage,
            EffectCategory::CoinFlipChance,
        ],
        provenance: verified_ref(
            "https://limitlesstcg.com/cards/MEG/104; official-rulebook-2026-02",
            "Basic Colorless Mega Evolution ex 300 HP (3 prizes); named-group once-per-turn ability while Active draws 2; [C][C][C] 200 + 50 per heads flipping until tails; weak Fighting, retreat 3",
        ),
        ..BASE
    },
    StandardCardEntry {
        canonical_name: "Riolu",
        canonical_set: "PRE",
        canonical_number: "50",
        stage: Some(CreatureStage::Basic),
        element: Some(ElementType::Fighting),
        hp: 70,
        categories: &[
            EffectCategory::ActiveAttackDamage,
            EffectCategory::CoinFlipChance,
        ],
        provenance: verified_ref(
            "https://limitlesstcg.com/cards/PRE/50; official-rulebook-2026-02",
            "Basic Fighting 70 HP (distinct printing sharing species with MEG/76); [F] 10 + 20 on heads coin flip; weak Psychic, retreat 1",
        ),
        ..BASE
    },
    StandardCardEntry {
        canonical_name: "Makuhita",
        canonical_set: "MEG",
        canonical_number: "72",
        stage: Some(CreatureStage::Basic),
        element: Some(ElementType::Fighting),
        hp: 80,
        categories: &[EffectCategory::ActiveAttackDamage],
        provenance: verified_ref(
            "https://limitlesstcg.com/cards/MEG/72; official-rulebook-2026-02",
            "Basic Fighting 80 HP; [F] 10 and [F][F] 30 vanilla attacks; weak Psychic, retreat 2",
        ),
        ..BASE
    },
    StandardCardEntry {
        canonical_name: "Hariyama",
        canonical_set: "MEG",
        canonical_number: "73",
        stage: Some(CreatureStage::Stage1),
        element: Some(ElementType::Fighting),
        hp: 150,
        categories: &[
            EffectCategory::ReactiveTrigger,
            EffectCategory::SwitchActive,
            EffectCategory::ActiveAttackDamage,
            EffectCategory::PlaceDamageCounters,
        ],
        provenance: verified_ref(
            "https://limitlesstcg.com/cards/MEG/73; official-rulebook-2026-02",
            "Stage 1 Fighting 150 HP evolving from Makuhita; optional on-evolve-from-hand trigger switches opponent Bench to Active; [F][F][F] 210 + 70 self-damage (no W/R); weak Psychic, retreat 3",
        ),
        ..BASE
    },
    // --- Trainers ---
    trainer_entry(
        "Ciphermaniac's Codebreaking",
        "TEF",
        "145",
        TrainerKind::Supporter,
        false,
        &[EffectCategory::DeckSearchAndShuffle],
        verified_ref(
            "https://limitlesstcg.com/cards/TEF/145; official-rulebook-2026-02",
            "Supporter: search deck for 2 cards privately, shuffle remaining deck, and place those 2 cards on top in chosen order",
        ),
    ),
    trainer_entry(
        "Dusk Ball",
        "SSP",
        "175",
        TrainerKind::Item,
        false,
        &[EffectCategory::DeckSearchAndShuffle],
        verified_ref(
            "https://limitlesstcg.com/cards/SSP/175; official-rulebook-2026-02",
            "Item: inspect bottom 7 cards of deck, optionally move 1 creature to hand, and shuffle remaining cards back into deck",
        ),
    ),
    trainer_entry(
        "Secret Box",
        "TWM",
        "163",
        TrainerKind::Item,
        true,
        &[EffectCategory::DeckSearchAndShuffle],
        verified_ref(
            "https://limitlesstcg.com/cards/TWM/163; official-rulebook-2026-02",
            "ACE SPEC Item: requires discarding 3 other hand cards; search deck for up to 1 Item, 1 Tool, 1 Supporter, and 1 Stadium, reveal to hand, then shuffle",
        ),
    ),
    // --- Special Energy ---
    StandardCardEntry {
        canonical_name: "Ignition Energy",
        canonical_set: "WHT",
        canonical_number: "86",
        supertype: CardSupertype::Energy,
        energy_kind: Some(EnergyKind::Special),
        element: Some(ElementType::Colorless),
        categories: &[EffectCategory::ContinuousStatModifier],
        provenance: verified_ref(
            "https://limitlesstcg.com/cards/WHT/86; official-rulebook-2026-02",
            "Special Energy: provides [C] on a Basic or [C][C][C] on an Evolution host; discarded at the end of its owner's turn",
        ),
        ..BASE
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

/// Functional reprints verified printing-by-printing on Limitless TCG.
pub const PRINTING_ALIASES: &[PrintingAlias] = &[
    // Talonflame ex (DLR-88)
    alias("DLR", "124", "DLR", "88"),
    // Bloodmoon Ursaluna ex (TWM-141) — note PRE/143 is Tyme; PRE reprint is PRE/168.
    alias("TWM", "202", "TWM", "141"),
    alias("TWM", "216", "TWM", "141"),
    alias("TWM", "222", "TWM", "141"),
    alias("SVP", "177", "TWM", "141"),
    alias("PRE", "168", "TWM", "141"),
    // Mega Kangaskhan ex (MEG-104)
    alias("MEG", "164", "MEG", "104"),
    alias("MEG", "182", "MEG", "104"),
    alias("MEP", "25", "MEG", "104"),
    // Makuhita (MEG-72)
    alias("MEP", "68", "MEG", "72"),
    // Ciphermaniac's Codebreaking (TEF-145) — note PRE/105 is Crispin; PRE reprint is PRE/104.
    alias("TEF", "198", "TEF", "145"),
    alias("PRE", "104", "TEF", "145"),
    // Ignition Energy (WHT-86)
    alias("PFL", "124", "WHT", "86"),
];

const fn cost_f(n: u8) -> EnergyCost {
    EnergyCost::single(Element::Fighting, n, 0)
}

#[allow(clippy::too_many_lines)]
pub fn author_card(entry: &StandardCardEntry) -> Option<Result<CardDraft, BuildError>> {
    use Element::{Colorless, Fighting, Lightning, Psychic};
    use RelSeat::{Actor, Opponent};

    let built: Result<Option<CardDraft>, BuildError> = (|| {
        Ok(Some(match (entry.canonical_set, entry.canonical_number) {
            // --- Pokemon ---
            ("DLR", "88") => CardDraft {
                weakness: Some(Lightning),
                resistance: Some(Fighting),
                retreat: 0,
                hand_bench_condition: Some(Condition::HasBoardMatching {
                    seat: Actor,
                    filter: BoardFilter::HasTraitAndElement(TRAIT_MEGA, Colorless),
                }),
                attacks: vec![attack(cost_c(2), 150, |b| {
                    b.deal_active_damage(150);
                    b.when(Condition::DeckNonEmpty(Actor), |b| {
                        let skip = b.declare_label();
                        let search = b.declare_label();
                        let done = b.declare_label();
                        b.choose_mode_to(&[skip, search])
                            .bind_label(skip)
                            .jump_to(done)
                            .bind_label(search);
                        pick(
                            b,
                            PickZone::Deck,
                            CardFilter::Any,
                            1,
                            2,
                            PickDest::ActorHand,
                            false,
                        );
                        b.shuffle_deck(Actor).bind_label(done);
                    });
                })?],
                ..CardDraft::default()
            },
            ("TWM", "141") => CardDraft {
                weakness: Some(Fighting),
                retreat: 3,
                passive: PassiveEffect::AttackCostColorlessReductionPerOppPrizeTaken,
                attacks: vec![attack(cost_c(5), 240, |b| {
                    b.deal_active_damage(240)
                        .apply_host_lock(HostLockKind::CantAttack, UNTIL_END_OF_NEXT_OWN_TURN);
                })?],
                ..CardDraft::default()
            },
            ("MEG", "104") => CardDraft {
                weakness: Some(Fighting),
                retreat: 3,
                ability: Some(ability(Some(RUN_ERRAND_GROUP_BIT), false, |b| {
                    b.preconditions([Condition::HostIsActive, Condition::DeckNonEmpty(Actor)])
                        .draw(Actor, 2);
                })?),
                attacks: vec![attack(cost_c(3), 200, |b| {
                    b.flip_coins_until_tails().deal_scaled_damage(
                        200,
                        50,
                        DamageScale::LastCount,
                        false,
                    );
                })?],
                ..CardDraft::default()
            },
            ("PRE", "50") => CardDraft {
                weakness: Some(Psychic),
                retreat: 1,
                attacks: vec![attack(cost_f(1), 10, |b| {
                    b.coin_flip(
                        |b| {
                            b.deal_active_damage(30);
                        },
                        |b| {
                            b.deal_active_damage(10);
                        },
                    );
                })?],
                ..CardDraft::default()
            },
            ("MEG", "72") => CardDraft {
                weakness: Some(Psychic),
                retreat: 2,
                attacks: vec![plain_attack(cost_f(1), 10)?, plain_attack(cost_f(2), 30)?],
                ..CardDraft::default()
            },
            ("MEG", "73") => CardDraft {
                weakness: Some(Psychic),
                retreat: 3,
                evolves_from: Some("Makuhita"),
                trigger: Some(trigger(TriggerKind::OnEvolveFromHand, true, None, |b| {
                    b.precondition(Condition::HasBenchCreature(Opponent))
                        .switch_active(Opponent);
                })?),
                attacks: vec![attack(cost_f(3), 210, |b| {
                    b.deal_active_damage(210).self_attack_damage(70);
                })?],
                ..CardDraft::default()
            },
            // --- Trainers ---
            ("TEF", "145") => CardDraft {
                trainer: Some(prog(|b| {
                    b.precondition(Condition::DeckNonEmpty(Actor));
                    pick(
                        b,
                        PickZone::Deck,
                        CardFilter::Any,
                        2,
                        2,
                        PickDest::ActorTopDeckOrdered,
                        false,
                    );
                })?),
                ..CardDraft::default()
            },
            ("SSP", "175") => CardDraft {
                trainer: Some(prog(|b| {
                    b.precondition(Condition::DeckNonEmpty(Actor))
                        .bottom_deck_pick_revealed(
                            7,
                            0,
                            1,
                            CardFilter::AnyCreature,
                            TopDeckRest::ShuffleIntoDeck,
                        );
                })?),
                ..CardDraft::default()
            },
            ("TWM", "163") => CardDraft {
                trainer: Some(prog(|b| {
                    b.preconditions([
                        Condition::HasHandDiscardable(3),
                        Condition::DeckNonEmpty(Actor),
                    ]);
                    pick(
                        b,
                        PickZone::Hand,
                        CardFilter::Any,
                        3,
                        3,
                        PickDest::ActorDiscard,
                        false,
                    );
                    for filter in [
                        CardFilter::Item,
                        CardFilter::Tool,
                        CardFilter::Supporter,
                        CardFilter::Stadium,
                    ] {
                        pick(
                            b,
                            PickZone::Deck,
                            filter,
                            0,
                            1,
                            PickDest::ActorHand,
                            true,
                        );
                    }
                    b.shuffle_deck(Actor);
                })?),
                ..CardDraft::default()
            },
            // --- Special Energy ---
            ("WHT", "86") => CardDraft {
                energy_provision: EnergyProvision::EvolutionTripleColorlessEndOfTurnDiscard,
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
    use crate::worlds_2026::{CompiledCardPool, card_def_id, render_card_text};
    use crate::{DecklistError, PrintingId, lookup_card, parse_and_validate_standard_deck, resolve_printing};
    use prizeline_core::{
        Action, BoardSlotView, CardDefId, FormatConfig, Instr, MatchSpec, MatchState, Phase,
        PlayerView, ProgramId, RngDomain, Seat, Stage, StepOutcome, Supertype, active_slot,
        bench_slot, keyed_bounded,
    };
    use prizeline_dsl::{render_program_text, verify_program};

    fn pool() -> CompiledCardPool {
        crate::compile_standard_card_pool().expect("standard pool compiles")
    }

    fn printing_id(set: &str, num: &str) -> CardDefId {
        let idx = resolve_printing(&PrintingId::new(set, num))
            .unwrap_or_else(|| panic!("unknown printing {set}/{num}"));
        CardDefId(idx as u16)
    }

    fn id(name: &str) -> CardDefId {
        card_def_id(name).unwrap_or_else(|| panic!("unknown card {name}"))
    }

    fn deck_ids(parts: &[(CardDefId, usize)]) -> Vec<CardDefId> {
        let mut out = Vec::new();
        for &(def_id, n) in parts {
            out.extend(std::iter::repeat_n(def_id, n));
        }
        assert_eq!(out.len(), 60, "scenario decks must be exactly 60 cards");
        out
    }

    fn spec_for_ids(p0: &[(CardDefId, usize)], p1: &[(CardDefId, usize)]) -> MatchSpec {
        let pool = pool();
        MatchSpec::with_programs(
            FormatConfig::STANDARD_2026_02,
            pool.card_defs,
            pool.programs,
            &deck_ids(p0),
            &deck_ids(p1),
        )
        .expect("scenario spec admitted")
    }

    #[test]
    fn every_shard_card_is_verified_compiles_renders_and_resolves_aliases() {
        let pool = pool();
        let names: Vec<&str> = crate::all_standard_cards()
            .iter()
            .filter(|c| !c.is_basic_energy() && c.canonical_name != "Switch")
            .map(|c| c.canonical_name)
            .collect();

        for entry in ENTRIES {
            let name = entry.canonical_name;
            assert_eq!(
                entry.provenance.status,
                CardVerificationStatus::Verified,
                "{name}: must be Verified"
            );
            assert!(
                author_card(entry).is_some_and(|d| d.is_ok()),
                "{name}: authored cleanly"
            );
            let printing = format!("{}/{}", entry.canonical_set, entry.canonical_number);
            assert!(
                entry.provenance.ruling.source.contains(&printing),
                "{name}: ruling_ref cites {printing}"
            );
            assert!(!entry.provenance.ruling.note.is_empty(), "{name}: note");

            let idx = printing_id(entry.canonical_set, entry.canonical_number).0 as usize;
            let def = &pool.card_defs[idx];
            assert_eq!(def.id, CardDefId(idx as u16));

            let mut pids: Vec<ProgramId> = def
                .attacks
                .iter()
                .flatten()
                .filter_map(|a| a.program)
                .collect();
            pids.extend(def.ability.and_then(|a| a.program));
            pids.extend(def.trainer_program);
            pids.extend(def.trigger.map(|t| t.program));
            for pid in pids {
                let prog = &pool.programs[pid.0 as usize];
                verify_program(prog).unwrap_or_else(|e| panic!("{name}: {e:?}"));
                assert!(!render_program_text(prog).trim().is_empty(), "{name}");
            }
            for atk in def.attacks.iter().flatten() {
                assert!(atk.program.is_some(), "{name}: attack is program-backed");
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

        for a in PRINTING_ALIASES {
            let target = lookup_card(&PrintingId::new(a.set, a.number))
                .unwrap_or_else(|| panic!("alias {} {} unresolved", a.set, a.number));
            assert_eq!(
                (target.canonical_set, target.canonical_number),
                (a.canonical_set, a.canonical_number)
            );
        }
    }

    type GoldenCreature = (
        &'static str,
        &'static str,
        &'static str,
        u16,
        Element,
        Stage,
        Option<&'static str>,
        Option<Element>,
        Option<Element>,
        u8,
        u8,
        bool,
        u32,
    );

    #[test]
    fn printed_stats_and_effect_shapes_match_golden_table() {
        use Element::*;
        let golden: &[GoldenCreature] = &[
            (
                "Talonflame ex",
                "DLR",
                "88",
                280,
                Colorless,
                Stage::Stage2,
                None,
                Some(Lightning),
                Some(Fighting),
                0,
                2,
                true,
                0,
            ),
            (
                "Bloodmoon Ursaluna ex",
                "TWM",
                "141",
                260,
                Colorless,
                Stage::Basic,
                None,
                Some(Fighting),
                None,
                3,
                2,
                true,
                0,
            ),
            (
                "Mega Kangaskhan ex",
                "MEG",
                "104",
                300,
                Colorless,
                Stage::Basic,
                None,
                Some(Fighting),
                None,
                3,
                3,
                true,
                TRAIT_MEGA,
            ),
            (
                "Riolu",
                "PRE",
                "50",
                70,
                Fighting,
                Stage::Basic,
                None,
                Some(Psychic),
                None,
                1,
                1,
                false,
                0,
            ),
            (
                "Makuhita",
                "MEG",
                "72",
                80,
                Fighting,
                Stage::Basic,
                None,
                Some(Psychic),
                None,
                2,
                1,
                false,
                0,
            ),
            (
                "Hariyama",
                "MEG",
                "73",
                150,
                Fighting,
                Stage::Stage1,
                Some("Makuhita"),
                Some(Psychic),
                None,
                3,
                1,
                false,
                0,
            ),
        ];

        let pool = pool();
        let def_of = |set: &str, num: &str| pool.card_defs[printing_id(set, num).0 as usize];
        let prog_of = |pid: Option<ProgramId>| &pool.programs[pid.unwrap().0 as usize];

        for &(name, set, num, hp, elem, stage, evo, weak, resist, retreat, prizes, rule_box, traits) in
            golden
        {
            let d = def_of(set, num);
            assert_eq!(d.supertype, Supertype::Creature, "{name}");
            assert_eq!(d.hp, hp, "{name} hp");
            assert_eq!(d.element, elem, "{name} element");
            assert_eq!(d.stage, Some(stage), "{name} stage");
            assert_eq!(
                d.evolves_from_species,
                evo.map(|e| pool.card_defs[id(e).0 as usize].species_id),
                "{name} evolves_from"
            );
            assert_eq!(d.weakness, weak, "{name} weakness");
            assert_eq!(d.resistance, resist, "{name} resistance");
            assert_eq!(d.retreat_cost, retreat, "{name} retreat");
            assert_eq!(d.prize_value, prizes, "{name} prizes");
            assert_eq!(d.has_rule_box, rule_box, "{name} rule_box");
            assert_eq!(d.trait_mask, traits, "{name} trait_mask");
            assert!(!d.is_ace_spec && !d.is_tera, "{name}");
        }

        // Distinct Riolu printings share species_id so Mega Lucario ex evolves from both.
        let riolu_meg = def_of("MEG", "76");
        let riolu_pre = def_of("PRE", "50");
        let lucario = def_of("MEG", "77");
        assert_ne!(riolu_meg.id, riolu_pre.id);
        assert_eq!(riolu_meg.species_id, riolu_pre.species_id);
        assert_eq!(lucario.evolves_from_species, Some(riolu_pre.species_id));

        // Talonflame ex hand_bench_condition.
        let talon = def_of("DLR", "88");
        assert_eq!(
            talon.hand_bench_condition,
            Some(Condition::HasBoardMatching {
                seat: RelSeat::Actor,
                filter: BoardFilter::HasTraitAndElement(TRAIT_MEGA, Colorless),
            })
        );
        assert_eq!(talon.attacks[0].unwrap().cost, cost_c(2));

        // Bloodmoon Ursaluna ex passive + lock.
        let ursa = def_of("TWM", "141");
        assert_eq!(
            ursa.passive,
            PassiveEffect::AttackCostColorlessReductionPerOppPrizeTaken
        );
        assert_eq!(ursa.attacks[0].unwrap().cost, cost_c(5));
        assert_eq!(
            prog_of(ursa.attacks[0].unwrap().program).instrs,
            vec![
                Instr::DealActiveDamage { base: 240 },
                Instr::ApplyHostLock {
                    kind: HostLockKind::CantAttack,
                    turns_ahead: UNTIL_END_OF_NEXT_OWN_TURN,
                },
                Instr::Halt,
            ]
        );

        // Mega Kangaskhan ex ability bit in {4, 5} + Rapid-Fire Combo.
        let kanga = def_of("MEG", "104");
        let run_errand = kanga.ability.unwrap();
        assert_eq!(run_errand.named_group_bit, Some(RUN_ERRAND_GROUP_BIT));
        assert!((4..=5).contains(&RUN_ERRAND_GROUP_BIT));
        assert_eq!(
            prog_of(run_errand.program).preconditions,
            vec![
                Condition::HostIsActive,
                Condition::DeckNonEmpty(RelSeat::Actor)
            ]
        );
        assert_eq!(kanga.attacks[0].unwrap().cost, cost_c(3));
        assert_eq!(
            prog_of(kanga.attacks[0].unwrap().program).instrs,
            vec![
                Instr::FlipCoinsUntilTails,
                Instr::DealScaledDamage {
                    base: 200,
                    per_unit: 50,
                    scale: DamageScale::LastCount,
                    ignore_defender_effects: false,
                },
                Instr::Halt,
            ]
        );

        // Ignition Energy provision.
        let ignition = def_of("WHT", "86");
        assert_eq!(ignition.supertype, Supertype::Energy);
        assert_eq!(
            ignition.energy_provision,
            EnergyProvision::EvolutionTripleColorlessEndOfTurnDiscard
        );
        assert_eq!((ignition.energy_provides, ignition.energy_amount), (Colorless, 1));

        // Ciphermaniac's Codebreaking: no separate ShuffleDeck after ActorTopDeckOrdered.
        let cipher = def_of("TEF", "145");
        assert_eq!(
            prog_of(cipher.trainer_program).instrs,
            vec![
                Instr::PickFromZone {
                    zone_owner: RelSeat::Actor,
                    src: PickZone::Deck,
                    filter: CardFilter::Any,
                    min: 2,
                    max: 2,
                    distinct_elements: false,
                    dest: PickDest::ActorTopDeckOrdered,
                    reveal_public: false,
                },
                Instr::Halt,
            ]
        );

        // Dusk Ball.
        let dusk = def_of("SSP", "175");
        assert_eq!(
            prog_of(dusk.trainer_program).instrs,
            vec![
                Instr::BottomDeckPick {
                    look: 7,
                    min: 0,
                    max: 1,
                    filter: CardFilter::AnyCreature,
                    rest_dest: TopDeckRest::ShuffleIntoDeck,
                    reveal_public: true,
                },
                Instr::Halt,
            ]
        );

        // Secret Box ACE SPEC.
        let sbox = def_of("TWM", "163");
        assert!(sbox.is_ace_spec);
        assert_eq!(
            prog_of(sbox.trainer_program).preconditions,
            vec![
                Condition::HasHandDiscardable(3),
                Condition::DeckNonEmpty(RelSeat::Actor),
            ]
        );

        // Hariyama trigger + Wild Press.
        let hari = def_of("MEG", "73");
        let trig = hari.trigger.unwrap();
        assert_eq!(
            (trig.kind, trig.optional, trig.named_group_bit),
            (TriggerKind::OnEvolveFromHand, true, None)
        );
        assert_eq!(hari.attacks[0].unwrap().cost, cost_f(3));
        assert_eq!(
            prog_of(hari.attacks[0].unwrap().program).instrs,
            vec![
                Instr::DealActiveDamage { base: 210 },
                Instr::SelfAttackDamage { damage: 70 },
                Instr::Halt,
            ]
        );
    }

    // -----------------------------------------------------------------------
    // Engine-driven gameplay scenarios (public action API only)
    // -----------------------------------------------------------------------

    struct Driver<'a> {
        spec: &'a MatchSpec,
        st: MatchState,
        out: StepOutcome,
        steps: usize,
    }

    impl<'a> Driver<'a> {
        fn new(spec: &'a MatchSpec, seed: u64) -> Self {
            let mut st = MatchState::new_initial(spec, seed, 0, Seat::P0);
            st.advance(spec);
            let (_, out) = st.sample_chance(spec).expect("opening deal");
            let mut d = Self {
                spec,
                st,
                out,
                steps: 0,
            };
            d.settle();
            d
        }

        fn settle(&mut self) {
            while let StepOutcome::Chance { .. } = self.out {
                self.out = self.st.sample_chance(self.spec).expect("chance").1;
            }
        }

        fn running(&self) -> bool {
            !matches!(self.out, StepOutcome::Terminal { .. }) && self.steps < 6_000
        }

        fn legal(&self) -> Vec<Action> {
            self.st.legal_actions(self.spec).as_slice().to_vec()
        }

        fn view(&self, seat: Seat) -> PlayerView {
            self.st.player_view(self.spec, seat)
        }

        fn in_main(&self, seat: Seat) -> bool {
            self.running() && self.st.phase() == Phase::Main && self.st.active_seat() == seat
        }

        fn act(&mut self, a: Action) {
            self.out = self
                .st
                .apply_action(self.spec, a)
                .expect("scripted action must be legal");
            self.steps += 1;
            self.st.verify_invariants().expect("invariants");
            self.settle();
        }

        fn active(&self, seat: Seat) -> Option<BoardSlotView> {
            self.view(seat).board[active_slot(seat)].clone()
        }

        fn bench(&self, seat: Seat, idx: usize) -> Option<BoardSlotView> {
            self.view(seat).board[bench_slot(seat, idx)].clone()
        }

        fn hand_has(&self, seat: Seat, def: CardDefId) -> bool {
            self.view(seat).own_hand.contains(&def)
        }

        fn pass_to_main(&mut self, seat: Seat) {
            while self.running() && !self.in_main(seat) {
                let legal = self.legal();
                self.act(prompt_or_end(&legal));
            }
        }

        fn resolve_prompts(&mut self) {
            while self.running() && self.st.phase() != Phase::Main {
                let legal = self.legal();
                self.act(prompt_or_end(&legal));
            }
        }
    }

    fn prompt_or_end(legal: &[Action]) -> Action {
        legal
            .iter()
            .copied()
            .find(|a| *a == Action::EndTurn)
            .unwrap_or(legal[0])
    }

    #[test]
    fn talonflame_ex_benches_only_with_colorless_mega_and_ignition_powers_talon_hunt() {
        let kanga = printing_id("MEG", "104");
        let talon = printing_id("DLR", "88");
        let ignition = printing_id("WHT", "86");
        let switch = id("Switch");
        let piplup = id("Piplup");
        let metal = id("Metal Energy");

        // Control: without a Colorless Mega ex in play, Talonflame ex cannot be benched.
        let no_mega_spec = spec_for_ids(
            &[(piplup, 20), (talon, 20), (metal, 20)],
            &[(piplup, 40), (metal, 20)],
        );
        let mut checked_blocked = 0;
        for seed in 0u64..12 {
            let mut d = Driver::new(&no_mega_spec, seed);
            d.pass_to_main(Seat::P0);
            if d.in_main(Seat::P0) && d.hand_has(Seat::P0, talon) {
                assert!(
                    !d.legal().contains(&Action::PlayBasicToBench { def_id: talon }),
                    "seed {seed}: Talonflame ex benched without Colorless Mega ex"
                );
                checked_blocked += 1;
            }
        }
        assert!(checked_blocked >= 5);

        // Ignition Energy on a Basic (Mega Kangaskhan ex) provides only 1 [C] (cannot pay [C][C][C])
        // and is still discarded at the end of its owner's turn.
        let basic_ign_spec = spec_for_ids(
            &[(kanga, 20), (ignition, 40)],
            &[(kanga, 40), (metal, 20)],
        );
        let mut basic_ign_checked = 0;
        for seed in 0u64..12 {
            let mut d = Driver::new(&basic_ign_spec, seed);
            d.pass_to_main(Seat::P0);
            if !d.in_main(Seat::P0) {
                continue;
            }
            // Wait until P0's turn >= 3 so attacking would be legal if energy sufficed.
            while d.running() && (d.st.turn() < 3 || !d.in_main(Seat::P0)) {
                let legal = d.legal();
                d.act(prompt_or_end(&legal));
            }
            if !d.in_main(Seat::P0) {
                continue;
            }
            let attach_ign = Action::AttachEnergy {
                def_id: ignition,
                slot: active_slot(Seat::P0) as u8,
            };
            if d.legal().contains(&attach_ign) {
                d.act(attach_ign);
                assert!(
                    !d.legal().contains(&Action::Attack { attack_idx: 0 }),
                    "seed {seed}: 1 Ignition Energy on Basic must provide only 1 [C], not 3 [C]"
                );
                d.act(Action::EndTurn);
                assert!(
                    !d.active(Seat::P0).unwrap().attached_energy.contains(&ignition),
                    "seed {seed}: Ignition Energy on Basic must discard at end of turn"
                );
                basic_ign_checked += 1;
            }
        }
        assert!(basic_ign_checked >= 5);

        // With Mega Kangaskhan ex in play: bench Talonflame ex from hand, switch it Active,
        // attach 1 Ignition Energy (3 Colorless on Stage 2), attack with Talon Hunt for 150
        // (alternating decline-search on even seeds and search-2 on odd seeds), then verify
        // Ignition Energy is discarded at end of turn!
        let spec = spec_for_ids(
            &[
                (kanga, 14),
                (talon, 14),
                (ignition, 16),
                (switch, 16),
            ],
            &[(kanga, 40), (metal, 20)],
        );
        let mut hunted_search = 0;
        let mut hunted_decline = 0;
        let mut ignition_discarded = 0;
        for seed in 0u64..40 {
            let decline_search = seed % 2 == 0;
            let mut d = Driver::new(&spec, seed);
            while d.running() && d.steps < 800 {
                if !d.in_main(Seat::P0) {
                    let legal = d.legal();
                    d.act(prompt_or_end(&legal));
                    continue;
                }
                let legal = d.legal();
                // 1. Bench Talonflame ex via Excited Dive.
                let bench_talon = Action::PlayBasicToBench { def_id: talon };
                if d.bench(Seat::P0, 0).is_none() && legal.contains(&bench_talon) {
                    d.act(bench_talon);
                    assert_eq!(d.bench(Seat::P0, 0).unwrap().root_def, Some(talon));
                    continue;
                }
                // 2. Switch Talonflame ex into Active.
                if d.active(Seat::P0).is_some_and(|a| a.root_def != Some(talon))
                    && d.bench(Seat::P0, 0).is_some_and(|b| b.root_def == Some(talon))
                    && legal.contains(&Action::PlayTrainer { def_id: switch })
                {
                    d.act(Action::PlayTrainer { def_id: switch });
                    let slot = bench_slot(Seat::P0, 0) as u8;
                    if d.legal().contains(&Action::ChooseSlot { slot }) {
                        d.act(Action::ChooseSlot { slot });
                    }
                    d.resolve_prompts();
                    continue;
                }
                // 3. Attach 1 Ignition Energy to Active Talonflame ex (pays [C][C] via 3x [C]).
                let attach_ign = Action::AttachEnergy {
                    def_id: ignition,
                    slot: active_slot(Seat::P0) as u8,
                };
                if d.active(Seat::P0)
                    .is_some_and(|a| a.root_def == Some(talon) && a.attached_energy.is_empty())
                    && legal.contains(&attach_ign)
                {
                    d.act(attach_ign);
                    continue;
                }
                // 4. Attack with Talon Hunt.
                if d.active(Seat::P0)
                    .is_some_and(|a| a.root_def == Some(talon) && a.attached_energy.contains(&ignition))
                    && legal.contains(&Action::Attack { attack_idx: 0 })
                {
                    let opp_before = d.active(Seat::P1).unwrap();
                    let hand_before = d.view(Seat::P0).own_hand.len();
                    let deck_before = d.view(Seat::P0).own_deck_len;
                    d.act(Action::Attack { attack_idx: 0 });
                    if d.st.phase() == Phase::AwaitPrompt {
                        if decline_search && d.legal().contains(&Action::ChooseCount { count: 0 }) {
                            d.act(Action::ChooseCount { count: 0 });
                        } else if d.legal().contains(&Action::ChooseCount { count: 1 }) {
                            d.act(Action::ChooseCount { count: 1 });
                            assert!(
                                !d.legal().contains(&Action::Done),
                                "seed {seed}: accepted unrestricted Talon Hunt search must take at least 1 card"
                            );
                            for _ in 0..2 {
                                if let Some(pick_act) = d
                                    .legal()
                                    .into_iter()
                                    .find(|a| matches!(a, Action::ChooseCardDef { .. }))
                                {
                                    d.act(pick_act);
                                }
                            }
                            if d.st.phase() == Phase::AwaitPrompt
                                && d.legal().contains(&Action::Done)
                            {
                                d.act(Action::Done);
                            }
                        }
                    }
                    d.resolve_prompts();
                    if let Some(opp_after) =
                        d.active(Seat::P1).filter(|a| a.incarnation == opp_before.incarnation)
                    {
                        assert_eq!(opp_after.damage - opp_before.damage, 150);
                    }
                    if decline_search {
                        assert_eq!(d.view(Seat::P0).own_hand.len(), hand_before);
                        hunted_decline += 1;
                    } else if deck_before >= 2 {
                        assert_eq!(d.view(Seat::P0).own_hand.len(), hand_before + 2);
                        hunted_search += 1;
                    }
                    // Ignition Energy must have been discarded at end of P0's turn.
                    if let Some(talon_after) = d.active(Seat::P0).filter(|a| a.root_def == Some(talon)) {
                        assert!(
                            !talon_after.attached_energy.contains(&ignition),
                            "seed {seed}: Ignition Energy must be discarded at end of turn"
                        );
                        ignition_discarded += 1;
                    }
                    break;
                }
                d.act(Action::EndTurn);
            }
        }
        assert!(
            hunted_search >= 5 && hunted_decline >= 5 && ignition_discarded >= 10,
            "search={hunted_search} decline={hunted_decline} discarded={ignition_discarded}"
        );
    }

    #[test]
    fn mega_kangaskhan_ex_run_errand_requires_active_group_once_and_rapid_fire_scales() {
        let kanga = printing_id("MEG", "104");
        let piplup = id("Piplup");
        let metal = id("Metal Energy");
        let switch = id("Switch");
        let spec = spec_for_ids(
            &[(kanga, 16), (piplup, 12), (switch, 12), (metal, 20)],
            &[(kanga, 40), (metal, 20)],
        );
        let mut drew_active = 0;
        let mut blocked_bench = 0;
        let mut blocked_second_copy = 0;
        let mut scaled_hits = 0;

        for seed in 0u64..24 {
            let mut d = Driver::new(&spec, seed);
            let mut used_this_turn = None;
            while d.running() && d.steps < 1200 {
                if !d.in_main(Seat::P0) {
                    let legal = d.legal();
                    d.act(prompt_or_end(&legal));
                    continue;
                }
                let legal = d.legal();
                // Check Benched Kangaskhan ex cannot use Run Errand.
                for b in 0..5 {
                    let s = bench_slot(Seat::P0, b);
                    if d.bench(Seat::P0, b).is_some_and(|sl| sl.root_def == Some(kanga)) {
                        assert!(
                            !legal.contains(&Action::UseAbility { slot: s as u8 }),
                            "seed {seed}: Run Errand offered on Bench"
                        );
                        blocked_bench += 1;
                    }
                }
                // Put a second Kangaskhan ex on Bench when available.
                if d.bench(Seat::P0, 0).is_none()
                    && legal.contains(&Action::PlayBasicToBench { def_id: kanga })
                {
                    d.act(Action::PlayBasicToBench { def_id: kanga });
                    continue;
                }
                let act_slot = active_slot(Seat::P0) as u8;
                // Use Run Errand if Active is Kangaskhan ex.
                if legal.contains(&Action::UseAbility { slot: act_slot }) {
                    let before = d.view(Seat::P0).own_hand.len();
                    d.act(Action::UseAbility { slot: act_slot });
                    let after = d.view(Seat::P0).own_hand.len();
                    assert!(after - before <= 2 && after > before);
                    drew_active += 1;
                    used_this_turn = Some(d.st.turn());
                    // Switch to second Kangaskhan ex on same turn and confirm group bit blocks reuse.
                    if d.bench(Seat::P0, 0).is_some_and(|b| b.root_def == Some(kanga))
                        && d.legal().contains(&Action::PlayTrainer { def_id: switch })
                    {
                        d.act(Action::PlayTrainer { def_id: switch });
                        let slot = bench_slot(Seat::P0, 0) as u8;
                        if d.legal().contains(&Action::ChooseSlot { slot }) {
                            d.act(Action::ChooseSlot { slot });
                        }
                        d.resolve_prompts();
                        if d.in_main(Seat::P0) {
                            assert!(
                                !d.legal().contains(&Action::UseAbility { slot: act_slot }),
                                "seed {seed}: Run Errand group bit allowed second copy this turn"
                            );
                            blocked_second_copy += 1;
                        }
                    }
                    continue;
                }
                if used_this_turn == Some(d.st.turn())
                    && d.active(Seat::P0).is_some_and(|a| a.root_def == Some(kanga))
                {
                    assert!(!legal.contains(&Action::UseAbility { slot: act_slot }));
                }
                // Attach energy and attack with Rapid-Fire Combo.
                let attach = Action::AttachEnergy {
                    def_id: metal,
                    slot: act_slot,
                };
                if d.active(Seat::P0).is_some_and(|a| a.root_def == Some(kanga))
                    && legal.contains(&attach)
                {
                    d.act(attach);
                    continue;
                }
                if d.active(Seat::P0).is_some_and(|a| a.root_def == Some(kanga))
                    && legal.contains(&Action::Attack { attack_idx: 0 })
                {
                    let opp_before = d.active(Seat::P1).unwrap();
                    d.act(Action::Attack { attack_idx: 0 });
                    d.resolve_prompts();
                    if let Some(opp_after) =
                        d.active(Seat::P1).filter(|a| a.incarnation == opp_before.incarnation)
                    {
                        let dealt = opp_after.damage - opp_before.damage;
                        assert!(
                            dealt >= 200 && (dealt - 200).is_multiple_of(50),
                            "dealt={dealt}"
                        );
                    }
                    scaled_hits += 1;
                    continue;
                }
                d.act(Action::EndTurn);
            }
        }
        assert!(drew_active >= 5 && blocked_bench >= 5 && blocked_second_copy >= 3 && scaled_hits >= 5);
    }

    #[test]
    fn bloodmoon_ursaluna_ex_reduces_cost_per_opp_prize_and_locks_next_turn() {
        let ursa = printing_id("TWM", "141");
        let budew = id("Budew");
        let piplup = id("Piplup");
        let metal = id("Metal Energy");
        let fighting = id("Fighting Energy");
        let riolu = printing_id("MEG", "76");

        // P1 knocks out P0's Budew (30 HP) with Riolu ([F] 30) to take prizes, then P0 promotes
        // Bloodmoon Ursaluna ex and attacks with reduced cost and checks CantAttack next turn.
        let spec = spec_for_ids(
            &[(budew, 12), (ursa, 16), (metal, 32)],
            &[(riolu, 20), (piplup, 12), (fighting, 28)],
        );
        let mut reduced_attacks = 0;
        let mut next_turn_locks = 0;

        for seed in 0u64..40 {
            let mut d = Driver::new(&spec, seed);
            let mut locked_inc = None;
            while d.running() && d.steps < 1500 {
                let seat = d.st.active_seat();
                if d.st.phase() != Phase::Main || d.st.chooser() != seat {
                    let legal = d.legal();
                    // When P0 promotes after a KO, promote Ursaluna ex if on bench.
                    if d.st.chooser() == Seat::P0
                        && let Some(slot) = (0..5).find(|&b| {
                            d.bench(Seat::P0, b).is_some_and(|sl| sl.root_def == Some(ursa))
                        })
                    {
                        let act = Action::ChooseSlot {
                            slot: bench_slot(Seat::P0, slot) as u8,
                        };
                        if legal.contains(&act) {
                            d.act(act);
                            continue;
                        }
                    }
                    d.act(prompt_or_end(&legal));
                    continue;
                }
                let legal = d.legal();
                if seat == Seat::P1 {
                    let attach = Action::AttachEnergy {
                        def_id: fighting,
                        slot: active_slot(Seat::P1) as u8,
                    };
                    if legal.contains(&attach) {
                        d.act(attach);
                    } else if legal.contains(&Action::Attack { attack_idx: 0 }) {
                        d.act(Action::Attack { attack_idx: 0 });
                    } else {
                        d.act(Action::EndTurn);
                    }
                    continue;
                }

                // Seat P0.
                let me = d.active(Seat::P0).expect("active");
                let opp_prizes_taken = usize::from(6 - d.view(Seat::P1).own_prizes_len);
                if let Some(inc) = locked_inc.take()
                    && me.incarnation == Some(inc)
                    && me.root_def == Some(ursa)
                    && me.attached_energy.len() + opp_prizes_taken >= 5
                {
                    assert!(
                        !legal.contains(&Action::Attack { attack_idx: 0 }),
                        "seed {seed}: Blood Moon reused on locked turn"
                    );
                    next_turn_locks += 1;
                }
                if legal.contains(&Action::PlayBasicToBench { def_id: ursa })
                    && !(0..5).any(|b| d.bench(Seat::P0, b).is_some_and(|sl| sl.root_def == Some(ursa)))
                {
                    d.act(Action::PlayBasicToBench { def_id: ursa });
                    continue;
                }
                let attach = Action::AttachEnergy {
                    def_id: metal,
                    slot: active_slot(Seat::P0) as u8,
                };
                if me.root_def == Some(ursa)
                    && me.attached_energy.len() + opp_prizes_taken < 5
                    && legal.contains(&attach)
                {
                    d.act(attach);
                    continue;
                }
                if me.root_def == Some(ursa)
                    && opp_prizes_taken > 0
                    && me.attached_energy.len() < 5
                    && legal.contains(&Action::Attack { attack_idx: 0 })
                {
                    d.act(Action::Attack { attack_idx: 0 });
                    d.resolve_prompts();
                    reduced_attacks += 1;
                    locked_inc = me.incarnation;
                    continue;
                }
                d.act(Action::EndTurn);
            }
        }
        assert!(
            reduced_attacks >= 3 && next_turn_locks >= 3,
            "reduced={reduced_attacks} locks={next_turn_locks}"
        );
    }

    #[test]
    fn ciphermaniac_stacks_top_two_in_pick_order_and_dusk_ball_picks_creatures_only() {
        let cipher = printing_id("TEF", "145");
        let dusk = printing_id("SSP", "175");
        let piplup = id("Piplup");
        let switch = id("Switch");
        let metal = id("Metal Energy");

        let spec = spec_for_ids(
            &[
                (piplup, 12),
                (cipher, 16),
                (dusk, 16),
                (switch, 8),
                (metal, 8),
            ],
            &[(piplup, 40), (metal, 20)],
        );

        let mut cipher_verified = 0;
        let mut dusk_verified = 0;

        for seed in 0u64..20 {
            let mut d = Driver::new(&spec, seed);
            // Advance to P0's turn >= 3 so Supporter is legal.
            while d.running() && (d.st.turn() < 3 || !d.in_main(Seat::P0)) {
                let legal = d.legal();
                d.act(prompt_or_end(&legal));
            }
            if !d.in_main(Seat::P0) {
                continue;
            }
            // Play Dusk Ball if in hand: every offered card must be a Creature (Piplup).
            if d.legal().contains(&Action::PlayTrainer { def_id: dusk }) {
                d.act(Action::PlayTrainer { def_id: dusk });
                let offered: Vec<CardDefId> = d
                    .legal()
                    .into_iter()
                    .filter_map(|a| match a {
                        Action::ChooseCardDef { def_id } => Some(def_id),
                        _ => None,
                    })
                    .collect();
                assert!(offered.iter().all(|&c| c == piplup), "seed {seed}: {offered:?}");
                if let Some(&first) = offered.first() {
                    let hand_before = d.view(Seat::P0).own_hand.len();
                    d.act(Action::ChooseCardDef { def_id: first });
                    d.resolve_prompts();
                    assert_eq!(d.view(Seat::P0).own_hand.len(), hand_before + 1);
                    assert!(
                        d.view(Seat::P1).opp_revealed_hand.contains(&first),
                        "seed {seed}: Dusk Ball must publicly reveal the chosen creature"
                    );
                    dusk_verified += 1;
                } else {
                    d.act(Action::Done);
                    d.resolve_prompts();
                }
            }
            // Play Ciphermaniac's Codebreaking: mandatory 2 picks, placed on top in order.
            if d.in_main(Seat::P0) && d.legal().contains(&Action::PlayTrainer { def_id: cipher }) {
                d.act(Action::PlayTrainer { def_id: cipher });
                assert!(
                    !d.legal().contains(&Action::Done),
                    "seed {seed}: Ciphermaniac requires 2 cards when deck >= 2"
                );
                let choices: Vec<CardDefId> = d
                    .legal()
                    .into_iter()
                    .filter_map(|a| match a {
                        Action::ChooseCardDef { def_id } => Some(def_id),
                        _ => None,
                    })
                    .collect();
                if choices.len() >= 2 {
                    let first_pick = choices[0];
                    let second_pick = choices[1];
                    d.act(Action::ChooseCardDef { def_id: first_pick });
                    assert!(!d.legal().contains(&Action::Done), "must pick 2nd card");
                    d.act(Action::ChooseCardDef { def_id: second_pick });
                    d.resolve_prompts();
                    // Check noninterference right after stacking.
                    let perm = d.st.clone_with_permuted_hidden(&spec, Seat::P1, seed + 99);
                    assert_eq!(
                        d.st.player_view(&spec, Seat::P1),
                        perm.player_view(&spec, Seat::P1)
                    );
                    // End turn; on P0's next turn start draw, P0 must draw `first_pick`!
                    let count_before = d
                        .view(Seat::P0)
                        .own_hand
                        .iter()
                        .filter(|&&c| c == first_pick)
                        .count();
                    d.act(Action::EndTurn);
                    d.pass_to_main(Seat::P0);
                    if d.in_main(Seat::P0) {
                        let count_after = d
                            .view(Seat::P0)
                            .own_hand
                            .iter()
                            .filter(|&&c| c == first_pick)
                            .count();
                        assert_eq!(
                            count_after,
                            count_before + 1,
                            "seed {seed}: first-picked card must be drawn on top"
                        );
                        cipher_verified += 1;
                    }
                }
            }
        }
        assert!(
            cipher_verified >= 3 && dusk_verified >= 3,
            "cipher={cipher_verified} dusk={dusk_verified}"
        );
    }

    #[test]
    fn hariyama_evolves_gusts_opp_bench_and_wild_press_deals_210_and_70_recoil() {
        let maku = printing_id("MEG", "72");
        let hari = printing_id("MEG", "73");
        let fighting = id("Fighting Energy");
        let kanga = printing_id("MEG", "104");
        let piplup = id("Piplup");
        let metal = id("Metal Energy");

        let spec = spec_for_ids(
            &[(maku, 16), (hari, 16), (fighting, 28)],
            &[(kanga, 16), (piplup, 16), (metal, 28)],
        );
        let mut gusted = 0;
        let mut wild_pressed = 0;

        for seed in 0u64..30 {
            let mut d = Driver::new(&spec, seed);
            while d.running() && d.steps < 1200 {
                let seat = d.st.active_seat();
                if d.st.phase() != Phase::Main || d.st.chooser() != seat {
                    let legal = d.legal();
                    d.act(prompt_or_end(&legal));
                    continue;
                }
                let legal = d.legal();
                if seat == Seat::P1 {
                    // Populate bench so Hariyama has a gust target.
                    if d.bench(Seat::P1, 0).is_none()
                        && let Some(bench_act) = legal
                            .iter()
                            .copied()
                            .find(|a| matches!(a, Action::PlayBasicToBench { .. }))
                    {
                        d.act(bench_act);
                        continue;
                    }
                    d.act(Action::EndTurn);
                    continue;
                }

                // Seat P0: evolve Active Makuhita into Hariyama when opp has bench.
                let evo = Action::Evolve {
                    def_id: hari,
                    slot: active_slot(Seat::P0) as u8,
                };
                if d.bench(Seat::P1, 0).is_some() && legal.contains(&evo) {
                    let opp_act_before = d.active(Seat::P1).unwrap().incarnation;
                    let opp_bench_inc = d.bench(Seat::P1, 0).unwrap().incarnation;
                    d.act(evo);
                    // Accept optional Heave-Ho Catcher trigger (count = 1), then choose bench 0.
                    assert!(d.legal().contains(&Action::ChooseCount { count: 1 }));
                    d.act(Action::ChooseCount { count: 1 });
                    let gust_slot = bench_slot(Seat::P1, 0) as u8;
                    assert!(d.legal().contains(&Action::ChooseSlot { slot: gust_slot }));
                    d.act(Action::ChooseSlot { slot: gust_slot });
                    d.resolve_prompts();
                    assert_eq!(d.active(Seat::P1).unwrap().incarnation, opp_bench_inc);
                    assert_ne!(d.active(Seat::P1).unwrap().incarnation, opp_act_before);
                    gusted += 1;
                    continue;
                }

                let attach = Action::AttachEnergy {
                    def_id: fighting,
                    slot: active_slot(Seat::P0) as u8,
                };
                if legal.contains(&attach) {
                    d.act(attach);
                    continue;
                }
                if d.active(Seat::P0).is_some_and(|a| a.root_def == Some(hari))
                    && legal.contains(&Action::Attack { attack_idx: 0 })
                {
                    let me_before = d.active(Seat::P0).unwrap();
                    let opp_before = d.active(Seat::P1).unwrap();
                    d.act(Action::Attack { attack_idx: 0 });
                    d.resolve_prompts();
                    if let Some(me_after) =
                        d.active(Seat::P0).filter(|a| a.incarnation == me_before.incarnation)
                    {
                        assert_eq!(me_after.damage - me_before.damage, 70, "seed {seed}: 70 self-damage");
                    }
                    if let Some(opp_after) =
                        d.active(Seat::P1).filter(|a| a.incarnation == opp_before.incarnation)
                    {
                        // Mega Kangaskhan ex is weak to Fighting (210 * 2 = 420, instant KO);
                        // any surviving non-weak target would take 210.
                        assert_eq!(opp_after.damage - opp_before.damage, 210);
                    }
                    wild_pressed += 1;
                    break;
                }
                d.act(Action::EndTurn);
            }
        }
        assert!(gusted >= 5 && wild_pressed >= 5, "gusted={gusted} wild_pressed={wild_pressed}");
    }

    #[test]
    fn riolu_pre50_is_poffin_searchable_evolves_into_mega_lucario_and_flips_quick_attack() {
        let riolu_pre = printing_id("PRE", "50");
        let lucario = printing_id("MEG", "77");
        let poffin = id("Buddy-Buddy Poffin");
        let fighting = id("Fighting Energy");
        let kanga = printing_id("MEG", "104");
        let metal = id("Metal Energy");

        let spec = spec_for_ids(
            &[(riolu_pre, 14), (lucario, 12), (poffin, 12), (fighting, 22)],
            &[(kanga, 40), (metal, 20)],
        );
        let (mut poffined, mut evolved, mut heads, mut tails) = (0, 0, 0, 0);

        for seed in 0u64..30 {
            let mut d = Driver::new(&spec, seed);
            while d.running() && d.steps < 800 {
                if !d.in_main(Seat::P0) {
                    let legal = d.legal();
                    d.act(prompt_or_end(&legal));
                    continue;
                }
                let legal = d.legal();
                // 1. Buddy-Buddy Poffin finds 70 HP Riolu PRE-50.
                if poffined < 5 && legal.contains(&Action::PlayTrainer { def_id: poffin }) {
                    d.act(Action::PlayTrainer { def_id: poffin });
                    if d.legal().contains(&Action::ChooseCardDef { def_id: riolu_pre }) {
                        d.act(Action::ChooseCardDef { def_id: riolu_pre });
                        poffined += 1;
                    }
                    d.resolve_prompts();
                    continue;
                }
                // 2. Evolve benched Riolu PRE-50 into Mega Lucario ex.
                let evo_bench = Action::Evolve {
                    def_id: lucario,
                    slot: bench_slot(Seat::P0, 0) as u8,
                };
                if legal.contains(&evo_bench) {
                    d.act(evo_bench);
                    assert_eq!(d.bench(Seat::P0, 0).unwrap().root_def, Some(lucario));
                    evolved += 1;
                    continue;
                }
                // 3. Attack Mega Kangaskhan ex (Fighting weak: 10->20 tails, 30->60 heads) with Quick Attack.
                let attach = Action::AttachEnergy {
                    def_id: fighting,
                    slot: active_slot(Seat::P0) as u8,
                };
                if d.active(Seat::P0).is_some_and(|a| a.attached_energy.is_empty())
                    && legal.contains(&attach)
                {
                    d.act(attach);
                    continue;
                }
                if d.active(Seat::P0).is_some_and(|a| a.root_def == Some(riolu_pre))
                    && legal.contains(&Action::Attack { attack_idx: 0 })
                {
                    let opp_before = d.active(Seat::P1).unwrap();
                    d.act(Action::Attack { attack_idx: 0 });
                    d.resolve_prompts();
                    if let Some(opp_after) =
                        d.active(Seat::P1).filter(|a| a.incarnation == opp_before.incarnation)
                    {
                        match opp_after.damage - opp_before.damage {
                            60 => heads += 1,
                            20 => tails += 1,
                            other => panic!("unexpected Quick Attack damage vs Fighting-weak: {other}"),
                        }
                    }
                    continue;
                }
                d.act(Action::EndTurn);
            }
        }
        assert!(
            poffined >= 5 && evolved >= 5 && heads >= 3 && tails >= 3,
            "poffined={poffined} evolved={evolved} heads={heads} tails={tails}"
        );
    }

    #[test]
    fn secret_box_discards_3_and_fetches_item_tool_supporter_stadium() {
        let sbox = printing_id("TWM", "163");
        let switch = id("Switch");
        let balloon = id("Air Balloon");
        let cipher = printing_id("TEF", "145");
        let mountain = id("Gravity Mountain");
        let piplup = id("Piplup");
        let metal = id("Metal Energy");

        let spec = spec_for_ids(
            &[
                (piplup, 12),
                (sbox, 12),
                (switch, 8),
                (balloon, 8),
                (cipher, 8),
                (mountain, 6),
                (metal, 6),
            ],
            &[(piplup, 40), (metal, 20)],
        );
        let mut fetched_all_four = 0;

        for seed in 0u64..20 {
            let mut d = Driver::new(&spec, seed);
            d.pass_to_main(Seat::P0);
            if !d.in_main(Seat::P0) || !d.legal().contains(&Action::PlayTrainer { def_id: sbox }) {
                continue;
            }
            let discard_before = d.view(Seat::P0).own_discard.len();
            d.act(Action::PlayTrainer { def_id: sbox });
            // Discard 3 cards from hand.
            for _ in 0..3 {
                assert!(!d.legal().contains(&Action::Done), "must discard 3");
                let pick = d
                    .legal()
                    .into_iter()
                    .find(|a| matches!(a, Action::ChooseCardDef { .. }))
                    .expect("discard choice");
                d.act(pick);
            }
            // Wait: discard now holds Secret Box + 3 discarded hand cards.
            assert_eq!(d.view(Seat::P0).own_discard.len(), discard_before + 4);
            // Sequentially pick Item (Switch), Tool (Air Balloon), Supporter (Cipher), Stadium (Mountain).
            let mut picked = 0;
            for target in [switch, balloon, cipher, mountain] {
                let offered: Vec<CardDefId> = d
                    .legal()
                    .into_iter()
                    .filter_map(|a| match a {
                        Action::ChooseCardDef { def_id } => Some(def_id),
                        _ => None,
                    })
                    .collect();
                if offered.contains(&target) {
                    d.act(Action::ChooseCardDef { def_id: target });
                    picked += 1;
                } else {
                    d.act(Action::Done);
                }
            }
            d.resolve_prompts();
            if picked == 4 {
                fetched_all_four += 1;
            }
        }
        assert!(fetched_all_four >= 5, "fetched_all_four={fetched_all_four}");
    }

    #[test]
    fn shard_decklists_enforce_copy_and_ace_spec_rules_and_survive_random_play() {
        // 4-copy limit spans Riolu MEG 76 + Riolu PRE 50; Secret Box enforces 1 ACE SPEC.
        let five_riolu = "\
3 Riolu MEG 76
2 Riolu PRE 50
55 Basic {F} Energy MEE 14
";
        assert_eq!(
            parse_and_validate_standard_deck(five_riolu),
            Err(DecklistError::TooManyCopies {
                card_name: "Riolu".to_string(),
                count: 5,
            })
        );

        let two_aces = "\
4 Riolu PRE 50
1 Secret Box TWM 163
1 Unfair Stamp TWM 165
54 Basic {F} Energy MEE 14
";
        assert_eq!(
            parse_and_validate_standard_deck(two_aces),
            Err(DecklistError::TooManyAceSpecs { count: 2 })
        );

        let deck_a = "\
Pokémon: 14
4 Mega Kangaskhan ex MEG 164
3 Talonflame ex DLR 124
2 Bloodmoon Ursaluna ex PRE 168
2 Riolu PRE 50
2 Riolu MEG 76
1 Mega Lucario ex MEG 77
Trainer: 19
4 Ciphermaniac's Codebreaking PRE 104
4 Dusk Ball SSP 175
1 Secret Box TWM 163
4 Switch MEG 130
3 Air Balloon ASC 181
3 Gravity Mountain SSP 177
Energy: 27
4 Ignition Energy PFL 124
23 Basic {F} Energy SVE 14
";
        let deck_b = "\
Pokémon: 16
4 Makuhita MEP 68
4 Hariyama MEG 73
4 Bloodmoon Ursaluna ex SVP 177
4 Mega Kangaskhan ex MEP 25
Trainer: 14
4 Ciphermaniac's Codebreaking TEF 198
4 Dusk Ball SSP 175
4 Switch MEG 130
2 Boss's Orders MEG 114
Energy: 30
4 Ignition Energy WHT 86
26 Basic {F} Energy MEE 14
";
        let to_ids = |text: &str| {
            let deck = parse_and_validate_standard_deck(text).expect("deck validates");
            crate::worlds_2026::resolved_deck_def_ids(&deck)
        };
        let (p0, p1) = (to_ids(deck_a), to_ids(deck_b));
        let pool = pool();
        let spec = MatchSpec::with_programs(
            FormatConfig::STANDARD_2026_02,
            pool.card_defs,
            pool.programs,
            &p0,
            &p1,
        )
        .expect("shard 2B decks admitted");

        let (mut completed, mut checks) = (0, 0);
        for episode in 0u64..20 {
            let first = if episode % 2 == 0 { Seat::P0 } else { Seat::P1 };
            let mut st = MatchState::new_initial(&spec, 0x2B_025B, episode, first);
            let mut out = st.advance(&spec);
            let mut ctr = 0u64;
            for step in 0usize.. {
                assert!(step < 100_000, "episode {episode} step cap");
                st.verify_invariants()
                    .unwrap_or_else(|e| panic!("ep {episode} step {step}: {e:?}"));
                if step % 9 == 0 {
                    for viewer in [Seat::P0, Seat::P1] {
                        let perm = st.clone_with_permuted_hidden(
                            &spec,
                            viewer,
                            episode * 131 + step as u64,
                        );
                        assert_eq!(
                            st.player_view(&spec, viewer),
                            perm.player_view(&spec, viewer),
                            "noninterference ep {episode} step {step}"
                        );
                        checks += 1;
                    }
                }
                match out {
                    StepOutcome::Terminal { .. } => {
                        completed += 1;
                        break;
                    }
                    StepOutcome::Chance { .. } => out = st.sample_chance(&spec).expect("chance").1,
                    StepOutcome::Decision { .. } => {
                        let legal = st.legal_actions(&spec);
                        let i = keyed_bounded(
                            0x2B5E,
                            episode,
                            RngDomain::DrawChoice,
                            &mut ctr,
                            legal.len() as u64,
                        );
                        let a = legal.as_slice()[i as usize];
                        out = st.apply_action(&spec, a).expect("legal action");
                    }
                }
            }
        }
        assert_eq!(completed, 20);
        assert!(checks >= 100);
    }
}
