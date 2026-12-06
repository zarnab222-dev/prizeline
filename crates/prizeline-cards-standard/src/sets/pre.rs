//! `PRE` — Prismatic Evolutions: canonical printings, reprint aliases, and card authoring.

use super::shared::{UNTIL_END_OF_NEXT_OWN_TURN, cost_f, trainer_draft};
use super::{CREATURE, TRAINER};
use crate::author::{
    CardDraft, ability, attack, cost_c, cost_p, pick, plain_attack, prog, trigger,
};
use crate::traits::{TRAIT_FESTIVAL, TRAIT_TERA};
use crate::{PrintingAlias, StandardCardEntry, alias, all_standard_cards, verified};
use prizeline_core::RelSeat::{Actor, Opponent};
use prizeline_core::bytecode::{DamageScale, HostLockKind, TopDeckRest};
use prizeline_core::{
    BoardFilter, COND_POISONED, CardFilter, Condition, Element, EnergyCost, MAX_BOARD_SLOTS,
    PassiveEffect, PickDest, PickZone, TriggerKind,
};
use prizeline_dsl::{
    BuildError, CreatureStage, EffectCategory, ElementType, ProgramBuilder, TrainerKind,
};

pub(super) const ENTRIES: &[StandardCardEntry] = &[
    StandardCardEntry {
        canonical_name: "Leafeon ex",
        canonical_set: "PRE",
        canonical_number: "6",
        stage: Some(CreatureStage::Stage1),
        element: Some(ElementType::Grass),
        hp: 270,
        prize_value: 2,
        trait_mask: TRAIT_TERA,
        has_rule_box: true,
        is_tera: true,
        categories: &[
            EffectCategory::PreventBenchAttackDamage,
            EffectCategory::ActiveAttackDamage,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/PRE/6",
            "Stage 1 Grass Tera ex from Eevee, 270 HP, Fire weakness, retreat 2. Grass plus one Colorless deal 60 per Energy attached across the opponent's whole board. Grass, Fire and Water deal 230 and heal 100 from each friendly Benched creature.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Flareon ex",
        canonical_set: "PRE",
        canonical_number: "14",
        stage: Some(CreatureStage::Stage1),
        element: Some(ElementType::Fire),
        hp: 270,
        prize_value: 2,
        trait_mask: TRAIT_TERA,
        has_rule_box: true,
        is_tera: true,
        categories: &[
            EffectCategory::PreventBenchAttackDamage,
            EffectCategory::DeckSearchAndShuffle,
            EffectCategory::ActiveAttackDamage,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/PRE/14",
            "Stage 1 Fire Tera ex from Eevee, 270 HP, Water weakness, retreat 2. Fire plus one Colorless deal 130, then up to two Basic Energy found in the deck go onto one friendly creature and the deck is shuffled. Fire, Water and Lightning deal 280 and the attacker cannot attack during its owner's next turn.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Seaking",
        canonical_set: "PRE",
        canonical_number: "21",
        stage: Some(CreatureStage::Stage1),
        element: Some(ElementType::Water),
        hp: 110,
        trait_mask: TRAIT_FESTIVAL,
        categories: &[
            EffectCategory::ActiveAttackDamage,
            EffectCategory::DrawCards,
            EffectCategory::ContinuousStatModifier,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/PRE/21",
            "Deals 60 and draws two. Festival Grounds permits a second attack, including after a defending replacement.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Duskull",
        canonical_set: "PRE",
        canonical_number: "35",
        element: Some(ElementType::Psychic),
        hp: 60,
        categories: &[
            EffectCategory::DiscardRecovery,
            EffectCategory::ActiveAttackDamage,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/PRE/35",
            "The first attack benches up to three copies of this species from the controller's discard. The second attack deals 30.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Dusclops",
        canonical_set: "PRE",
        canonical_number: "36",
        stage: Some(CreatureStage::Stage1),
        element: Some(ElementType::Psychic),
        hp: 90,
        categories: &[
            EffectCategory::PlaceDamageCounters,
            EffectCategory::ActiveAttackDamage,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/PRE/36",
            "Its once-per-turn ability places five counters on a single opposing creature and then KOs its host. Its attack deals 50.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Dusknoir",
        canonical_set: "PRE",
        canonical_number: "37",
        stage: Some(CreatureStage::Stage2),
        element: Some(ElementType::Psychic),
        hp: 160,
        categories: &[
            EffectCategory::PlaceDamageCounters,
            EffectCategory::ActiveAttackDamage,
            EffectCategory::PlayRestrictionLock,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/PRE/37",
            "Its once-per-turn ability places thirteen counters on a single opposing creature and then KOs its host. Its attack deals 150 and locks the defender's retreat for the next turn.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Riolu",
        canonical_set: "PRE",
        canonical_number: "50",
        element: Some(ElementType::Fighting),
        hp: 70,
        categories: &[
            EffectCategory::ActiveAttackDamage,
            EffectCategory::CoinFlipChance,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/PRE/50; official-rulebook-2026-02",
            "Basic Fighting 70 HP (distinct printing sharing species with MEG/76); [F] 10 + 20 on heads coin flip; weak Psychic, retreat 1",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Bloodmoon Ursaluna",
        canonical_set: "PRE",
        canonical_number: "54",
        element: Some(ElementType::Fighting),
        hp: 150,
        categories: &[
            EffectCategory::ReactiveTrigger,
            EffectCategory::ActiveAttackDamage,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/PRE/54",
            "Benching it from hand during its owner's turn optionally lets up to two Basic Fighting Energy cards attach from hand onto it without disclosing hidden hand contents before the choice. Its attack deals 100 plus 30 per damage counter on the opposing Active.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Eevee ex",
        canonical_set: "PRE",
        canonical_number: "75",
        element: Some(ElementType::Colorless),
        hp: 200,
        prize_value: 2,
        trait_mask: TRAIT_TERA,
        has_rule_box: true,
        is_tera: true,
        categories: &[
            EffectCategory::PreventBenchAttackDamage,
            EffectCategory::ActiveAttackDamage,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/PRE/75",
            "Basic Colorless Tera ex, 200 HP, Fighting weakness, retreat 1. Any ex that evolves from Eevee may evolve from it when played from hand, with normal timing. Fire, Water and Lightning deal 200.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Regigigas",
        canonical_set: "PRE",
        canonical_number: "86",
        element: Some(ElementType::Colorless),
        hp: 160,
        categories: &[EffectCategory::ActiveAttackDamage],
        provenance: verified(
            "https://limitlesstcg.com/cards/PRE/86",
            "Four Colorless pay for a 100-damage hit, increased to 330 against a Tera defender.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Binding Mochi",
        canonical_set: "PRE",
        canonical_number: "95",
        trainer_kind: Some(TrainerKind::Tool),
        categories: &[EffectCategory::ContinuousStatModifier],
        provenance: verified(
            "https://limitlesstcg.com/cards/PRE/95",
            "Poison on the holder adds 40 to its attack damage against the defending Active before type modifiers. The SFA/55 printing has the same effect (https://limitlesstcg.com/cards/SFA/55).",
        ),
        ..TRAINER
    },
    StandardCardEntry {
        canonical_name: "Janine's Secret Art",
        canonical_set: "PRE",
        canonical_number: "112",
        trainer_kind: Some(TrainerKind::Supporter),
        categories: &[
            EffectCategory::DeckSearchAndShuffle,
            EffectCategory::ApplySpecialCondition,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/PRE/112",
            "Supporter: pick up to 2 own Darkness creatures; each picked creature receives one basic Darkness Energy pulled from the deck, then shuffle; when the Active received Energy this way it becomes Poisoned. Reprints https://limitlesstcg.com/cards/SFA/59, https://limitlesstcg.com/cards/SFA/88 and https://limitlesstcg.com/cards/PRE/173 share this text.",
        ),
        ..TRAINER
    },
    StandardCardEntry {
        canonical_name: "Larry's Skill",
        canonical_set: "PRE",
        canonical_number: "115",
        trainer_kind: Some(TrainerKind::Supporter),
        categories: &[EffectCategory::DeckSearchAndShuffle],
        provenance: verified(
            "https://limitlesstcg.com/cards/PRE/115",
            "Discard the whole hand, then search the deck for up to one creature, one Supporter, and one Basic Energy, reveal them into the hand, and shuffle.",
        ),
        ..TRAINER
    },
    StandardCardEntry {
        canonical_name: "Max Rod",
        canonical_set: "PRE",
        canonical_number: "116",
        trainer_kind: Some(TrainerKind::Item),
        is_ace_spec: true,
        categories: &[EffectCategory::DiscardRecovery],
        provenance: verified(
            "https://limitlesstcg.com/cards/PRE/116",
            "ACE SPEC Item (rarity line on the official database entry https://www.pokemon.com/us/pokemon-tcg/pokemon-cards/series/sv8pt5/116/). Return one to five cards from your discard pile to hand, each a Pokémon or a Basic Energy in any mix; unplayable without at least one such card.",
        ),
        ..TRAINER
    },
    StandardCardEntry {
        canonical_name: "Roto-Stick",
        canonical_set: "PRE",
        canonical_number: "127",
        trainer_kind: Some(TrainerKind::Item),
        categories: &[EffectCategory::DeckSearchAndShuffle],
        provenance: verified(
            "https://limitlesstcg.com/cards/PRE/127",
            "Inspect the first four privately. Any Supporters the player keeps become public as they enter hand. Randomize the remaining deck.",
        ),
        ..TRAINER
    },
];

/// Functional reprints that resolve to a canonical printing in this set.
pub(super) const PRINTING_ALIASES: &[PrintingAlias] = &[
    alias("PRE", "144", "PRE", "6"),
    alias("PRE", "146", "PRE", "14"),
    alias("SFA", "18", "PRE", "35"),
    alias("SFA", "68", "PRE", "35"),
    alias("SFA", "19", "PRE", "36"),
    alias("SFA", "69", "PRE", "36"),
    alias("SFA", "20", "PRE", "37"),
    alias("SFA", "70", "PRE", "37"),
    alias("PRE", "167", "PRE", "75"),
    alias("SVP", "174", "PRE", "75"),
    alias("SFA", "55", "PRE", "95"),
    alias("PRE", "173", "PRE", "112"),
    alias("SFA", "59", "PRE", "112"),
    alias("SFA", "88", "PRE", "112"),
    alias("PRE", "139", "PRE", "115"),
];

pub(super) fn author_card(entry: &StandardCardEntry) -> Option<Result<CardDraft, BuildError>> {
    use Element::{Darkness, Fighting, Fire, Grass, Lightning, Psychic, Water};
    let rwl = EnergyCost::triple(Fire, 1, Water, 1, Lightning, 1, 0);
    let build = || -> Result<Option<CardDraft>, BuildError> {
        Ok(Some(match entry.canonical_number {
            // Leafeon ex
            "6" => CardDraft {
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
                    attack(
                        EnergyCost::triple(Grass, 1, Fire, 1, Water, 1, 0),
                        230,
                        |b| {
                            b.deal_active_damage(230)
                                .heal_board_filtered(BoardFilter::BenchOnly, 100);
                        },
                    )?,
                ],
                ..CardDraft::default()
            },
            // Flareon ex
            "14" => CardDraft {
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
            // Seaking
            "21" => CardDraft {
                evolves_from: Some("Goldeen"),
                weakness: Some(Lightning),
                retreat: 1,
                passive: PassiveEffect::AllowSecondAttackWhileConditionShieldStadium,
                attacks: vec![attack(cost_c(1), 60, |b| {
                    b.deal_active_damage(60).draw(Actor, 2);
                })?],
                ..CardDraft::default()
            },
            // Duskull
            "35" => CardDraft {
                weakness: Some(Darkness),
                resistance: Some(Fighting),
                retreat: 1,
                attacks: vec![
                    attack(cost_p(), 0, |b| {
                        pick(
                            b,
                            PickZone::Discard,
                            CardFilter::SameSpeciesAsSource,
                            0,
                            3,
                            PickDest::ActorBench,
                            false,
                        );
                    })?,
                    plain_attack(EnergyCost::single(Psychic, 2, 0), 30)?,
                ],
                ..CardDraft::default()
            },
            // Dusclops
            "36" => CardDraft {
                weakness: Some(Darkness),
                resistance: Some(Fighting),
                retreat: 2,
                evolves_from: Some("Duskull"),
                ability: Some(ability(None, false, |b| {
                    b.place_counters_on_chosen_opp_slot(5).self_ko_host();
                })?),
                attacks: vec![plain_attack(EnergyCost::single(Psychic, 2, 0), 50)?],
                ..CardDraft::default()
            },
            // Dusknoir
            "37" => CardDraft {
                weakness: Some(Darkness),
                resistance: Some(Fighting),
                retreat: 3,
                evolves_from: Some("Dusclops"),
                ability: Some(ability(None, false, |b| {
                    b.place_counters_on_chosen_opp_slot(13).self_ko_host();
                })?),
                attacks: vec![attack(EnergyCost::single(Psychic, 2, 1), 150, |b| {
                    b.deal_active_damage(150)
                        .apply_host_lock(HostLockKind::CantRetreatOppActive, 2);
                })?],
                ..CardDraft::default()
            },
            // Riolu
            "50" => CardDraft {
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
            // Bloodmoon Ursaluna
            "54" => CardDraft {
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
            // Eevee ex
            "75" => CardDraft {
                weakness: Some(Fighting),
                retreat: 1,
                evolution_alias: Some((species_of("Eevee"), CardFilter::RuleBoxCreature)),
                attacks: vec![plain_attack(rwl, 200)?],
                ..CardDraft::default()
            },
            // Regigigas
            "86" => CardDraft {
                weakness: Some(Fighting),
                retreat: 4,
                attacks: vec![attack(cost_c(4), 100, jewel_breaker)?],
                ..CardDraft::default()
            },
            // Binding Mochi
            "95" => CardDraft {
                passive: PassiveEffect::ActiveDamageBoostWhileCondition {
                    cond: Condition::HostHasCondition(COND_POISONED),
                    amount: 40,
                },
                ..CardDraft::default()
            },
            // Janine's Secret Art
            "112" => CardDraft {
                trainer: Some(prog(|b| {
                    let dark = BoardFilter::HasElement(Darkness);
                    b.preconditions([
                        Condition::DeckNonEmpty(Actor),
                        Condition::HasBoardMatching {
                            seat: Actor,
                            filter: dark,
                        },
                    ])
                    .search_attach_to_chosen_board(
                        dark,
                        Darkness,
                        2,
                        COND_POISONED,
                    );
                })?),
                ..CardDraft::default()
            },
            // Larry's Skill
            // Same gate as the other discard-your-hand Supporters: playable while either the
            // discard or the search can do something.
            "115" => trainer_draft(|b| {
                b.any_preconditions([
                    Condition::DeckNonEmpty(Actor),
                    Condition::HasHandDiscardable(1),
                ])
                .discard_hand_down_to(Actor, 0)
                .search_deck_triple_to_hand([
                    CardFilter::AnyCreature,
                    CardFilter::Supporter,
                    CardFilter::BasicEnergy,
                ]);
            })?,
            // Max Rod
            "116" => CardDraft {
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
                        5,
                        PickDest::ActorHand,
                        true,
                    );
                })?),
                ..CardDraft::default()
            },
            // Roto-Stick
            "127" => trainer_draft(|b| {
                // A nonempty deck still gets shuffled when all four inspected cards are kept.
                b.precondition(Condition::DeckNonEmpty(Actor))
                    .top_deck_pick_revealed(4, 0, 4, CardFilter::Supporter, TopDeckRest::Bottom)
                    .when(Condition::DeckNonEmpty(Actor), |b| {
                        b.shuffle_deck(Actor);
                    });
            })?,
            _ => return Ok(None),
        }))
    };
    build().transpose()
}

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

/// Species id the pool compiler assigns to `name` (first registration, one-based).
fn species_of(name: &str) -> u16 {
    let idx = all_standard_cards()
        .iter()
        .position(|e| e.canonical_name == name)
        .expect("registered species");
    idx as u16 + 1
}
