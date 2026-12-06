//! Stage 3: compiled engine definitions for all 42 canonical cards in the pinned
//! 2026 World Championships Masters Finals decklists.
//!
//! Every effect is independently authored as typed bytecode through
//! `prizeline_dsl::ProgramBuilder`, admitted through `ProgramRegistry` (static
//! verification + `ruling_ref` check), and rendered to card text purely from the
//! compiled IR. No printed card prose is stored anywhere in this module.
//!
//! `CardDefId(i)` always equals the index `i` of the card in
//! [`V01_WORLDS_2026_CARDS`], so resolved decklists map onto `MatchSpec` decks
//! without a lookup table.

use std::fmt;

use prizeline_core::{
    AbilityDef, AttackDef, AttackEffect, COND_CONFUSED, CardDef, CardDefId, CardFilter,
    CompiledProgram, Condition, EffectKind, Element, EnergyCost, EnergyKind, FormatConfig,
    MatchSpec, PassiveEffect, PickDest, PickZone, ProgramId, RelSeat, SimpleEffect, Stage,
    Supertype, TriggerDef, TriggerKind,
};
use prizeline_core::{BoardFilter, TrainerKind as TrainerDefKind};
use prizeline_dsl::{
    BuildError, CardSupertype, CreatureStage, ElementType, OpSaturationReport, ProgramBuilder,
    ProgramRegistry, VerifyError, render_program_text,
};

use crate::{
    DecklistError, ResolvedDeck, StandardCardEntry, V01_WORLDS_2026_CARDS,
    WORLDS_2026_CASSIRAGA_ALAKAZAM_DECKLIST, WORLDS_2026_HEDRICK_DRAGAPULT_DECKLIST,
    parse_and_validate_standard_deck,
};

/// Inert placeholder `SimpleEffect` stored on program-backed abilities. The engine
/// dispatches `AbilityDef::program` whenever it is `Some`, so this is never executed.
const PROGRAM_BACKED_ABILITY: SimpleEffect = SimpleEffect::Draw { count: 0 };

/// Failure while compiling the Worlds 2026 card pool or assembling its `MatchSpec`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Worlds2026Error {
    /// No authored effect definition exists for a registry entry.
    UnauthoredCard { card: &'static str },
    /// An evolution names a pre-evolution species that is not in the registry.
    UnknownEvolutionBase {
        card: &'static str,
        base: &'static str,
    },
    /// `ProgramBuilder` assembly or static verification failed.
    Build { card: &'static str, err: BuildError },
    /// `ProgramRegistry` admission (verification / ruling check) failed.
    Admission {
        card: &'static str,
        err: VerifyError,
    },
    /// A pinned decklist failed to parse or validate.
    Decklist(DecklistError),
    /// `MatchSpec::with_programs` rejected the assembled spec.
    MatchSpec(&'static str),
}

impl fmt::Display for Worlds2026Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnauthoredCard { card } => write!(f, "no authored definition for '{card}'"),
            Self::UnknownEvolutionBase { card, base } => {
                write!(f, "'{card}' evolves from unknown species '{base}'")
            }
            Self::Build { card, err } => write!(f, "'{card}': program build failed: {err}"),
            Self::Admission { card, err } => {
                write!(f, "'{card}': program admission failed: {err}")
            }
            Self::Decklist(err) => write!(f, "decklist error: {err}"),
            Self::MatchSpec(msg) => write!(f, "MatchSpec rejected: {msg}"),
        }
    }
}

impl std::error::Error for Worlds2026Error {}

/// Fully compiled, verified Worlds 2026 card pool.
#[derive(Debug, Clone)]
pub struct CompiledCardPool {
    /// Dense `CardDef`s; `card_defs[i].id == CardDefId(i)` mirrors `V01_WORLDS_2026_CARDS[i]`.
    pub card_defs: Vec<CardDef>,
    /// Verified bytecode programs referenced by `ProgramId`.
    pub programs: Vec<CompiledProgram>,
    /// Auto-rendered card text (from IR only), parallel to `card_defs`.
    pub card_text: Vec<String>,
    /// Opcode-saturation telemetry in registry admission order.
    pub op_saturation: OpSaturationReport,
}

/// Look up the dense `CardDefId` of a canonical card name.
pub fn card_def_id(canonical_name: &str) -> Option<CardDefId> {
    V01_WORLDS_2026_CARDS
        .iter()
        .position(|c| c.canonical_name == canonical_name)
        .map(|i| CardDefId(i as u16))
}

/// Expand a validated decklist into a flat 60-entry `CardDefId` deck (list order).
pub fn resolved_deck_def_ids(deck: &ResolvedDeck) -> Vec<CardDefId> {
    let mut out = Vec::with_capacity(deck.total_cards());
    for &(idx, count) in &deck.entries {
        for _ in 0..count {
            out.push(CardDefId(idx as u16));
        }
    }
    out
}

/// Compile and admit all 42 canonical Worlds 2026 cards.
pub fn compile_worlds_2026_card_pool() -> Result<CompiledCardPool, Worlds2026Error> {
    let mut registry = ProgramRegistry::new();
    let mut card_defs = Vec::with_capacity(V01_WORLDS_2026_CARDS.len());
    let mut card_text = Vec::with_capacity(V01_WORLDS_2026_CARDS.len());

    for (idx, entry) in V01_WORLDS_2026_CARDS.iter().enumerate() {
        let card = entry.canonical_name;
        let draft = author_card(entry)?;

        let evolves_from_species = match draft.evolves_from {
            None => None,
            Some(base) => Some(
                card_def_id(base)
                    .map(|id| species_of(id.0 as usize))
                    .ok_or(Worlds2026Error::UnknownEvolutionBase { card, base })?,
            ),
        };

        // Program admission order per card: ability, attacks, trainer, trigger.
        let mut progs = Vec::new();
        if let Some(ab) = &draft.ability {
            progs.push(ab.program.clone());
        }
        for atk in &draft.attacks {
            progs.push(atk.program.clone());
        }
        if let Some(tp) = &draft.trainer {
            progs.push(tp.clone());
        }
        if let Some(tr) = &draft.trigger {
            progs.push(tr.program.clone());
        }

        let ruling = &entry.provenance.ruling;
        let ids = if progs.is_empty() {
            registry
                .register_empty_card(Some(ruling))
                .map_err(|err| Worlds2026Error::Admission { card, err })?;
            Vec::new()
        } else {
            registry
                .register_card_programs(progs, Some(ruling))
                .map_err(|err| Worlds2026Error::Admission { card, err })?
        };
        let mut ids = ids.into_iter();

        let ability = draft.ability.as_ref().map(|ab| AbilityDef {
            is_self_ko: false,
            named_group_bit: ab.named_group_bit,
            requires_opp_ko_last_turn: ab.requires_opp_ko_last_turn,
            effect: PROGRAM_BACKED_ABILITY,
            program: ids.next(),
        });
        let mut attacks = [None, None];
        for (slot, atk) in attacks.iter_mut().zip(draft.attacks.iter()) {
            *slot = Some(AttackDef {
                cost: atk.cost,
                base_damage: atk.base_damage,
                effect: AttackEffect::None,
                program: ids.next(),
            });
        }
        let trainer_program = draft.trainer.as_ref().and_then(|_| ids.next());
        let trigger = draft.trigger.as_ref().map(|tr| TriggerDef {
            kind: tr.kind,
            optional: tr.optional,
            named_group_bit: tr.named_group_bit,
            program: ids.next().expect("trigger program id allocated"),
        });

        let element = entry.element.map_or(Element::Colorless, to_core_element);
        let is_creature = entry.supertype == CardSupertype::Creature;
        let def = CardDef {
            id: CardDefId(idx as u16),
            species_id: species_of(idx),
            supertype: to_core_supertype(entry.supertype),
            stage: entry.stage.map(to_core_stage),
            evolves_from_species,
            trainer_kind: entry.trainer_kind.map(to_core_trainer_kind),
            energy_kind: entry.energy_kind.map(to_core_energy_kind),
            element,
            hp: entry.hp,
            weakness: draft.weakness,
            resistance: draft.resistance,
            retreat_cost: draft.retreat,
            prize_value: if !is_creature {
                0
            } else if entry.has_rule_box {
                2
            } else {
                1
            },
            has_rule_box: entry.has_rule_box,
            is_tera: entry.is_tera,
            is_ace_spec: entry.is_ace_spec,
            energy_provision: prizeline_core::spec::EnergyProvision::Standard,
            trait_mask: 0,
            stadium_ability: None,
            energy_provides: element,
            energy_amount: u8::from(entry.supertype == CardSupertype::Energy),
            attacks,
            ability,
            trainer_effect: None,
            trainer_program,
            trigger,
            passive: draft.passive,
        };
        card_text.push(render_card_text(entry, &def, registry.programs()));
        card_defs.push(def);
    }

    let op_saturation = registry.op_saturation_report();
    Ok(CompiledCardPool {
        card_defs,
        programs: registry.into_programs(),
        card_text,
        op_saturation,
    })
}

/// Fallible builder for the pinned Worlds 2026 Finals 120-card `MatchSpec`
/// (seat P0 = Hedrick Dragapult ex, seat P1 = Cassiraga Alakazam / Dudunsparce).
pub fn try_build_worlds_2026_match_spec() -> Result<(MatchSpec, OpSaturationReport), Worlds2026Error>
{
    let pool = compile_worlds_2026_card_pool()?;
    let hedrick = parse_and_validate_standard_deck(WORLDS_2026_HEDRICK_DRAGAPULT_DECKLIST)
        .map_err(Worlds2026Error::Decklist)?;
    let cassiraga = parse_and_validate_standard_deck(WORLDS_2026_CASSIRAGA_ALAKAZAM_DECKLIST)
        .map_err(Worlds2026Error::Decklist)?;
    let p0 = resolved_deck_def_ids(&hedrick);
    let p1 = resolved_deck_def_ids(&cassiraga);
    let spec = MatchSpec::with_programs(
        FormatConfig::STANDARD_2026_02,
        pool.card_defs,
        pool.programs,
        &p0,
        &p1,
    )
    .map_err(Worlds2026Error::MatchSpec)?;
    Ok((spec, pool.op_saturation))
}

/// Build the pinned Worlds 2026 Finals 120-card `MatchSpec` and its op-saturation report.
///
/// # Panics
/// Panics only if the checked-in card pool or decklists are internally
/// inconsistent; this is covered by CI tests.
pub fn build_worlds_2026_match_spec() -> (MatchSpec, OpSaturationReport) {
    try_build_worlds_2026_match_spec()
        .expect("pinned Worlds 2026 card pool and decklists must compile")
}

// ---------------------------------------------------------------------------
// Card authoring
// ---------------------------------------------------------------------------

struct AbilityDraft {
    named_group_bit: Option<u8>,
    requires_opp_ko_last_turn: bool,
    program: CompiledProgram,
}

struct AttackDraft {
    cost: EnergyCost,
    base_damage: u16,
    program: CompiledProgram,
}

struct TriggerDraft {
    kind: TriggerKind,
    optional: bool,
    named_group_bit: Option<u8>,
    program: CompiledProgram,
}

struct CardDraft {
    weakness: Option<Element>,
    resistance: Option<Element>,
    retreat: u8,
    evolves_from: Option<&'static str>,
    ability: Option<AbilityDraft>,
    attacks: Vec<AttackDraft>,
    trainer: Option<CompiledProgram>,
    trigger: Option<TriggerDraft>,
    passive: PassiveEffect,
}

impl Default for CardDraft {
    fn default() -> Self {
        Self {
            weakness: None,
            resistance: None,
            retreat: 0,
            evolves_from: None,
            ability: None,
            attacks: Vec::new(),
            trainer: None,
            trigger: None,
            passive: PassiveEffect::None,
        }
    }
}

fn prog(f: impl FnOnce(&mut ProgramBuilder)) -> Result<CompiledProgram, BuildError> {
    let mut b = ProgramBuilder::new();
    f(&mut b);
    b.build()
}

fn attack(
    cost: EnergyCost,
    base_damage: u16,
    f: impl FnOnce(&mut ProgramBuilder),
) -> Result<AttackDraft, BuildError> {
    Ok(AttackDraft {
        cost,
        base_damage,
        program: prog(f)?,
    })
}

/// Attack whose only effect is active damage with Weakness / Resistance.
fn plain_attack(cost: EnergyCost, damage: u16) -> Result<AttackDraft, BuildError> {
    attack(cost, damage, |b| {
        b.deal_active_damage(damage);
    })
}

fn ability(
    named_group_bit: Option<u8>,
    requires_opp_ko_last_turn: bool,
    f: impl FnOnce(&mut ProgramBuilder),
) -> Result<AbilityDraft, BuildError> {
    Ok(AbilityDraft {
        named_group_bit,
        requires_opp_ko_last_turn,
        program: prog(f)?,
    })
}

fn trigger(
    kind: TriggerKind,
    optional: bool,
    named_group_bit: Option<u8>,
    f: impl FnOnce(&mut ProgramBuilder),
) -> Result<TriggerDraft, BuildError> {
    Ok(TriggerDraft {
        kind,
        optional,
        named_group_bit,
        program: prog(f)?,
    })
}

// Energy cost shorthands.
const fn cost_c(n: u8) -> EnergyCost {
    EnergyCost::colorless(n)
}
const fn cost_p() -> EnergyCost {
    EnergyCost::single(Element::Psychic, 1, 0)
}
const fn cost_rp() -> EnergyCost {
    EnergyCost::dual(Element::Fire, 1, Element::Psychic, 1, 0)
}

/// Shorthand for an actor-owned `PickFromZone` with no distinct-element constraint.
fn pick(
    b: &mut ProgramBuilder,
    src: PickZone,
    filter: CardFilter,
    min: u8,
    max: u8,
    dest: PickDest,
    reveal_public: bool,
) {
    b.pick_from_zone(
        RelSeat::Actor,
        src,
        filter,
        min,
        max,
        false,
        dest,
        reveal_public,
    );
}

#[allow(clippy::too_many_lines)]
fn author_card(entry: &StandardCardEntry) -> Result<CardDraft, Worlds2026Error> {
    use Element::{Darkness, Fighting, Fire, Grass, Metal, Psychic};
    use RelSeat::{Actor, Opponent};

    let card = entry.canonical_name;
    let built: Result<Option<CardDraft>, BuildError> = (|| {
        Ok(Some(match card {
            // --- Pokemon (Hedrick list) ---
            "Dreepy" => CardDraft {
                retreat: 1,
                attacks: vec![plain_attack(cost_p(), 10)?, plain_attack(cost_rp(), 40)?],
                ..CardDraft::default()
            },
            "Drakloak" => CardDraft {
                retreat: 1,
                evolves_from: Some("Dreepy"),
                ability: Some(ability(None, false, |b| {
                    b.precondition(Condition::DeckNonEmpty(Actor))
                        .top_deck_split(2);
                })?),
                attacks: vec![plain_attack(cost_rp(), 70)?],
                ..CardDraft::default()
            },
            "Dragapult ex" => CardDraft {
                retreat: 1,
                evolves_from: Some("Drakloak"),
                attacks: vec![
                    plain_attack(cost_c(1), 70)?,
                    attack(cost_rp(), 200, |b| {
                        b.deal_active_damage(200).distribute_bench_counters(6);
                    })?,
                ],
                ..CardDraft::default()
            },
            "Munkidori" => CardDraft {
                weakness: Some(Darkness),
                resistance: Some(Fighting),
                retreat: 1,
                ability: Some(ability(None, false, |b| {
                    b.preconditions([
                        Condition::HostHasEnergy(Darkness),
                        Condition::HasBoardMatching {
                            seat: Actor,
                            filter: BoardFilter::Damaged,
                        },
                    ])
                    .move_damage_counters(3);
                })?),
                attacks: vec![attack(EnergyCost::single(Psychic, 1, 1), 60, |b| {
                    b.deal_active_damage(60)
                        .apply_condition(Opponent, COND_CONFUSED);
                })?],
                ..CardDraft::default()
            },
            "Budew" => CardDraft {
                weakness: Some(Fire),
                retreat: 0,
                attacks: vec![attack(EnergyCost::FREE, 10, |b| {
                    b.deal_active_damage(10)
                        .add_seat_lock(EffectKind::ItemLock, 2);
                })?],
                ..CardDraft::default()
            },
            "Dunsparce" => CardDraft {
                weakness: Some(Fighting),
                retreat: 1,
                attacks: vec![
                    attack(cost_c(1), 0, |b| {
                        b.switch_active(Actor);
                    })?,
                    plain_attack(cost_c(2), 20)?,
                ],
                ..CardDraft::default()
            },
            "Dudunsparce" => CardDraft {
                weakness: Some(Fighting),
                retreat: 3,
                evolves_from: Some("Dunsparce"),
                ability: Some(ability(None, false, |b| {
                    b.precondition(Condition::DeckNonEmpty(Actor))
                        .draw(Actor, 3)
                        .when(Condition::LastCountPositive, |b| {
                            b.bounce_or_shuffle_host(true).shuffle_deck(Actor);
                        });
                })?),
                attacks: vec![plain_attack(cost_c(3), 90)?],
                ..CardDraft::default()
            },
            "Meowth ex" => CardDraft {
                weakness: Some(Fighting),
                retreat: 1,
                trigger: Some(trigger(TriggerKind::OnBenchFromHand, true, Some(1), |b| {
                    pick(
                        b,
                        PickZone::Deck,
                        CardFilter::Supporter,
                        0,
                        1,
                        PickDest::ActorHand,
                        true,
                    );
                    b.shuffle_deck(Actor);
                })?),
                attacks: vec![attack(cost_c(3), 60, |b| {
                    b.deal_active_damage(60).bounce_or_shuffle_host(false);
                })?],
                ..CardDraft::default()
            },
            "Fezandipiti ex" => CardDraft {
                weakness: Some(Fighting),
                retreat: 1,
                ability: Some(ability(Some(0), true, |b| {
                    b.precondition(Condition::DeckNonEmpty(Actor))
                        .draw(Actor, 3);
                })?),
                attacks: vec![attack(cost_c(3), 100, |b| {
                    b.bench_snipe_damage(100);
                })?],
                ..CardDraft::default()
            },
            // --- Pokemon (Cassiraga list) ---
            "Abra" => CardDraft {
                weakness: Some(Darkness),
                resistance: Some(Fighting),
                retreat: 1,
                attacks: vec![attack(cost_p(), 10, |b| {
                    b.deal_active_damage(10).switch_active(Actor);
                })?],
                ..CardDraft::default()
            },
            "Kadabra" => CardDraft {
                weakness: Some(Darkness),
                resistance: Some(Fighting),
                retreat: 1,
                evolves_from: Some("Abra"),
                trigger: Some(trigger(TriggerKind::OnEvolveFromHand, true, None, |b| {
                    b.draw(Actor, 2);
                })?),
                attacks: vec![plain_attack(cost_p(), 30)?],
                ..CardDraft::default()
            },
            "Alakazam" => CardDraft {
                weakness: Some(Darkness),
                resistance: Some(Fighting),
                retreat: 1,
                evolves_from: Some("Kadabra"),
                trigger: Some(trigger(TriggerKind::OnEvolveFromHand, true, None, |b| {
                    b.draw(Actor, 3);
                })?),
                attacks: vec![attack(cost_p(), 0, |b| {
                    b.place_active_counters_per_hand(2);
                })?],
                ..CardDraft::default()
            },
            "Genesect" => CardDraft {
                weakness: Some(Fire),
                resistance: Some(Grass),
                retreat: 1,
                passive: PassiveEffect::LockOpponentAceSpecWhileToolAttached,
                attacks: vec![plain_attack(EnergyCost::single(Metal, 1, 2), 100)?],
                ..CardDraft::default()
            },
            "Dedenne" => CardDraft {
                weakness: Some(Metal),
                retreat: 1,
                attacks: vec![
                    attack(cost_c(1), 0, |b| {
                        b.when(
                            Condition::HasZoneMatching {
                                seat: Actor,
                                zone: PickZone::Discard,
                                filter: CardFilter::AnyTrainer,
                                min: 1,
                            },
                            |b| {
                                pick(
                                    b,
                                    PickZone::Discard,
                                    CardFilter::AnyTrainer,
                                    1,
                                    1,
                                    PickDest::ActorHand,
                                    true,
                                );
                            },
                        );
                    })?,
                    plain_attack(cost_p(), 30)?,
                ],
                ..CardDraft::default()
            },
            "Shaymin" => CardDraft {
                weakness: Some(Fire),
                retreat: 1,
                passive: PassiveEffect::PreventBenchAttackDamageNonRuleBox,
                attacks: vec![plain_attack(cost_c(2), 30)?],
                ..CardDraft::default()
            },
            // --- Supporters ---
            "Lillie's Determination" => CardDraft {
                trainer: Some(prog(|b| {
                    b.shuffle_hand_into_deck(Actor).if_else(
                        Condition::OwnPrizesEqual(6),
                        |b| {
                            b.draw(Actor, 8);
                        },
                        |b| {
                            b.draw(Actor, 6);
                        },
                    );
                })?),
                ..CardDraft::default()
            },
            "Boss's Orders" => CardDraft {
                trainer: Some(prog(|b| {
                    b.precondition(Condition::HasBenchCreature(Opponent))
                        .switch_active(Opponent);
                })?),
                ..CardDraft::default()
            },
            "Crispin" => CardDraft {
                trainer: Some(prog(|b| {
                    b.precondition(Condition::DeckNonEmpty(Actor))
                        .pick_from_zone(
                            Actor,
                            PickZone::Deck,
                            CardFilter::BasicEnergy,
                            0,
                            2,
                            true,
                            PickDest::SplitHandAndAttach,
                            true,
                        )
                        .shuffle_deck(Actor);
                })?),
                ..CardDraft::default()
            },
            "Rosa's Encouragement" => CardDraft {
                trainer: Some(prog(|b| {
                    b.preconditions([
                        Condition::MorePrizesThanOpp,
                        Condition::HasBoardMatching {
                            seat: Actor,
                            filter: BoardFilter::Stage2,
                        },
                        Condition::HasZoneMatching {
                            seat: Actor,
                            zone: PickZone::Discard,
                            filter: CardFilter::BasicEnergy,
                            min: 1,
                        },
                    ])
                    .choose_board_slot(Actor, BoardFilter::Stage2);
                    pick(
                        b,
                        PickZone::Discard,
                        CardFilter::BasicEnergy,
                        1,
                        2,
                        PickDest::AttachToSelectedSlot,
                        true,
                    );
                })?),
                ..CardDraft::default()
            },
            "Dawn" => CardDraft {
                trainer: Some(prog(|b| {
                    b.precondition(Condition::DeckNonEmpty(Actor));
                    for stage in [Stage::Basic, Stage::Stage1, Stage::Stage2] {
                        pick(
                            b,
                            PickZone::Deck,
                            CardFilter::StageCreature { stage },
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
            "Hilda" => CardDraft {
                trainer: Some(prog(|b| {
                    b.precondition(Condition::DeckNonEmpty(Actor));
                    pick(
                        b,
                        PickZone::Deck,
                        CardFilter::EvolutionCreature,
                        0,
                        1,
                        PickDest::ActorHand,
                        true,
                    );
                    pick(
                        b,
                        PickZone::Deck,
                        CardFilter::AnyEnergy,
                        0,
                        1,
                        PickDest::ActorHand,
                        true,
                    );
                    b.shuffle_deck(Actor);
                })?),
                ..CardDraft::default()
            },
            "Lana's Aid" => CardDraft {
                trainer: Some(prog(|b| {
                    b.precondition(Condition::HasZoneMatching {
                        seat: Actor,
                        zone: PickZone::Discard,
                        filter: CardFilter::NonRuleBoxOrBasicEnergy,
                        min: 1,
                    });
                    pick(
                        b,
                        PickZone::Discard,
                        CardFilter::NonRuleBoxOrBasicEnergy,
                        1,
                        3,
                        PickDest::ActorHand,
                        true,
                    );
                })?),
                ..CardDraft::default()
            },
            "Eri" => CardDraft {
                // min = 1: discarding is compulsory when >= 1 Item is revealed (the VM
                // clamps the minimum to the Items available; with 0 Items the reveal
                // still pauses at an observable `Done`-only prompt).
                trainer: Some(prog(|b| {
                    b.precondition(Condition::HandNonEmpty(Opponent));
                    b.with_revealed_opp_hand(|b| {
                        b.pick_from_zone(
                            Opponent,
                            PickZone::Hand,
                            CardFilter::Item,
                            1,
                            2,
                            false,
                            PickDest::ZoneOwnerDiscard,
                            true,
                        );
                    });
                })?),
                ..CardDraft::default()
            },
            // --- Items ---
            "Poké Pad" => CardDraft {
                trainer: Some(prog(|b| {
                    b.precondition(Condition::DeckNonEmpty(Actor));
                    pick(
                        b,
                        PickZone::Deck,
                        CardFilter::NonRuleBoxCreature,
                        0,
                        1,
                        PickDest::ActorHand,
                        true,
                    );
                    b.shuffle_deck(Actor);
                })?),
                ..CardDraft::default()
            },
            "Crushing Hammer" => CardDraft {
                trainer: Some(prog(|b| {
                    b.precondition(Condition::HasBoardMatching {
                        seat: Opponent,
                        filter: BoardFilter::HasAttachedEnergy {
                            special_only: false,
                        },
                    })
                    .on_heads(|b| {
                        b.discard_opp_energy(false);
                    });
                })?),
                ..CardDraft::default()
            },
            "Buddy-Buddy Poffin" => CardDraft {
                trainer: Some(prog(|b| {
                    b.preconditions([
                        Condition::DeckNonEmpty(Actor),
                        Condition::HasBenchSpace(Actor),
                    ]);
                    pick(
                        b,
                        PickZone::Deck,
                        CardFilter::BasicCreature { max_hp: Some(70) },
                        0,
                        2,
                        PickDest::ActorBench,
                        false,
                    );
                    b.shuffle_deck(Actor);
                })?),
                ..CardDraft::default()
            },
            "Night Stretcher" => CardDraft {
                trainer: Some(prog(|b| {
                    b.precondition(Condition::HasZoneMatching {
                        seat: Actor,
                        zone: PickZone::Discard,
                        filter: CardFilter::CreatureOrBasicEnergy,
                        min: 1,
                    });
                    pick(
                        b,
                        PickZone::Discard,
                        CardFilter::CreatureOrBasicEnergy,
                        1,
                        1,
                        PickDest::ActorHand,
                        true,
                    );
                })?),
                ..CardDraft::default()
            },
            "Ultra Ball" => CardDraft {
                trainer: Some(prog(|b| {
                    b.preconditions([
                        Condition::HasHandDiscardable(2),
                        Condition::DeckNonEmpty(Actor),
                    ]);
                    pick(
                        b,
                        PickZone::Hand,
                        CardFilter::Any,
                        2,
                        2,
                        PickDest::ActorDiscard,
                        false,
                    );
                    pick(
                        b,
                        PickZone::Deck,
                        CardFilter::AnyCreature,
                        0,
                        1,
                        PickDest::ActorHand,
                        true,
                    );
                    b.shuffle_deck(Actor);
                })?),
                ..CardDraft::default()
            },
            "Unfair Stamp" => CardDraft {
                trainer: Some(prog(|b| {
                    b.precondition(Condition::OppKoLastTurn)
                        .shuffle_hand_into_deck(Actor)
                        .shuffle_hand_into_deck(Opponent)
                        .draw(Actor, 5)
                        .draw(Opponent, 2);
                })?),
                ..CardDraft::default()
            },
            "Special Red Card" => CardDraft {
                trainer: Some(prog(|b| {
                    b.preconditions([
                        Condition::OppPrizesAtMost(3),
                        Condition::HandNonEmpty(Opponent),
                    ])
                    .shuffle_hand_to_bottom_deck(Opponent)
                    .when(Condition::LastCountPositive, |b| {
                        b.draw(Opponent, 3);
                    });
                })?),
                ..CardDraft::default()
            },
            "Rare Candy" => CardDraft {
                trainer: Some(prog(|b| {
                    b.precondition(Condition::CanEvolutionSkip)
                        .evolution_skip_basic_to_stage2();
                })?),
                ..CardDraft::default()
            },
            "Enhanced Hammer" => CardDraft {
                trainer: Some(prog(|b| {
                    b.precondition(Condition::HasBoardMatching {
                        seat: Opponent,
                        filter: BoardFilter::HasAttachedEnergy { special_only: true },
                    })
                    .discard_opp_energy(true);
                })?),
                ..CardDraft::default()
            },
            "Sacred Ash" => CardDraft {
                // 1..=5 per the 2026-01 erratum: the player may stop after any pick
                // from 1 up to min(5, matching cards in discard).
                trainer: Some(prog(|b| {
                    b.precondition(Condition::HasZoneMatching {
                        seat: Actor,
                        zone: PickZone::Discard,
                        filter: CardFilter::AnyCreature,
                        min: 1,
                    });
                    pick(
                        b,
                        PickZone::Discard,
                        CardFilter::AnyCreature,
                        1,
                        5,
                        PickDest::ActorDeck,
                        true,
                    );
                    b.shuffle_deck(Actor);
                })?),
                ..CardDraft::default()
            },
            // --- Tools ---
            "Air Balloon" => CardDraft {
                passive: PassiveEffect::RetreatCostReduction { amount: 2 },
                ..CardDraft::default()
            },
            "Lucky Helmet" => CardDraft {
                trigger: Some(trigger(
                    TriggerKind::OnActiveDamagedByOppAttack,
                    false,
                    None,
                    |b| {
                        b.draw(Actor, 2);
                    },
                )?),
                ..CardDraft::default()
            },
            // --- Stadiums ---
            "Risky Ruins" => CardDraft {
                trigger: Some(trigger(
                    TriggerKind::OnBasicNonDarknessBenchedDuringTurn,
                    false,
                    None,
                    |b| {
                        b.place_counters_on_selected_slot(2);
                    },
                )?),
                ..CardDraft::default()
            },
            "Battle Cage" => CardDraft {
                passive: PassiveEffect::PreventBenchCountersStadium,
                ..CardDraft::default()
            },
            // --- Energy ---
            "Fire Energy" | "Darkness Energy" | "Psychic Energy" => CardDraft::default(),
            "Telepathic Psychic Energy" => CardDraft {
                trigger: Some(trigger(TriggerKind::OnAttachFromHand, false, None, |b| {
                    b.when(Condition::HostHasElement(Psychic), |b| {
                        b.when(Condition::HasBenchSpace(Actor), |b| {
                            pick(
                                b,
                                PickZone::Deck,
                                CardFilter::BasicCreatureOfElement { element: Psychic },
                                0,
                                2,
                                PickDest::ActorBench,
                                false,
                            );
                            b.shuffle_deck(Actor);
                        });
                    });
                })?),
                ..CardDraft::default()
            },
            "Enriching Energy" => CardDraft {
                trigger: Some(trigger(TriggerKind::OnAttachFromHand, false, None, |b| {
                    b.draw(Actor, 4);
                })?),
                ..CardDraft::default()
            },
            _ => return Ok(None),
        }))
    })();

    match built {
        Ok(Some(draft)) => Ok(draft),
        Ok(None) => Err(Worlds2026Error::UnauthoredCard { card }),
        Err(err) => Err(Worlds2026Error::Build { card, err }),
    }
}

// ---------------------------------------------------------------------------
// Type mapping
// ---------------------------------------------------------------------------

/// Species identity: one species per canonical name (dense, 1-based).
const fn species_of(idx: usize) -> u16 {
    idx as u16 + 1
}

pub(crate) const fn to_core_element(e: ElementType) -> Element {
    match e {
        ElementType::Colorless => Element::Colorless,
        ElementType::Grass => Element::Grass,
        ElementType::Fire => Element::Fire,
        ElementType::Water => Element::Water,
        ElementType::Lightning => Element::Lightning,
        ElementType::Psychic => Element::Psychic,
        ElementType::Fighting => Element::Fighting,
        ElementType::Darkness => Element::Darkness,
        ElementType::Metal => Element::Metal,
        ElementType::Dragon => Element::Dragon,
    }
}

const fn to_core_supertype(s: CardSupertype) -> Supertype {
    match s {
        CardSupertype::Creature => Supertype::Creature,
        CardSupertype::Trainer => Supertype::Trainer,
        CardSupertype::Energy => Supertype::Energy,
    }
}

const fn to_core_stage(s: CreatureStage) -> Stage {
    match s {
        CreatureStage::Basic => Stage::Basic,
        CreatureStage::Stage1 => Stage::Stage1,
        CreatureStage::Stage2 => Stage::Stage2,
    }
}

const fn to_core_trainer_kind(k: prizeline_dsl::TrainerKind) -> TrainerDefKind {
    match k {
        prizeline_dsl::TrainerKind::Item => TrainerDefKind::Item,
        prizeline_dsl::TrainerKind::Supporter => TrainerDefKind::Supporter,
        prizeline_dsl::TrainerKind::Stadium => TrainerDefKind::Stadium,
        prizeline_dsl::TrainerKind::Tool => TrainerDefKind::Tool,
    }
}

const fn to_core_energy_kind(k: prizeline_dsl::EnergyKind) -> EnergyKind {
    match k {
        prizeline_dsl::EnergyKind::Basic => EnergyKind::Basic,
        prizeline_dsl::EnergyKind::Special => EnergyKind::Special,
    }
}

// ---------------------------------------------------------------------------
// IR-derived card text
// ---------------------------------------------------------------------------

const fn element_name(e: Element) -> &'static str {
    match e {
        Element::Colorless => "Colorless",
        Element::Grass => "Grass",
        Element::Fire => "Fire",
        Element::Water => "Water",
        Element::Lightning => "Lightning",
        Element::Psychic => "Psychic",
        Element::Fighting => "Fighting",
        Element::Darkness => "Darkness",
        Element::Metal => "Metal",
        Element::Dragon => "Dragon",
    }
}

fn render_cost(cost: &EnergyCost) -> String {
    if cost.total == 0 {
        return "free".to_string();
    }
    let mut parts = Vec::new();
    let mut specific = 0u8;
    for &(elem, n) in &cost.specific {
        if n > 0 && elem != Element::Colorless {
            parts.push(format!("{n} {}", element_name(elem)));
            specific += n;
        }
    }
    let colorless = cost.total.saturating_sub(specific);
    if colorless > 0 {
        parts.push(format!("{colorless} Colorless"));
    }
    parts.join(" + ")
}

fn render_passive(p: PassiveEffect) -> Option<String> {
    match p {
        PassiveEffect::None => None,
        PassiveEffect::PreventBenchAttackDamageNonRuleBox => Some(
            "Passive: prevent all damage from opponent attacks to your Benched non-Rule-Box creatures.",
        ),
        PassiveEffect::PreventBenchCountersStadium => Some(
            "Passive: damage counters from attacks or abilities cannot be placed on any Benched creature.",
        ),
        PassiveEffect::RetreatCostReduction { amount: 2 } => {
            Some("Passive: the attached creature's Retreat Cost is 2 less.")
        }
        PassiveEffect::RetreatCostReduction { .. } => {
            Some("Passive: the attached creature's Retreat Cost is reduced.")
        }
        PassiveEffect::LockOpponentAceSpecWhileToolAttached => Some(
            "Passive: while this creature has a Tool attached, your opponent cannot play ACE SPEC cards from hand.",
        ),
        PassiveEffect::LockAbilitiesByFilter { filter } => return Some(format!("Abilities on {} are disabled.", prizeline_dsl::render_board_filter(filter))),
        PassiveEffect::LockSelfKoAbilities => Some("Abilities that knock out their own host are disabled."),
        PassiveEffect::DisableAllToolsStadium => Some("Attached Tools have no effect."),
        PassiveEffect::BlockDamageCounterMovement => Some("Damage counters cannot move between creatures."),
        PassiveEffect::PreventDamageFromOppRuleBox => Some("Prevent attack damage from opposing creatures with a rule box."),
        PassiveEffect::PreventDamageFromOppWithAbility => Some("Prevent attack damage from opposing creatures with an ability."),
        PassiveEffect::PreventOppAttackEffects => Some("Prevent effects of opposing attacks on this creature."),
        PassiveEffect::MaxHpBonus { amount } => return Some(format!("Increase the host's maximum HP by {amount}.")),
        PassiveEffect::MaxHpBonusIfElement { element, amount } => return Some(format!("A {element:?} host gains {amount} maximum HP.")),
        PassiveEffect::Stage2HpModifierStadium { delta } => return Some(format!("Modify each Stage 2 creature's maximum HP by {delta:+}.")),
        PassiveEffect::ExpandedBenchIfTeraInPlay { limit } => return Some(format!("With a shield-trait creature in play, your Bench holds {limit} creatures.")),
        PassiveEffect::AllowSameTurnEvolution { element } => return Some(format!("Your {element:?} creatures may evolve the turn they enter play.")),
        PassiveEffect::ZeroRetreatForBoardFilter { filter, both_players } => return Some(format!("{} matching {} retreat for free.", if both_players { "Both players' creatures" } else { "Your creatures" }, prizeline_dsl::render_board_filter(filter))),
        PassiveEffect::ReducePrizeTakenByOneOncePerGame => Some("Once per game, an opposing attack damage knockout of this host gives one fewer prize."),
        PassiveEffect::ActiveDamageBoostWhileCondition { cond, amount } => return Some(format!("Deal {amount} extra damage to the opposing Active while {}.", prizeline_dsl::render_condition(cond))),
        PassiveEffect::WeaknessOverrideTo { target_element, new_weakness } => return Some(format!("Change {target_element:?} creatures' weakness to {new_weakness:?}.")),
        PassiveEffect::ClearAndPreventConditionsWithEnergyStadium => Some("Creatures with attached Energy clear and prevent special conditions."),
    }.map(str::to_owned)
}

const fn render_trigger_kind(kind: TriggerKind) -> &'static str {
    match kind {
        TriggerKind::OnBenchFromHand => "when played from hand onto your Bench",
        TriggerKind::OnEvolveFromHand => "when played from hand to evolve",
        TriggerKind::OnAttachFromHand => "when attached from hand",
        TriggerKind::OnBasicNonDarknessBenchedDuringTurn => {
            "whenever a player puts a non-Darkness Basic creature onto their Bench during their turn, targeting it"
        }
        TriggerKind::OnActiveDamagedByOppAttack => {
            "when the Active host is damaged by an opponent's attack"
        }
    }
}

fn program_text(programs: &[CompiledProgram], pid: Option<ProgramId>) -> String {
    pid.and_then(|p| programs.get(p.0 as usize))
        .map_or_else(|| "No effect.".to_string(), render_program_text)
}

/// Deterministic English rules text rendered from compiled IR and structural stats.
pub fn render_card_text(
    entry: &StandardCardEntry,
    def: &CardDef,
    programs: &[CompiledProgram],
) -> String {
    let mut lines: Vec<String> = Vec::new();
    match def.supertype {
        Supertype::Creature => {
            let stage = match def.stage {
                Some(Stage::Stage1) => "Stage 1",
                Some(Stage::Stage2) => "Stage 2",
                _ => "Basic",
            };
            let mut header = format!(
                "{stage} {} creature, {} HP.",
                element_name(def.element),
                def.hp
            );
            if def.is_tera {
                header.push_str(" Tera: attack damage to it while Benched is prevented.");
            }
            if def.has_rule_box {
                header.push_str(&format!(
                    " Rule Box: worth {} Prize cards when knocked out.",
                    def.prize_value
                ));
            }
            lines.push(header);
            if let Some(ab) = def.ability {
                let mut gate = String::from("once per turn");
                if ab.named_group_bit.is_some() {
                    gate.push_str(", shared with same-named abilities");
                }
                if ab.requires_opp_ko_last_turn {
                    gate.push_str(", only if one of your creatures was knocked out during your opponent's last turn");
                }
                lines.push(format!(
                    "Ability ({gate}): {}",
                    program_text(programs, ab.program)
                ));
            }
            for atk in def.attacks.iter().flatten() {
                let dmg = if atk.base_damage > 0 {
                    format!(", {} damage", atk.base_damage)
                } else {
                    String::new()
                };
                lines.push(format!(
                    "Attack [{}{dmg}]: {}",
                    render_cost(&atk.cost),
                    program_text(programs, atk.program)
                ));
            }
            let w = def.weakness.map_or("none", element_name);
            let r = def.resistance.map_or("none", element_name);
            lines.push(format!(
                "Weakness: {w}. Resistance: {r}. Retreat Cost: {}.",
                def.retreat_cost
            ));
        }
        Supertype::Trainer => {
            let kind = match def.trainer_kind {
                Some(TrainerDefKind::Item) => "Item",
                Some(TrainerDefKind::Supporter) => "Supporter",
                Some(TrainerDefKind::Stadium) => "Stadium",
                Some(TrainerDefKind::Tool) => "Tool",
                None => "Trainer",
            };
            let ace = if def.is_ace_spec {
                " (ACE SPEC: max 1 per deck)"
            } else {
                ""
            };
            lines.push(format!("{kind}{ace}."));
            if def.trainer_program.is_some() {
                lines.push(program_text(programs, def.trainer_program));
            }
        }
        Supertype::Energy => {
            let kind = if def.energy_kind == Some(EnergyKind::Special) {
                "Special Energy"
            } else {
                "Basic Energy"
            };
            let ace = if def.is_ace_spec {
                " (ACE SPEC: max 1 per deck)"
            } else {
                ""
            };
            lines.push(format!(
                "{kind}{ace}: provides {} {} Energy.",
                def.energy_amount,
                element_name(def.energy_provides)
            ));
        }
    }
    if let Some(tr) = def.trigger {
        let opt = if tr.optional { " (optional)" } else { "" };
        lines.push(format!(
            "Trigger {}{opt}: {}",
            render_trigger_kind(tr.kind),
            program_text(programs, Some(tr.program))
        ));
    }
    if let Some(p) = render_passive(def.passive) {
        lines.push(p);
    }
    // Structural cross-check: stats in text come from `def`, which mirrors `entry`.
    debug_assert_eq!(entry.hp, def.hp);
    lines.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;
    use prizeline_dsl::verify_program;

    fn pool() -> CompiledCardPool {
        compile_worlds_2026_card_pool().expect("worlds 2026 pool compiles")
    }

    #[test]
    fn all_42_cards_compile_verify_admit_and_render_nonempty_text() {
        let pool = pool();
        assert_eq!(pool.card_defs.len(), 42);
        assert_eq!(pool.card_text.len(), 42);
        assert_eq!(pool.op_saturation.total_cards, 42);
        assert_eq!(pool.op_saturation.total_programs, pool.programs.len());
        for prog in &pool.programs {
            verify_program(prog).expect("every admitted program re-verifies");
            assert!(!render_program_text(prog).trim().is_empty());
        }
        for (i, (def, text)) in pool.card_defs.iter().zip(&pool.card_text).enumerate() {
            let name = V01_WORLDS_2026_CARDS[i].canonical_name;
            assert_eq!(def.id, CardDefId(i as u16), "{name}: dense id");
            assert!(!text.trim().is_empty(), "{name}: empty card text");
            // Text is rendered from IR only: it must never carry a card name.
            for other in V01_WORLDS_2026_CARDS {
                if other.energy_kind == Some(prizeline_dsl::EnergyKind::Basic) {
                    continue; // basic energy names are generic element terms
                }
                assert!(
                    !text.contains(other.canonical_name),
                    "{name}: rendered text leaks card name '{}'",
                    other.canonical_name
                );
            }
            let has_program = def.ability.is_some_and(|a| a.program.is_some())
                || def.attacks.iter().flatten().all(|a| a.program.is_some())
                    && def.attacks.iter().flatten().count() > 0
                || def.trainer_program.is_some()
                || def.trigger.is_some();
            let passive_or_basic =
                def.passive != PassiveEffect::None || def.energy_kind == Some(EnergyKind::Basic);
            assert!(
                has_program || passive_or_basic,
                "{name}: no behaviour compiled"
            );
            for atk in def.attacks.iter().flatten() {
                assert!(
                    atk.program.is_some(),
                    "{name}: every attack is program-backed"
                );
            }
        }
        let (spec, report) = build_worlds_2026_match_spec();
        assert_eq!(spec.card_count, 120);
        assert_eq!(report, pool.op_saturation);
        eprintln!("worlds 2026 op saturation: {report}");
        for b in &report.marginal_new_ops_per_10_cards {
            eprintln!(
                "  cards {:>2}..={:>2}: new_ops={} cumulative={}",
                b.card_start, b.card_end, b.new_ops, b.cumulative_ops
            );
        }
    }

    type Golden = (
        &'static str,
        u16,
        Element,
        Option<Stage>,
        Option<&'static str>,
        Option<Element>,
        Option<Element>,
        u8,
        u8,
        bool,
        bool,
    );

    /// Printed-stat golden table: (name, hp, element, stage, evolves_from, weakness,
    /// resistance, retreat, prize_value, rule_box, tera).
    #[test]
    fn creature_stats_match_printed_golden_table() {
        use Element::*;
        let golden: &[Golden] = &[
            (
                "Dreepy",
                70,
                Dragon,
                Some(Stage::Basic),
                None,
                None,
                None,
                1,
                1,
                false,
                false,
            ),
            (
                "Drakloak",
                90,
                Dragon,
                Some(Stage::Stage1),
                Some("Dreepy"),
                None,
                None,
                1,
                1,
                false,
                false,
            ),
            (
                "Dragapult ex",
                320,
                Dragon,
                Some(Stage::Stage2),
                Some("Drakloak"),
                None,
                None,
                1,
                2,
                true,
                true,
            ),
            (
                "Munkidori",
                110,
                Psychic,
                Some(Stage::Basic),
                None,
                Some(Darkness),
                Some(Fighting),
                1,
                1,
                false,
                false,
            ),
            (
                "Budew",
                30,
                Grass,
                Some(Stage::Basic),
                None,
                Some(Fire),
                None,
                0,
                1,
                false,
                false,
            ),
            (
                "Dunsparce",
                70,
                Colorless,
                Some(Stage::Basic),
                None,
                Some(Fighting),
                None,
                1,
                1,
                false,
                false,
            ),
            (
                "Dudunsparce",
                140,
                Colorless,
                Some(Stage::Stage1),
                Some("Dunsparce"),
                Some(Fighting),
                None,
                3,
                1,
                false,
                false,
            ),
            (
                "Meowth ex",
                170,
                Colorless,
                Some(Stage::Basic),
                None,
                Some(Fighting),
                None,
                1,
                2,
                true,
                false,
            ),
            (
                "Fezandipiti ex",
                210,
                Darkness,
                Some(Stage::Basic),
                None,
                Some(Fighting),
                None,
                1,
                2,
                true,
                false,
            ),
            (
                "Abra",
                50,
                Psychic,
                Some(Stage::Basic),
                None,
                Some(Darkness),
                Some(Fighting),
                1,
                1,
                false,
                false,
            ),
            (
                "Kadabra",
                80,
                Psychic,
                Some(Stage::Stage1),
                Some("Abra"),
                Some(Darkness),
                Some(Fighting),
                1,
                1,
                false,
                false,
            ),
            (
                "Alakazam",
                140,
                Psychic,
                Some(Stage::Stage2),
                Some("Kadabra"),
                Some(Darkness),
                Some(Fighting),
                1,
                1,
                false,
                false,
            ),
            (
                "Genesect",
                110,
                Metal,
                Some(Stage::Basic),
                None,
                Some(Fire),
                Some(Grass),
                1,
                1,
                false,
                false,
            ),
            (
                "Dedenne",
                70,
                Psychic,
                Some(Stage::Basic),
                None,
                Some(Metal),
                None,
                1,
                1,
                false,
                false,
            ),
            (
                "Shaymin",
                80,
                Grass,
                Some(Stage::Basic),
                None,
                Some(Fire),
                None,
                1,
                1,
                false,
                false,
            ),
        ];
        let pool = pool();
        for &(name, hp, elem, stage, evo, weak, res, retreat, prize, rule_box, tera) in golden {
            let id = card_def_id(name).unwrap_or_else(|| panic!("{name} missing"));
            let def = &pool.card_defs[id.0 as usize];
            assert_eq!(def.supertype, Supertype::Creature, "{name}");
            assert_eq!(def.hp, hp, "{name} hp");
            assert_eq!(def.element, elem, "{name} element");
            assert_eq!(def.stage, stage, "{name} stage");
            assert_eq!(
                def.evolves_from_species,
                evo.map(|e| pool.card_defs[card_def_id(e).unwrap().0 as usize].species_id),
                "{name} evolves_from"
            );
            assert_eq!(def.weakness, weak, "{name} weakness");
            assert_eq!(def.resistance, res, "{name} resistance");
            assert_eq!(def.retreat_cost, retreat, "{name} retreat");
            assert_eq!(def.prize_value, prize, "{name} prize");
            assert_eq!(def.has_rule_box, rule_box, "{name} rule box");
            assert_eq!(def.is_tera, tera, "{name} tera");
            assert!(!def.is_ace_spec, "{name} ace spec");
        }
        let creatures = pool
            .card_defs
            .iter()
            .filter(|d| d.supertype == Supertype::Creature)
            .count();
        assert_eq!(creatures, golden.len());
    }

    #[test]
    fn attack_costs_damage_and_effect_shapes_match_authored_spec() {
        let pool = pool();
        let def = |n: &str| pool.card_defs[card_def_id(n).unwrap().0 as usize];
        let prog = |pid: Option<ProgramId>| &pool.programs[pid.unwrap().0 as usize];
        let atk = |n: &str, i: usize| def(n).attacks[i].unwrap();

        // Dragapult ex: [C] 70; [R][P] 200 + 6 bench counters.
        assert_eq!(atk("Dragapult ex", 0).cost, EnergyCost::colorless(1));
        let pd = atk("Dragapult ex", 1);
        assert_eq!(
            pd.cost,
            EnergyCost::dual(Element::Fire, 1, Element::Psychic, 1, 0)
        );
        assert_eq!(
            prog(pd.program).instrs,
            vec![
                prizeline_core::Instr::DealActiveDamage { base: 200 },
                prizeline_core::Instr::DistributeBenchCounters { counters: 6 },
                prizeline_core::Instr::Halt
            ]
        );
        // Munkidori ability gated on attached Darkness energy and an own damaged creature.
        let mk = def("Munkidori").ability.unwrap();
        assert_eq!(
            prog(mk.program).preconditions,
            vec![
                Condition::HostHasEnergy(Element::Darkness),
                Condition::HasBoardMatching {
                    seat: RelSeat::Actor,
                    filter: BoardFilter::Damaged,
                },
            ]
        );
        // Top-deck peek ability is a no-op on an empty deck, so it is not usable.
        let dk = def("Drakloak").ability.unwrap();
        assert_eq!(
            prog(dk.program).preconditions,
            vec![Condition::DeckNonEmpty(RelSeat::Actor)]
        );
        // Hand-disruption trainers cannot be played into an empty opponent hand.
        let pre = |n: &str| &prog(def(n).trainer_program).preconditions;
        assert_eq!(
            pre("Eri"),
            &vec![Condition::HandNonEmpty(RelSeat::Opponent)]
        );
        assert_eq!(
            pre("Special Red Card"),
            &vec![
                Condition::OppPrizesAtMost(3),
                Condition::HandNonEmpty(RelSeat::Opponent),
            ]
        );
        // Fezandipiti ex: named group 0 + last-turn KO gate; Meowth ex trigger group 1.
        let fz = def("Fezandipiti ex").ability.unwrap();
        assert_eq!(fz.named_group_bit, Some(0));
        assert!(fz.requires_opp_ko_last_turn);
        let mw = def("Meowth ex").trigger.unwrap();
        assert_eq!(
            (mw.kind, mw.optional, mw.named_group_bit),
            (TriggerKind::OnBenchFromHand, true, Some(1))
        );
        // Budew: free 10 + 2-turn item lock.
        assert_eq!(atk("Budew", 0).cost, EnergyCost::FREE);
        // ACE SPEC flags.
        for n in ["Unfair Stamp", "Enriching Energy"] {
            assert!(def(n).is_ace_spec, "{n}");
        }
        assert!(!def("Special Red Card").is_ace_spec);
        // Special energy provisions.
        assert_eq!(
            (
                def("Telepathic Psychic Energy").energy_provides,
                def("Telepathic Psychic Energy").energy_amount
            ),
            (Element::Psychic, 1)
        );
        assert_eq!(
            (
                def("Enriching Energy").energy_provides,
                def("Enriching Energy").energy_amount
            ),
            (Element::Colorless, 1)
        );
        // Passives.
        assert_eq!(
            def("Air Balloon").passive,
            PassiveEffect::RetreatCostReduction { amount: 2 }
        );
        assert_eq!(
            def("Battle Cage").passive,
            PassiveEffect::PreventBenchCountersStadium
        );
        assert_eq!(
            def("Shaymin").passive,
            PassiveEffect::PreventBenchAttackDamageNonRuleBox
        );
        assert_eq!(
            def("Genesect").passive,
            PassiveEffect::LockOpponentAceSpecWhileToolAttached
        );
    }

    #[test]
    fn pinned_decks_expand_to_60_each_in_list_order() {
        let hedrick =
            parse_and_validate_standard_deck(WORLDS_2026_HEDRICK_DRAGAPULT_DECKLIST).unwrap();
        let cassiraga =
            parse_and_validate_standard_deck(WORLDS_2026_CASSIRAGA_ALAKAZAM_DECKLIST).unwrap();
        let p0 = resolved_deck_def_ids(&hedrick);
        let p1 = resolved_deck_def_ids(&cassiraga);
        assert_eq!((p0.len(), p1.len()), (60, 60));
        assert_eq!(p0[0], card_def_id("Dreepy").unwrap());
        assert_eq!(p1[0], card_def_id("Abra").unwrap());
        let (spec, _) = build_worlds_2026_match_spec();
        for (i, &d) in p0.iter().chain(p1.iter()).enumerate() {
            assert_eq!(spec.card_to_def[i], d);
        }
    }
}
