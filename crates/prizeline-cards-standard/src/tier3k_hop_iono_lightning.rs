//! Verified Standard printings for Hop, Iono, and Lightning decks.

use crate::author::{
    AbilityDraft, CardDraft, ability, attack, cost_c, pick, plain_attack, prog, trigger,
};
use crate::traits::{TRAIT_HOP, TRAIT_IONO, TRAIT_MEGA};
use crate::{CardProvenance, CardVerificationStatus, PrintingAlias, StandardCardEntry};
use prizeline_core::bytecode::HostLockKind;
use prizeline_core::{
    BoardFilter, CardFilter, Condition, Element, EnergyCost, PassiveEffect, PickDest, PickZone,
    RelSeat, TriggerKind,
};
use prizeline_dsl::{
    BuildError, CardSupertype, CreatureStage, EffectCategory, ElementType, RulingRef, TrainerKind,
};

/// Host-lock horizon that ends after the effect owner's next turn.
const UNTIL_END_OF_NEXT_OWN_TURN: u8 = 3;
/// Host-lock horizon that ends after the next opposing turn.
const THROUGH_NEXT_OPPOSING_TURN: u8 = 2;
const HOP_BOOST: u16 = 30;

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
        canonical_name: "Hop's Cramorant",
        canonical_set: "JTG",
        canonical_number: "138",
        element: Some(ElementType::Colorless),
        hp: 110,
        trait_mask: TRAIT_HOP,
        categories: &[EffectCategory::ActiveAttackDamage],
        provenance: verified(
            "https://limitlesstcg.com/cards/JTG/138",
            "Fickle Spitting deals 120 damage only when the opponent has three or four prizes left.",
        ),
        ..BASIC
    },
    StandardCardEntry {
        canonical_name: "Hop's Wooloo",
        canonical_set: "JTG",
        canonical_number: "135",
        element: Some(ElementType::Colorless),
        hp: 70,
        trait_mask: TRAIT_HOP,
        categories: &[EffectCategory::ActiveAttackDamage],
        provenance: verified(
            "https://limitlesstcg.com/cards/JTG/135",
            "Smash Kick costs three Colorless and hits the defender for 50.",
        ),
        ..BASIC
    },
    StandardCardEntry {
        canonical_name: "Hop's Dubwool",
        canonical_set: "JTG",
        canonical_number: "136",
        element: Some(ElementType::Colorless),
        hp: 120,
        trait_mask: TRAIT_HOP,
        stage: Some(CreatureStage::Stage1),
        categories: &[
            EffectCategory::ReactiveTrigger,
            EffectCategory::SwitchActive,
            EffectCategory::ActiveAttackDamage,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/JTG/136",
            "Defiant Horn lets the evolving player promote an opposing reserve when evolving from hand. Headbutt hits for 80.",
        ),
        ..BASIC
    },
    StandardCardEntry {
        canonical_name: "Hop's Phantump",
        canonical_set: "ASC",
        canonical_number: "95",
        element: Some(ElementType::Psychic),
        hp: 70,
        trait_mask: TRAIT_HOP,
        categories: &[
            EffectCategory::ActiveAttackDamage,
            EffectCategory::CoinFlipChance,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/ASC/95",
            "Splashing Dodge hits for 10. Heads shields the attacker against opposing attack damage and effects through the next opposing turn.",
        ),
        ..BASIC
    },
    StandardCardEntry {
        canonical_name: "Iono's Wattrel",
        canonical_set: "JTG",
        canonical_number: "54",
        element: Some(ElementType::Lightning),
        hp: 60,
        trait_mask: TRAIT_IONO,
        categories: &[
            EffectCategory::ActiveAttackDamage,
            EffectCategory::CoinFlipChance,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/JTG/54",
            "Quick Attack resolves one damage hit, 30 on heads or 10 on tails.",
        ),
        ..BASIC
    },
    StandardCardEntry {
        canonical_name: "Iono's Kilowattrel",
        canonical_set: "JTG",
        canonical_number: "55",
        element: Some(ElementType::Lightning),
        hp: 120,
        trait_mask: TRAIT_IONO,
        stage: Some(CreatureStage::Stage1),
        categories: &[
            EffectCategory::EnergyRemoval,
            EffectCategory::DrawCards,
            EffectCategory::ActiveAttackDamage,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/JTG/55",
            "Flashing Draw spends one Basic Lightning attached to its user to refill the hand to six. Each copy can use it once per turn. Mach Bolt hits for 70.",
        ),
        ..BASIC
    },
    StandardCardEntry {
        canonical_name: "Tynamo",
        canonical_set: "ASC",
        canonical_number: "59",
        element: Some(ElementType::Lightning),
        hp: 40,
        provenance: verified(
            "https://limitlesstcg.com/cards/ASC/59",
            "Hold Still removes one damage counter from the attacker.",
        ),
        ..BASIC
    },
    StandardCardEntry {
        canonical_name: "Eelektrik",
        canonical_set: "ASC",
        canonical_number: "60",
        element: Some(ElementType::Lightning),
        hp: 90,
        stage: Some(CreatureStage::Stage1),
        categories: &[
            EffectCategory::DiscardRecovery,
            EffectCategory::ActiveAttackDamage,
        ],
        provenance: verified(
            // The official Ascended Heroes Battle Pass deck guide confirms the Basic Energy restriction.
            // https://www.pokemon.com/us/features/pokemon-tcg-live-mega-evolution-ascended-heroes-battle-pass-deck-strategies
            "https://limitlesstcg.com/cards/ASC/60",
            "Dynamotor recovers one discarded Basic Lightning onto a friendly reserve. Each copy can activate once per turn. Electric Ball hits for 50.",
        ),
        ..BASIC
    },
    StandardCardEntry {
        canonical_name: "Electrike",
        canonical_set: "MEG",
        canonical_number: "49",
        element: Some(ElementType::Lightning),
        hp: 70,
        categories: &[EffectCategory::ActiveAttackDamage],
        provenance: verified(
            "https://limitlesstcg.com/cards/MEG/49",
            "Thunder Jolt hits the defender for 30 and deals 10 recoil to its user.",
        ),
        ..BASIC
    },
    StandardCardEntry {
        canonical_name: "Hop's Zacian ex",
        canonical_set: "JTG",
        canonical_number: "111",
        element: Some(ElementType::Metal),
        hp: 230,
        prize_value: 2,
        has_rule_box: true,
        trait_mask: TRAIT_HOP,
        categories: &[
            EffectCategory::ActiveAttackDamage,
            EffectCategory::BenchSnipeDamage,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/JTG/111",
            "Basic ex. The one-Colorless strike hits the defender for 30 and one opposing reserve for 30 without Weakness or Resistance. The three-Metal-plus-one strike hits for 240 and is unusable on the user's following turn.",
        ),
        ..BASIC
    },
    StandardCardEntry {
        canonical_name: "Hop's Snorlax",
        canonical_set: "JTG",
        canonical_number: "117",
        element: Some(ElementType::Colorless),
        hp: 150,
        trait_mask: TRAIT_HOP,
        categories: &[
            EffectCategory::ContinuousStatModifier,
            EffectCategory::ActiveAttackDamage,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/JTG/117",
            "Continuous ability: the owner's Hop's attackers add 30 against the opposing Active before Weakness and Resistance, and extra copies add nothing more. Three Colorless hits for 140 with 80 recoil.",
        ),
        ..BASIC
    },
    StandardCardEntry {
        canonical_name: "Hop's Bag",
        canonical_set: "JTG",
        canonical_number: "147",
        supertype: CardSupertype::Trainer,
        stage: None,
        trainer_kind: Some(TrainerKind::Item),
        categories: &[EffectCategory::DeckSearchAndShuffle],
        provenance: verified(
            "https://limitlesstcg.com/cards/JTG/147",
            "Item: bench zero to two Basic Hop's creatures found in the deck, then shuffle.",
        ),
        ..BASIC
    },
    StandardCardEntry {
        canonical_name: "Hop's Choice Band",
        canonical_set: "JTG",
        canonical_number: "148",
        supertype: CardSupertype::Trainer,
        stage: None,
        trainer_kind: Some(TrainerKind::Tool),
        categories: &[EffectCategory::ContinuousStatModifier],
        provenance: verified(
            "https://limitlesstcg.com/cards/JTG/148",
            "Tool: a Hop's host pays one fewer Colorless for its attacks and adds 30 against the opposing Active before Weakness and Resistance.",
        ),
        ..BASIC
    },
    StandardCardEntry {
        canonical_name: "Postwick",
        canonical_set: "JTG",
        canonical_number: "154",
        supertype: CardSupertype::Trainer,
        stage: None,
        trainer_kind: Some(TrainerKind::Stadium),
        categories: &[EffectCategory::ContinuousStatModifier],
        provenance: verified(
            "https://limitlesstcg.com/cards/JTG/154",
            "Stadium: every Hop's attacker on either side adds 30 against the opposing Active before Weakness and Resistance.",
        ),
        ..BASIC
    },
    StandardCardEntry {
        canonical_name: "Hop's Trevenant",
        canonical_set: "ASC",
        canonical_number: "96",
        element: Some(ElementType::Psychic),
        hp: 140,
        stage: Some(CreatureStage::Stage1),
        trait_mask: TRAIT_HOP,
        categories: &[
            EffectCategory::ActiveAttackDamage,
            EffectCategory::PlayRestrictionLock,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/ASC/96",
            "Stage 1 from Hop's Phantump. The one-Colorless attack hits for 30, or 130 when attack damage knocked out one of the user's Hop's creatures during the previous opposing turn. Psychic plus two Colorless hits for 90 and pins the defender in place through the next opposing turn.",
        ),
        ..BASIC
    },
    StandardCardEntry {
        canonical_name: "Mega Manectric ex",
        canonical_set: "MEG",
        canonical_number: "50",
        element: Some(ElementType::Lightning),
        hp: 330,
        stage: Some(CreatureStage::Stage1),
        prize_value: 3,
        has_rule_box: true,
        trait_mask: TRAIT_MEGA,
        categories: &[
            EffectCategory::ActiveAttackDamage,
            EffectCategory::EnergyRemoval,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/MEG/50",
            "Stage 1 Mega ex from Electrike. Two Lightning hits for 120 and blocks damage from Basic attackers to the user through the next opposing turn. Three Lightning hits for 200, or 330 when the attacker opts to discard every Energy on itself.",
        ),
        ..BASIC
    },
    StandardCardEntry {
        canonical_name: "Manectric",
        canonical_set: "PBL",
        canonical_number: "24",
        element: Some(ElementType::Lightning),
        hp: 120,
        stage: Some(CreatureStage::Stage1),
        categories: &[EffectCategory::ActiveAttackDamage],
        provenance: verified(
            "https://limitlesstcg.com/cards/PBL/24",
            "Stage 1 from Electrike. Two Lightning hits for 50 and blocks damage from Evolution attackers to the user through the next opposing turn. Three Lightning hits for 110, disregarding effects on the defender.",
        ),
        ..BASIC
    },
    StandardCardEntry {
        canonical_name: "Iono's Bellibolt ex",
        canonical_set: "JTG",
        canonical_number: "53",
        element: Some(ElementType::Lightning),
        hp: 280,
        stage: Some(CreatureStage::Stage1),
        prize_value: 2,
        has_rule_box: true,
        trait_mask: TRAIT_IONO,
        categories: &[EffectCategory::ActiveAttackDamage],
        provenance: verified(
            "https://limitlesstcg.com/cards/JTG/53",
            "Stage 1 ex from Iono's Tadbulb. Ability with no per-turn cap moves one Basic Lightning from hand onto any Iono's creature of the owner. Three Lightning plus one Colorless hits for 230 and the user cannot attack on its next turn.",
        ),
        ..BASIC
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

pub const PRINTING_ALIASES: &[PrintingAlias] = &[
    alias("ASC", "177", "JTG", "138"),
    alias("JTG", "170", "JTG", "135"),
    alias("ASC", "71", "JTG", "54"),
    alias("ASC", "231", "JTG", "54"),
    alias("SVP", "182", "JTG", "55"),
    alias("JTG", "163", "JTG", "55"),
    alias("ASC", "72", "JTG", "55"),
    alias("BLK", "30", "ASC", "59"),
    alias("BLK", "113", "ASC", "59"),
    alias("BLK", "31", "ASC", "60"),
    alias("BLK", "114", "ASC", "60"),
    alias("SVP", "193", "JTG", "111"),
    alias("JTG", "176", "JTG", "111"),
    alias("JTG", "186", "JTG", "111"),
    alias("SVP", "184", "JTG", "117"),
    alias("ASC", "237", "ASC", "96"),
    alias("MEG", "158", "MEG", "50"),
    alias("PBL", "89", "PBL", "24"),
    alias("SVP", "194", "JTG", "53"),
    alias("JTG", "172", "JTG", "53"),
    alias("JTG", "183", "JTG", "53"),
    alias("JTG", "188", "JTG", "53"),
    alias("ASC", "70", "JTG", "53"),
    alias("ASC", "279", "JTG", "53"),
];

const BASIC_LIGHTNING: CardFilter = CardFilter::BasicEnergyOfElement(Element::Lightning);

pub fn author_card(entry: &StandardCardEntry) -> Option<Result<CardDraft, BuildError>> {
    use Element::{Darkness, Fighting, Fire, Grass, Lightning, Metal, Psychic};
    use RelSeat::{Actor, Opponent};

    let build = || -> Result<Option<CardDraft>, BuildError> {
        Ok(Some(match (entry.canonical_set, entry.canonical_number) {
            ("JTG", "138") => CardDraft {
                weakness: Some(Lightning),
                resistance: Some(Fighting),
                retreat: 1,
                attacks: vec![attack(cost_c(1), 120, |b| {
                    let hit = b.declare_label();
                    b.jump_if_to(Condition::OppPrizesEqual(3), hit)
                        .jump_if_to(Condition::OppPrizesEqual(4), hit)
                        .halt()
                        .bind_label(hit)
                        .deal_active_damage(120);
                })?],
                ..CardDraft::default()
            },
            ("JTG", "135") => CardDraft {
                weakness: Some(Fighting),
                retreat: 1,
                attacks: vec![plain_attack(cost_c(3), 50)?],
                ..CardDraft::default()
            },
            ("JTG", "136") => CardDraft {
                weakness: Some(Fighting),
                retreat: 2,
                evolves_from: Some("Hop's Wooloo"),
                trigger: Some(trigger(TriggerKind::OnEvolveFromHand, true, None, |b| {
                    b.precondition(Condition::HasBenchCreature(Opponent))
                        .switch_active(Opponent);
                })?),
                attacks: vec![plain_attack(cost_c(3), 80)?],
                ..CardDraft::default()
            },
            ("ASC", "95") => CardDraft {
                weakness: Some(Darkness),
                resistance: Some(Fighting),
                retreat: 2,
                attacks: vec![attack(cost_c(1), 10, |b| {
                    b.deal_active_damage(10).on_heads(|b| {
                        b.apply_host_lock(HostLockKind::PreventDamageAndEffects, 2);
                    });
                })?],
                ..CardDraft::default()
            },
            ("JTG", "54") => CardDraft {
                weakness: Some(Lightning),
                resistance: Some(Fighting),
                retreat: 1,
                attacks: vec![attack(EnergyCost::single(Lightning, 1, 0), 10, |b| {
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
            ("JTG", "55") => CardDraft {
                weakness: Some(Lightning),
                resistance: Some(Fighting),
                retreat: 1,
                evolves_from: Some("Iono's Wattrel"),
                ability: Some(ability(None, false, |b| {
                    b.preconditions([
                        Condition::HostAttachedEnergyCardsAtLeast {
                            filter: BASIC_LIGHTNING,
                            min: 1,
                        },
                        Condition::HandSizeBelow(6),
                        Condition::DeckNonEmpty(Actor),
                    ])
                    .move_host_energy(1, 1, BASIC_LIGHTNING, false, false)
                    .draw_until_hand_size(6);
                })?),
                attacks: vec![plain_attack(EnergyCost::single(Lightning, 1, 2), 70)?],
                ..CardDraft::default()
            },
            ("ASC", "59") => CardDraft {
                weakness: Some(Fighting),
                attacks: vec![attack(cost_c(1), 0, |b| {
                    b.heal_active(10);
                })?],
                ..CardDraft::default()
            },
            ("ASC", "60") => CardDraft {
                weakness: Some(Fighting),
                retreat: 2,
                evolves_from: Some("Tynamo"),
                ability: Some(ability(None, false, |b| {
                    b.preconditions([
                        Condition::HasBenchCreature(Actor),
                        Condition::HasZoneMatching {
                            seat: Actor,
                            zone: PickZone::Discard,
                            filter: BASIC_LIGHTNING,
                            min: 1,
                        },
                    ]);
                    pick(
                        b,
                        PickZone::Discard,
                        BASIC_LIGHTNING,
                        1,
                        1,
                        PickDest::AttachToMatchingActorSlots(BoardFilter::BenchOnly),
                        false,
                    );
                })?),
                attacks: vec![plain_attack(EnergyCost::single(Lightning, 2, 1), 50)?],
                ..CardDraft::default()
            },
            ("MEG", "49") => CardDraft {
                weakness: Some(Fighting),
                retreat: 1,
                attacks: vec![attack(EnergyCost::single(Lightning, 1, 0), 30, |b| {
                    b.deal_active_damage(30).self_attack_damage(10);
                })?],
                ..CardDraft::default()
            },
            ("JTG", "111") => CardDraft {
                weakness: Some(Fire),
                resistance: Some(Grass),
                retreat: 2,
                attacks: vec![
                    attack(cost_c(1), 30, |b| {
                        b.bench_snipe_filtered(30, BoardFilter::BenchOnly, false, 1)
                            .deal_active_damage(30);
                    })?,
                    attack(EnergyCost::single(Metal, 3, 1), 240, |b| {
                        b.deal_active_damage(240).apply_host_lock(
                            HostLockKind::CantUseAttackSlot,
                            UNTIL_END_OF_NEXT_OWN_TURN,
                        );
                    })?,
                ],
                ..CardDraft::default()
            },
            ("JTG", "117") => CardDraft {
                weakness: Some(Fighting),
                retreat: 4,
                passive: PassiveEffect::DamageBoostForBoardFilter {
                    filter: BoardFilter::HasTrait(TRAIT_HOP),
                    amount: HOP_BOOST,
                    non_stacking: true,
                    both_players: false,
                },
                attacks: vec![attack(cost_c(3), 140, |b| {
                    b.deal_active_damage(140).self_attack_damage(80);
                })?],
                ..CardDraft::default()
            },
            ("JTG", "147") => CardDraft {
                trainer: Some(prog(|b| {
                    b.preconditions([
                        Condition::DeckNonEmpty(Actor),
                        Condition::HasBenchSpace(Actor),
                    ]);
                    pick(
                        b,
                        PickZone::Deck,
                        CardFilter::BasicCreatureWithTrait(TRAIT_HOP),
                        0,
                        2,
                        PickDest::ActorBench,
                        false,
                    );
                    b.shuffle_deck(Actor);
                })?),
                ..CardDraft::default()
            },
            ("JTG", "148") => CardDraft {
                passive: PassiveEffect::HostAttackModifiersForTrait {
                    trait_mask: TRAIT_HOP,
                    colorless: 1,
                    damage: HOP_BOOST,
                },
                ..CardDraft::default()
            },
            ("JTG", "154") => CardDraft {
                passive: PassiveEffect::DamageBoostForBoardFilter {
                    filter: BoardFilter::HasTrait(TRAIT_HOP),
                    amount: HOP_BOOST,
                    non_stacking: false,
                    both_players: true,
                },
                ..CardDraft::default()
            },
            ("ASC", "96") => CardDraft {
                weakness: Some(Darkness),
                resistance: Some(Fighting),
                retreat: 2,
                evolves_from: Some("Hop's Phantump"),
                attacks: vec![
                    attack(cost_c(1), 30, |b| {
                        b.if_else(
                            Condition::OppAttackDamageKoLastTurnWithTrait(TRAIT_HOP),
                            |b| {
                                b.deal_active_damage(130);
                            },
                            |b| {
                                b.deal_active_damage(30);
                            },
                        );
                    })?,
                    attack(EnergyCost::single(Psychic, 1, 2), 90, |b| {
                        b.deal_active_damage(90).apply_host_lock(
                            HostLockKind::CantRetreatOppActive,
                            THROUGH_NEXT_OPPOSING_TURN,
                        );
                    })?,
                ],
                ..CardDraft::default()
            },
            ("MEG", "50") => CardDraft {
                weakness: Some(Fighting),
                evolves_from: Some("Electrike"),
                attacks: vec![
                    attack(EnergyCost::single(Lightning, 2, 0), 120, |b| {
                        b.deal_active_damage(120).apply_host_lock(
                            HostLockKind::PreventDamageFromBasic,
                            THROUGH_NEXT_OPPOSING_TURN,
                        );
                    })?,
                    attack(EnergyCost::single(Lightning, 3, 0), 200, |b| {
                        let keep = b.declare_label();
                        let discard = b.declare_label();
                        let done = b.declare_label();
                        b.choose_mode_to(&[keep, discard])
                            .bind_label(keep)
                            .deal_active_damage(200)
                            .jump_to(done)
                            .bind_label(discard)
                            .deal_active_damage(330)
                            .move_host_energy(0, u8::MAX, CardFilter::AnyEnergy, false, false)
                            .bind_label(done);
                    })?,
                ],
                ..CardDraft::default()
            },
            ("PBL", "24") => CardDraft {
                weakness: Some(Fighting),
                retreat: 1,
                evolves_from: Some("Electrike"),
                attacks: vec![
                    attack(EnergyCost::single(Lightning, 2, 0), 50, |b| {
                        b.deal_active_damage(50).apply_host_lock(
                            HostLockKind::PreventDamageFromEvolution,
                            THROUGH_NEXT_OPPOSING_TURN,
                        );
                    })?,
                    attack(EnergyCost::single(Lightning, 3, 0), 110, |b| {
                        b.deal_active_damage_opts(110, true, true, true);
                    })?,
                ],
                ..CardDraft::default()
            },
            ("JTG", "53") => CardDraft {
                weakness: Some(Fighting),
                retreat: 2,
                evolves_from: Some("Iono's Tadbulb"),
                ability: Some(AbilityDraft {
                    unlimited_per_turn: true,
                    ..ability(None, false, |b| {
                        b.precondition(Condition::HasZoneMatching {
                            seat: Actor,
                            zone: PickZone::Hand,
                            filter: BASIC_LIGHTNING,
                            min: 1,
                        });
                        pick(
                            b,
                            PickZone::Hand,
                            BASIC_LIGHTNING,
                            1,
                            1,
                            PickDest::AttachToMatchingActorSlots(BoardFilter::HasTrait(TRAIT_IONO)),
                            true,
                        );
                    })?
                }),
                attacks: vec![attack(EnergyCost::single(Lightning, 3, 1), 230, |b| {
                    b.deal_active_damage(230)
                        .apply_host_lock(HostLockKind::CantAttack, UNTIL_END_OF_NEXT_OWN_TURN);
                })?],
                ..CardDraft::default()
            },
            _ => return Ok(None),
        }))
    };
    build().transpose()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        PrintingId, compile_standard_card_pool, resolve_printing, worlds_2026::card_def_id,
    };
    use prizeline_core::{
        Action, COND_CONFUSED, CardDefId, FormatConfig, MAX_BOARD_SLOTS, MatchSpec, MatchState,
        Phase, PlayerView, Seat, SettledBoardSlot, SettledMainSnapshot, active_slot,
    };
    use prizeline_dsl::{verify_program, verify_ruling_ref};

    const OPP: usize = active_slot(Seat::P1);
    const ATTACK: Action = Action::Attack { attack_idx: 0 };
    type Card = (CardDefId, i32);
    type Board<'a> = [SettledBoardSlot<'a>; MAX_BOARD_SLOTS];

    fn card(name: &str) -> Card {
        (card_def_id(name).unwrap(), 0)
    }
    fn slot<'a>(name: &str, energy: &'a [Card]) -> SettledBoardSlot<'a> {
        SettledBoardSlot {
            root: Some(card(name)),
            attached_energy: energy,
            turn_entered: 1,
            ..Default::default()
        }
    }
    fn board<'a>(name: &str, energy: &'a [Card]) -> Board<'a> {
        let mut slots = [SettledBoardSlot::default(); MAX_BOARD_SLOTS];
        slots[0] = slot(name, energy);
        slots[OPP] = slot("Mega Kangaskhan ex", &[]);
        slots
    }

    struct Game {
        spec: MatchSpec,
        state: MatchState,
    }

    impl Game {
        fn new(slots: &Board<'_>, hand: &[Card], discard: &[Card], opp_prizes: usize) -> Self {
            Self::with_extras(slots, hand, discard, opp_prizes, &[], None)
        }

        /// Like `new`, with `deck_top` on top of the first player's deck and an optional
        /// Stadium in play.
        fn with_extras(
            slots: &Board<'_>,
            hand: &[Card],
            discard: &[Card],
            opp_prizes: usize,
            deck_top: &[Card],
            stadium: Option<(Card, Seat)>,
        ) -> Self {
            let filler = card("Lightning Energy");
            let prizes = [filler; 6];
            // Keep taken prizes in the opponent's hand and pad each deck to 60 total cards.
            let hands = [hand, &prizes[opp_prizes..]];
            let remaining = [&prizes[..], &prizes[..opp_prizes]];
            let discards = [discard, &[]];
            let mut decks = [Vec::new(), Vec::new()];
            let mut piles = [Vec::new(), Vec::new()];
            for (seat, side) in slots.chunks(OPP).enumerate() {
                let in_play = side.iter().flat_map(|s| {
                    s.root
                        .iter()
                        .chain(s.under_evolutions)
                        .chain(s.attached_energy)
                        .chain(s.attached_tools)
                });
                let stadium_card = stadium
                    .filter(|&(_, owner)| owner as usize == seat)
                    .map(|(c, _)| c);
                decks[seat].extend(
                    in_play
                        .chain(hands[seat])
                        .chain(remaining[seat])
                        .chain(discards[seat])
                        .chain(stadium_card.iter())
                        .map(|c| c.0),
                );
                if seat == 0 {
                    decks[0].extend(deck_top.iter().map(|c| c.0));
                    piles[0].extend_from_slice(deck_top);
                }
                piles[seat].resize(piles[seat].len() + 60 - decks[seat].len(), filler);
                decks[seat].resize(60, filler.0);
            }
            let pool = compile_standard_card_pool().unwrap();
            let spec = MatchSpec::with_programs(
                FormatConfig::STANDARD_2026_02,
                pool.card_defs,
                pool.programs,
                &decks[0],
                &decks[1],
            )
            .unwrap();
            let snapshot = SettledMainSnapshot {
                turn: 3,
                run_seed: 0,
                episode_id: 0,
                first_seat: Seat::P0,
                active_seat: Seat::P0,
                flags: [0; 2],
                ability_group_used: [0; 2],
                bench_limit: [5; 2],
                effects: &[],
                stadium: stadium.map(|((def, ext), owner)| (def, ext, owner)),
                stadium_partner: None,
                second_attack_only: false,
                board_slots: slots,
                hand: hands,
                discard: discards,
                prizes: remaining,
                lost: [&[]; 2],
                deck: [&piles[0], &piles[1]],
            };
            let (state, _) = MatchState::from_settled_main_snapshot(&spec, &snapshot).unwrap();
            Self { spec, state }
        }

        fn act(&mut self, action: Action) {
            self.state.apply_action(&self.spec, action).unwrap();
            self.state.verify_invariants().unwrap();
        }
        fn flip(&mut self, heads: bool) {
            assert_eq!(self.state.phase(), Phase::AwaitChance);
            self.state
                .apply_chance(&self.spec, u16::from(heads))
                .unwrap();
            self.state.verify_invariants().unwrap();
        }
        fn view(&self) -> PlayerView {
            self.state.player_view(&self.spec, Seat::P0)
        }
        fn damage(&self, at: usize) -> u16 {
            self.view().board[at].as_ref().unwrap().damage
        }
        /// Legal actions of whichever seat currently decides.
        fn legal(&self) -> Vec<Action> {
            self.state.legal_actions(&self.spec).as_slice().to_vec()
        }
        fn shuffles(&mut self) {
            while self.state.phase() == Phase::AwaitChance {
                self.state.apply_chance(&self.spec, 0).unwrap();
                self.state.verify_invariants().unwrap();
            }
        }
    }

    #[test]
    fn printings_compile_verify_and_render_with_their_printed_stats() {
        use Element::{Colorless, Darkness, Fighting, Lightning, Psychic};
        let pool = compile_standard_card_pool().unwrap();
        let stats = [
            (
                "Hop's Cramorant",
                110,
                Colorless,
                Lightning,
                Some(Fighting),
                1,
                TRAIT_HOP,
                None,
                cost_c(1),
            ),
            (
                "Hop's Wooloo",
                70,
                Colorless,
                Fighting,
                None,
                1,
                TRAIT_HOP,
                None,
                cost_c(3),
            ),
            (
                "Hop's Dubwool",
                120,
                Colorless,
                Fighting,
                None,
                2,
                TRAIT_HOP,
                Some("Hop's Wooloo"),
                cost_c(3),
            ),
            (
                "Hop's Phantump",
                70,
                Psychic,
                Darkness,
                Some(Fighting),
                2,
                TRAIT_HOP,
                None,
                cost_c(1),
            ),
            (
                "Iono's Wattrel",
                60,
                Lightning,
                Lightning,
                Some(Fighting),
                1,
                TRAIT_IONO,
                None,
                EnergyCost::single(Lightning, 1, 0),
            ),
            (
                "Iono's Kilowattrel",
                120,
                Lightning,
                Lightning,
                Some(Fighting),
                1,
                TRAIT_IONO,
                Some("Iono's Wattrel"),
                EnergyCost::single(Lightning, 1, 2),
            ),
            (
                "Tynamo",
                40,
                Lightning,
                Fighting,
                None,
                0,
                0,
                None,
                cost_c(1),
            ),
            (
                "Eelektrik",
                90,
                Lightning,
                Fighting,
                None,
                2,
                0,
                Some("Tynamo"),
                EnergyCost::single(Lightning, 2, 1),
            ),
            (
                "Electrike",
                70,
                Lightning,
                Fighting,
                None,
                1,
                0,
                None,
                EnergyCost::single(Lightning, 1, 0),
            ),
        ];
        // The remaining printings carry rule boxes, Trainers, or two attacks and are
        // pinned by `m7b_printings_compile_with_their_printed_stats`.
        assert_eq!(ENTRIES.len(), stats.len() + M7B_PRINTINGS);
        for (entry, (name, hp, element, weakness, resistance, retreat, mask, base, cost)) in
            ENTRIES.iter().zip(stats)
        {
            assert_eq!(entry.canonical_name, name);
            assert_eq!(entry.provenance.status, CardVerificationStatus::Verified);
            let url = format!(
                "https://limitlesstcg.com/cards/{}/{}",
                entry.canonical_set, entry.canonical_number
            );
            assert_eq!(entry.provenance.ruling.source, url);
            verify_ruling_ref(&entry.provenance.ruling).unwrap();
            let idx = resolve_printing(&PrintingId::new(
                entry.canonical_set,
                entry.canonical_number,
            ))
            .unwrap();
            let def = &pool.card_defs[idx];
            assert_eq!(
                (
                    def.hp,
                    def.element,
                    def.weakness,
                    def.resistance,
                    def.retreat_cost,
                    def.trait_mask
                ),
                (hp, element, Some(weakness), resistance, retreat, mask)
            );
            assert_eq!(
                def.evolves_from_species,
                base.map(|n| pool.card_defs[card(n).0.0 as usize].species_id)
            );
            assert_eq!(
                def.stage,
                Some(if base.is_some() {
                    prizeline_core::Stage::Stage1
                } else {
                    prizeline_core::Stage::Basic
                })
            );
            assert_eq!(def.prize_value, 1);
            assert!(!def.has_rule_box);
            let attack = def.attacks[0].unwrap();
            assert_eq!(attack.cost, cost);
            assert!(def.attacks[1].is_none());
            for pid in attack
                .program
                .into_iter()
                .chain(def.ability.and_then(|a| a.program))
                .chain(def.trigger.map(|t| t.program))
            {
                verify_program(&pool.programs[pid.0 as usize]).unwrap();
            }
            let text = &pool.card_text[idx];
            assert!(text.contains(&format!("{hp} HP.")) && text.contains("Attack ["));
            assert_eq!(
                text.contains("Ability (once per turn)"),
                def.ability.is_some()
            );
            assert_eq!(text.contains("(optional)"), def.trigger.is_some());
        }
        for a in PRINTING_ALIASES {
            let canonical =
                resolve_printing(&PrintingId::new(a.canonical_set, a.canonical_number)).unwrap();
            assert_eq!(
                resolve_printing(&PrintingId::new(a.set, a.number)),
                Some(canonical)
            );
        }
    }

    #[test]
    fn cramorant_attack_is_always_declarable_and_hits_only_at_three_or_four_opposing_prizes() {
        let energy = [card("Lightning Energy")];
        for prizes in 1..=6 {
            let mut game = Game::new(&board("Hop's Cramorant", &energy), &[], &[], prizes);
            game.act(ATTACK);
            assert_eq!(
                game.damage(OPP),
                if matches!(prizes, 3 | 4) { 120 } else { 0 }
            );
            assert_eq!(game.state.active_seat(), Seat::P1);
        }
    }

    #[test]
    fn wooloo_attacks_and_dubwool_offers_the_evolving_player_a_bench_choice() {
        let energy = [card("Lightning Energy"); 3];
        let hand = [card("Hop's Dubwool")];
        let mut slots = board("Hop's Wooloo", &energy);
        let evolve = Action::Evolve {
            def_id: hand[0].0,
            slot: 0,
        };
        let mut solo = Game::new(&slots, &hand, &[], 6);
        solo.act(evolve);
        assert_eq!(solo.state.phase(), Phase::Main);
        solo.act(ATTACK);
        assert_eq!(solo.damage(OPP), 80);

        slots[OPP + 1] = slot("Tynamo", &[]);
        slots[OPP + 2] = slot("Electrike", &[]);
        let mut game = Game::new(&slots, &hand, &[], 6);
        game.act(ATTACK);
        assert_eq!(game.damage(OPP), 50);
        for accept in [false, true] {
            let mut game = Game::new(&slots, &hand, &[], 6);
            game.act(evolve);
            game.act(Action::ChooseCount {
                count: u8::from(accept),
            });
            if accept {
                let targets = [
                    Action::ChooseSlot {
                        slot: (OPP + 1) as u8,
                    },
                    Action::ChooseSlot {
                        slot: (OPP + 2) as u8,
                    },
                ];
                assert_eq!(game.view().legal_actions, targets);
                game.act(targets[1]);
            }
            let expected = if accept {
                "Electrike"
            } else {
                "Mega Kangaskhan ex"
            };
            assert_eq!(
                game.view().board[OPP].as_ref().unwrap().root_def,
                Some(card(expected).0)
            );
        }
    }

    #[test]
    fn phantump_coin_shields_damage_and_attack_effects_for_one_opposing_turn() {
        let energy = [card("Psychic Energy"); 2];
        let mut slots = board("Hop's Phantump", &energy[..1]);
        slots[OPP] = slot("Munkidori", &energy);
        for heads in [false, true] {
            let mut game = Game::new(&slots, &[], &[], 6);
            game.act(ATTACK);
            game.flip(heads);
            assert_eq!(game.damage(OPP), 10);
            game.act(ATTACK);
            assert_eq!(game.damage(0), if heads { 0 } else { 60 });
            assert_eq!(
                game.view().board[0].as_ref().unwrap().special_conditions,
                if heads { 0 } else { COND_CONFUSED }
            );
            if heads {
                game.act(Action::EndTurn);
                game.act(ATTACK);
                assert_eq!(game.damage(0), 60);
                assert_eq!(
                    game.view().board[0].as_ref().unwrap().special_conditions,
                    COND_CONFUSED
                );
            }
        }
    }

    #[test]
    fn wattrel_applies_weakness_once_to_the_result_of_quick_attack() {
        let energy = [card("Lightning Energy")];
        let mut slots = board("Iono's Wattrel", &energy);
        slots[OPP] = slot("Hop's Cramorant", &[]);
        for (heads, damage) in [(false, 20), (true, 60)] {
            let mut game = Game::new(&slots, &[], &[], 6);
            game.act(ATTACK);
            game.flip(heads);
            assert_eq!(game.damage(OPP), damage);
        }
    }

    #[test]
    fn flashing_draw_requires_drawable_cards_and_a_basic_lightning_on_the_user() {
        let energy = [card("Lightning Energy"); 3];
        let wrong = [card("Ignition Energy"), card("Fire Energy")];
        let base = [card("Iono's Wattrel")];
        let mut slots = board("Iono's Kilowattrel", &energy);
        slots[0].under_evolutions = &base;
        slots[1] = SettledBoardSlot {
            under_evolutions: &base,
            ..slot("Iono's Kilowattrel", &wrong)
        };
        let use_first = Action::UseAbility { slot: 0 };
        let use_second = Action::UseAbility { slot: 1 };
        let hand = [card("Fire Energy"); 6];
        let mut game = Game::new(&slots, &hand[..2], &[], 6);
        assert!(!game.view().legal_actions.contains(&use_second));
        game.act(use_first);
        let pay = Action::ChooseCardDef {
            def_id: energy[0].0,
        };
        assert_eq!(game.view().legal_actions, [pay]);
        game.act(pay);
        let view = game.view();
        assert_eq!(view.own_hand.len(), 6);
        assert_eq!(view.own_discard, [energy[0].0]);
        assert_eq!(view.board[0].as_ref().unwrap().attached_energy.len(), 2);
        game.act(Action::AttachEnergy {
            def_id: energy[0].0,
            slot: 1,
        });
        let legal = game.view().legal_actions;
        assert!(!legal.contains(&use_first) && legal.contains(&use_second));
        game.act(use_second);
        assert_eq!(game.view().legal_actions, [pay]);
        game.act(pay);
        assert_eq!(game.view().own_hand.len(), 6);
        assert_eq!(
            game.view().board[1].as_ref().unwrap().attached_energy.len(),
            2
        );

        let full = Game::new(&slots, &hand, &[], 6);
        assert!(!full.view().legal_actions.contains(&use_first));
        // Nine in play plus six prizes leaves 45 cards to put in discard.
        let empty = Game::new(&slots, &[], &[card("Fire Energy"); 45], 6);
        assert!(!empty.view().legal_actions.contains(&use_first));
        let mut attack = Game::new(&slots, &[], &[], 6);
        attack.act(ATTACK);
        assert_eq!(attack.damage(OPP), 70);
    }

    #[test]
    fn dynamotor_filters_the_discard_and_attaches_only_to_a_friendly_bench() {
        let energy = [card("Lightning Energy"); 3];
        let base = [card("Tynamo")];
        let mut slots = board("Eelektrik", &energy);
        slots[0].under_evolutions = &base;
        slots[OPP + 1] = slot("Electrike", &[]);
        let discard = [
            card("Fire Energy"),
            card("Ignition Energy"),
            energy[0],
            energy[0],
        ];
        let activate = Action::UseAbility { slot: 0 };
        let no_bench = Game::new(&slots, &[], &discard, 6);
        assert!(!no_bench.view().legal_actions.contains(&activate));
        slots[1] = SettledBoardSlot {
            under_evolutions: &base,
            ..slot("Eelektrik", &[])
        };
        slots[2] = slot("Electrike", &[]);
        let no_lightning = Game::new(&slots, &[], &discard[..2], 6);
        assert!(!no_lightning.view().legal_actions.contains(&activate));
        let mut game = Game::new(&slots, &[], &discard, 6);
        for (user, recipient) in [(0, 2), (1, 1)] {
            game.act(Action::UseAbility { slot: user });
            let pick = Action::ChooseCardDef {
                def_id: energy[0].0,
            };
            assert_eq!(game.view().legal_actions, [pick]);
            game.act(pick);
            let benches = [
                Action::ChooseSlot { slot: 1 },
                Action::ChooseSlot { slot: 2 },
            ];
            assert_eq!(game.view().legal_actions, benches);
            game.act(Action::ChooseSlot { slot: recipient });
            assert_eq!(
                game.view().board[recipient as usize]
                    .as_ref()
                    .unwrap()
                    .attached_energy,
                [energy[0].0]
            );
            assert!(!game.view().legal_actions.contains(&activate));
        }
        assert_eq!(game.view().own_discard.len(), 2);
        game.act(ATTACK);
        assert_eq!(game.damage(OPP), 50);
    }

    #[test]
    fn tynamo_heals_one_counter_from_itself_and_electrike_takes_recoil() {
        let energy = [card("Lightning Energy")];
        let mut slots = board("Tynamo", &energy);
        slots[1] = slot("Electrike", &[]);
        slots[1].damage = 20;
        for (before, after) in [(0, 0), (10, 0), (30, 20)] {
            slots[0].damage = before;
            let mut game = Game::new(&slots, &[], &[], 6);
            game.act(ATTACK);
            assert_eq!(
                (game.damage(0), game.damage(1), game.damage(OPP)),
                (after, 20, 0)
            );
        }

        slots[0] = slot("Electrike", &energy);
        slots[OPP] = slot("Hop's Cramorant", &[]);
        let mut game = Game::new(&slots, &[], &[], 6);
        game.act(ATTACK);
        assert_eq!((game.damage(OPP), game.damage(0)), (60, 10));
    }

    // ---- M7b printings -------------------------------------------------------------

    const M7B_PRINTINGS: usize = 9;
    const SECOND: Action = Action::Attack { attack_idx: 1 };

    fn metal() -> Card {
        let idx = resolve_printing(&PrintingId::new("MEE", "16")).unwrap();
        (CardDefId(idx as u16), 0)
    }
    fn evolved<'a>(name: &str, base: &'a [Card], energy: &'a [Card]) -> SettledBoardSlot<'a> {
        SettledBoardSlot {
            under_evolutions: base,
            ..slot(name, energy)
        }
    }
    fn choose_slot(slot: usize) -> Action {
        Action::ChooseSlot { slot: slot as u8 }
    }
    fn choose_card(name: &str) -> Action {
        Action::ChooseCardDef {
            def_id: card(name).0,
        }
    }
    impl Game {
        fn root(&self, at: usize) -> Option<CardDefId> {
            self.view().board[at].as_ref().and_then(|s| s.root_def)
        }
        /// Resolve prize picks, promotions, and shuffles with the first legal choice.
        fn settle(&mut self) {
            self.shuffles();
            while self.state.phase() != Phase::Main && self.state.outcome().is_none() {
                let first = self.legal()[0];
                self.act(first);
                self.shuffles();
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn assert_creature(
        pool: &crate::worlds_2026::CompiledCardPool,
        name: &str,
        hp: u16,
        element: Element,
        weakness: Element,
        resistance: Option<Element>,
        retreat: u8,
        prizes: u8,
        mask: u32,
        base: Option<&str>,
        costs: &[EnergyCost],
    ) {
        let def = &pool.card_defs[card(name).0.0 as usize];
        assert_eq!(
            (
                def.hp,
                def.element,
                def.weakness,
                def.resistance,
                def.retreat_cost,
                def.prize_value,
                def.has_rule_box,
                def.trait_mask,
            ),
            (
                hp,
                element,
                Some(weakness),
                resistance,
                retreat,
                prizes,
                prizes > 1,
                mask
            ),
            "{name}"
        );
        assert_eq!(
            def.stage,
            Some(if base.is_some() {
                prizeline_core::Stage::Stage1
            } else {
                prizeline_core::Stage::Basic
            }),
            "{name}"
        );
        assert_eq!(
            def.evolves_from_species,
            base.map(|n| pool.card_defs[card(n).0.0 as usize].species_id),
            "{name}"
        );
        let printed: Vec<_> = def.attacks.iter().flatten().map(|a| a.cost).collect();
        assert_eq!(printed, costs, "{name}");
    }

    #[test]
    fn m7b_printings_compile_with_their_printed_stats() {
        use Element::{Colorless, Darkness, Fighting, Fire, Grass, Lightning, Metal, Psychic};
        use prizeline_core::TrainerKind as Kind;
        let pool = compile_standard_card_pool().unwrap();
        let l = |n| EnergyCost::single(Lightning, n, 0);
        // (name, hp, element, weakness, resistance, retreat, prizes, traits, base, costs)
        type Row<'a> = (
            &'a str,
            u16,
            Element,
            Element,
            Option<Element>,
            u8,
            u8,
            u32,
            Option<&'a str>,
            Vec<EnergyCost>,
        );
        let rows: [Row<'_>; 7] = [
            (
                "Hop's Zacian ex",
                230,
                Metal,
                Fire,
                Some(Grass),
                2,
                2,
                TRAIT_HOP,
                None,
                vec![cost_c(1), EnergyCost::single(Metal, 3, 1)],
            ),
            (
                "Hop's Snorlax",
                150,
                Colorless,
                Fighting,
                None,
                4,
                1,
                TRAIT_HOP,
                None,
                vec![cost_c(3)],
            ),
            (
                "Hop's Trevenant",
                140,
                Psychic,
                Darkness,
                Some(Fighting),
                2,
                1,
                TRAIT_HOP,
                Some("Hop's Phantump"),
                vec![cost_c(1), EnergyCost::single(Psychic, 1, 2)],
            ),
            (
                "Mega Manectric ex",
                330,
                Lightning,
                Fighting,
                None,
                0,
                3,
                TRAIT_MEGA,
                Some("Electrike"),
                vec![l(2), l(3)],
            ),
            (
                "Manectric",
                120,
                Lightning,
                Fighting,
                None,
                1,
                1,
                0,
                Some("Electrike"),
                vec![l(2), l(3)],
            ),
            (
                "Iono's Bellibolt ex",
                280,
                Lightning,
                Fighting,
                None,
                2,
                2,
                TRAIT_IONO,
                Some("Iono's Tadbulb"),
                vec![EnergyCost::single(Lightning, 3, 1)],
            ),
            (
                "Hop's Phantump",
                70,
                Psychic,
                Darkness,
                Some(Fighting),
                2,
                1,
                TRAIT_HOP,
                None,
                vec![cost_c(1)],
            ),
        ];
        for (name, hp, element, weakness, resistance, retreat, prizes, mask, base, costs) in rows {
            assert_creature(
                &pool, name, hp, element, weakness, resistance, retreat, prizes, mask, base, &costs,
            );
        }
        let def = |name: &str| pool.card_defs[card(name).0.0 as usize];
        let hop_boost = |both_players: bool| PassiveEffect::DamageBoostForBoardFilter {
            filter: BoardFilter::HasTrait(TRAIT_HOP),
            amount: 30,
            non_stacking: !both_players,
            both_players,
        };
        assert_eq!(def("Hop's Snorlax").passive, hop_boost(false));
        assert_eq!(def("Postwick").passive, hop_boost(true));
        assert_eq!(
            def("Hop's Choice Band").passive,
            PassiveEffect::HostAttackModifiersForTrait {
                trait_mask: TRAIT_HOP,
                colorless: 1,
                damage: 30
            }
        );
        let streamer = def("Iono's Bellibolt ex").ability.unwrap();
        assert!(streamer.unlimited_per_turn && streamer.named_group_bit.is_none());
        for (name, kind) in [
            ("Hop's Bag", Kind::Item),
            ("Hop's Choice Band", Kind::Tool),
            ("Postwick", Kind::Stadium),
        ] {
            let d = def(name);
            assert_eq!(d.trainer_kind, Some(kind));
            assert_eq!(d.trainer_program.is_some(), kind == Kind::Item);
            assert!(d.attacks.iter().all(Option::is_none) && d.ability.is_none());
        }

        let fresh = &ENTRIES[ENTRIES.len() - M7B_PRINTINGS..];
        assert_eq!(fresh[0].canonical_name, "Hop's Zacian ex");
        for entry in fresh {
            assert_eq!(entry.provenance.status, CardVerificationStatus::Verified);
            let url = format!(
                "https://limitlesstcg.com/cards/{}/{}",
                entry.canonical_set, entry.canonical_number
            );
            assert_eq!(entry.provenance.ruling.source, url);
            verify_ruling_ref(&entry.provenance.ruling).unwrap();
            let idx = resolve_printing(&PrintingId::new(
                entry.canonical_set,
                entry.canonical_number,
            ))
            .unwrap();
            assert_eq!(card(entry.canonical_name).0.0 as usize, idx);
            let def = &pool.card_defs[idx];
            for pid in def
                .attacks
                .iter()
                .flatten()
                .filter_map(|a| a.program)
                .chain(def.ability.and_then(|a| a.program))
                .chain(def.trainer_program)
            {
                verify_program(&pool.programs[pid.0 as usize]).unwrap();
            }
            assert!(!pool.card_text[idx].is_empty());
        }
    }

    #[test]
    fn zacian_insta_strike_snipes_one_reserve_and_brave_slash_locks_only_itself() {
        let energy = [metal(), metal(), metal(), card("Lightning Energy")];
        let mut slots = board("Hop's Zacian ex", &energy);
        let mut lone = Game::new(&slots, &[], &[], 6);
        lone.act(ATTACK);
        assert_eq!(lone.damage(OPP), 30);
        assert_eq!(lone.state.active_seat(), Seat::P1);

        slots[OPP + 1] = slot("Tynamo", &[]);
        slots[OPP + 2] = slot("Electrike", &[]);
        let mut game = Game::new(&slots, &[], &[], 6);
        game.act(ATTACK);
        let targets = [choose_slot(OPP + 1), choose_slot(OPP + 2)];
        assert_eq!(game.legal(), targets);
        game.act(targets[1]);
        assert_eq!(
            (game.damage(OPP), game.damage(OPP + 1), game.damage(OPP + 2)),
            (30, 0, 30)
        );
        assert_eq!(game.state.active_seat(), Seat::P1);

        let mut slash = Game::new(&slots, &[], &[], 6);
        slash.act(SECOND);
        assert_eq!(slash.damage(OPP), 240);
        slash.act(Action::EndTurn);
        let legal = slash.legal();
        assert!(legal.contains(&ATTACK) && !legal.contains(&SECOND));
        slash.act(Action::EndTurn);
        slash.act(Action::EndTurn);
        assert!(slash.legal().contains(&SECOND));

        // The band waives Insta-Strike's lone Colorless and boosts only the Active hit.
        let band = [card("Hop's Choice Band")];
        slots[0] = SettledBoardSlot {
            attached_tools: &band,
            ..slot("Hop's Zacian ex", &[])
        };
        let mut banded = Game::new(&slots, &[], &[], 6);
        assert!(banded.legal().contains(&ATTACK));
        banded.act(ATTACK);
        banded.act(targets[0]);
        assert_eq!((banded.damage(OPP), banded.damage(OPP + 1)), (60, 30));
        let metals = [metal(); 3];
        slots[0].attached_energy = &metals;
        assert!(Game::new(&slots, &[], &[], 6).legal().contains(&SECOND));
        slots[0].attached_tools = &[];
        assert!(!Game::new(&slots, &[], &[], 6).legal().contains(&SECOND));
    }

    #[test]
    fn snorlax_adds_thirty_once_to_its_owners_hop_attacks_on_the_active() {
        let energy = [card("Lightning Energy"); 3];
        let snorlax = || slot("Hop's Snorlax", &[]);
        let mut slots = board("Hop's Wooloo", &energy);
        let hit = |slots: &Board<'_>| {
            let mut game = Game::new(slots, &[], &[], 6);
            game.act(ATTACK);
            game.damage(OPP)
        };
        assert_eq!(hit(&slots), 50);
        slots[OPP + 1] = snorlax();
        assert_eq!(hit(&slots), 50, "an opposing copy does not help");
        slots[1] = snorlax();
        assert_eq!(hit(&slots), 80);
        slots[2] = snorlax();
        assert_eq!(hit(&slots), 80, "a second copy does not stack");
        slots[0] = slot("Electrike", &energy[..1]);
        assert_eq!(hit(&slots), 30, "non-Hop attackers gain nothing");

        slots[0] = slot("Hop's Snorlax", &energy);
        let mut press = Game::new(&slots, &[], &[], 6);
        press.act(ATTACK);
        assert_eq!((press.damage(OPP), press.damage(0)), (170, 80));
    }

    #[test]
    fn postwick_boosts_hop_attackers_on_both_sides_and_stacks_with_snorlax() {
        let energy = [card("Lightning Energy"); 3];
        let postwick = card("Postwick");
        let mut slots = board("Hop's Wooloo", &energy);
        let hit = |slots: &Board<'_>, owner| {
            let mut game = Game::with_extras(slots, &[], &[], 6, &[], Some((postwick, owner)));
            game.act(ATTACK);
            game.damage(OPP)
        };
        assert_eq!(hit(&slots, Seat::P1), 80);
        slots[1] = slot("Hop's Snorlax", &[]);
        assert_eq!(hit(&slots, Seat::P0), 110);
        slots[0] = slot("Electrike", &energy[..1]);
        assert_eq!(hit(&slots, Seat::P0), 30);

        let mut played = Game::new(&board("Hop's Wooloo", &energy), &[postwick], &[], 6);
        played.act(Action::PlayTrainer { def_id: postwick.0 });
        assert_eq!(played.view().stadium, Some((postwick.0, Seat::P0)));
        played.act(ATTACK);
        assert_eq!(played.damage(OPP), 80);

        let mut slots = board("Mega Kangaskhan ex", &[]);
        slots[OPP] = slot("Hop's Wooloo", &energy);
        for (stadium, expected) in [(None, 50), (Some((postwick, Seat::P0)), 80)] {
            let mut game = Game::with_extras(&slots, &[], &[], 6, &[], stadium);
            game.act(Action::EndTurn);
            game.act(ATTACK);
            assert_eq!(game.damage(0), expected);
        }
    }

    #[test]
    fn choice_band_discounts_and_boosts_only_hop_hosts() {
        let energy = [card("Lightning Energy"); 2];
        let band = card("Hop's Choice Band");
        let mut game = Game::new(&board("Hop's Wooloo", &energy), &[band], &[], 6);
        assert!(!game.legal().contains(&ATTACK));
        game.act(Action::AttachTool {
            def_id: band.0,
            slot: 0,
        });
        assert!(game.legal().contains(&ATTACK));
        game.act(ATTACK);
        assert_eq!(game.damage(OPP), 80);

        let tools = [band];
        let mut slots = board("Electrike", &[]);
        slots[0].attached_tools = &tools;
        assert!(!Game::new(&slots, &[], &[], 6).legal().contains(&ATTACK));
        slots[0].attached_energy = &energy[..1];
        let mut plain = Game::new(&slots, &[], &[], 6);
        plain.act(ATTACK);
        assert_eq!(plain.damage(OPP), 30);

        slots[0] = SettledBoardSlot {
            attached_tools: &tools,
            ..slot("Hop's Wooloo", &energy)
        };
        slots[1] = slot("Hop's Snorlax", &[]);
        let mut stacked =
            Game::with_extras(&slots, &[], &[], 6, &[], Some((card("Postwick"), Seat::P1)));
        stacked.act(ATTACK);
        assert_eq!(stacked.damage(OPP), 140);
    }

    #[test]
    fn hops_bag_benches_up_to_two_basic_hop_creatures_from_the_deck() {
        let bag = card("Hop's Bag");
        let play = Action::PlayTrainer { def_id: bag.0 };
        let deck = [
            card("Hop's Dubwool"),
            card("Tynamo"),
            card("Hop's Wooloo"),
            card("Hop's Cramorant"),
            card("Hop's Snorlax"),
        ];
        let mut slots = board("Hop's Wooloo", &[]);
        let mut game = Game::with_extras(&slots, &[bag], &[], 6, &deck, None);
        game.act(play);
        let legal = game.legal();
        for name in ["Hop's Wooloo", "Hop's Cramorant", "Hop's Snorlax"] {
            assert!(legal.contains(&choose_card(name)), "{name}");
        }
        for name in ["Hop's Dubwool", "Tynamo"] {
            assert!(!legal.contains(&choose_card(name)), "{name}");
        }
        game.act(choose_card("Hop's Cramorant"));
        game.act(choose_card("Hop's Snorlax"));
        game.settle();
        let mut benched = [game.root(1), game.root(2)];
        benched.sort();
        let mut expected = [
            Some(card("Hop's Cramorant").0),
            Some(card("Hop's Snorlax").0),
        ];
        expected.sort();
        assert_eq!(benched, expected);
        assert_eq!(game.view().own_discard, [bag.0]);

        let mut none = Game::with_extras(&slots, &[bag], &[], 6, &deck, None);
        none.act(play);
        none.act(Action::Done);
        none.settle();
        assert_eq!(none.root(1), None);

        slots[1..=4].fill(slot("Tynamo", &[]));
        let mut last = Game::with_extras(&slots, &[bag], &[], 6, &deck, None);
        last.act(play);
        last.act(choose_card("Hop's Wooloo"));
        last.settle();
        assert_eq!(last.root(5), Some(card("Hop's Wooloo").0));
        slots[5] = slot("Tynamo", &[]);
        let full = Game::with_extras(&slots, &[bag], &[], 6, &deck, None);
        assert!(!full.legal().contains(&play));
    }

    #[test]
    fn trevenant_revenge_needs_a_hop_creature_knocked_out_by_attack_damage() {
        let phantump = [card("Hop's Phantump")];
        let electrike = [card("Electrike")];
        let one = [card("Lightning Energy")];
        let two = [card("Lightning Energy"); 2];
        for (fallen, revenge) in [("Hop's Wooloo", 130), ("Tynamo", 30)] {
            let mut slots = board(fallen, &[]);
            slots[1] = evolved("Hop's Trevenant", &phantump, &one);
            slots[OPP] = evolved("Mega Manectric ex", &electrike, &two);
            let mut game = Game::new(&slots, &[], &[], 6);
            game.act(Action::EndTurn);
            game.act(ATTACK);
            game.settle();
            assert_eq!(game.state.active_seat(), Seat::P0);
            assert_eq!(game.root(0), Some(card("Hop's Trevenant").0));
            game.act(ATTACK);
            assert_eq!(game.damage(OPP), revenge, "{fallen}");
            // The bonus only looks back at the immediately preceding opposing turn.
            game.act(Action::EndTurn);
            game.act(ATTACK);
            assert_eq!(game.damage(OPP), revenge + 30, "{fallen}");
        }

        let corner = [card("Psychic Energy"), one[0], one[0]];
        let three = [card("Lightning Energy"); 3];
        let mut slots = board("Hop's Trevenant", &corner);
        slots[0].under_evolutions = &phantump;
        slots[OPP] = slot("Mega Kangaskhan ex", &three);
        slots[OPP + 1] = slot("Tynamo", &[]);
        let retreat = Action::Retreat {
            bench_slot: (OPP + 1) as u8,
        };
        let mut game = Game::new(&slots, &[], &[], 6);
        game.act(ATTACK);
        assert_eq!(game.damage(OPP), 30);
        let mut game = Game::new(&slots, &[], &[], 6);
        game.act(SECOND);
        assert_eq!(game.damage(OPP), 90);
        assert!(!game.legal().contains(&retreat));
        game.act(Action::EndTurn);
        game.act(Action::EndTurn);
        assert!(game.legal().contains(&retreat));
    }

    #[test]
    fn mega_manectric_flash_ray_blocks_basic_attackers_and_blasting_discard_is_optional() {
        let electrike = [card("Electrike")];
        let phantump = [card("Hop's Phantump")];
        let three = [card("Lightning Energy"); 3];
        let mut slots = board("Mega Manectric ex", &three);
        slots[0].under_evolutions = &electrike;
        slots[OPP] = slot("Mega Kangaskhan ex", &three);
        let mut game = Game::new(&slots, &[], &[], 6);
        game.act(ATTACK);
        assert_eq!(game.damage(OPP), 120);
        game.act(ATTACK);
        game.flip(false);
        assert_eq!(game.damage(0), 0, "basic attacker blocked");
        game.act(Action::EndTurn);
        game.act(ATTACK);
        game.flip(false);
        assert_eq!(game.damage(0), 200, "shield lapses after one opposing turn");

        slots[OPP] = evolved("Hop's Trevenant", &phantump, &three[..1]);
        let mut game = Game::new(&slots, &[], &[], 6);
        game.act(ATTACK);
        game.act(ATTACK);
        assert_eq!(game.damage(0), 30, "evolution attacker unaffected");

        slots[OPP] = slot("Mega Kangaskhan ex", &[]);
        for discard in [false, true] {
            let mut game = Game::new(&slots, &[], &[], 6);
            game.act(SECOND);
            let modes = [
                Action::ChooseCount { count: 0 },
                Action::ChooseCount { count: 1 },
            ];
            assert_eq!(game.legal(), modes);
            game.act(modes[usize::from(discard)]);
            let view = game.view();
            if discard {
                assert_eq!(view.own_discard, [three[0].0; 3]);
                assert!(view.board[0].as_ref().unwrap().attached_energy.is_empty());
                assert_eq!(
                    view.opp_discard.first(),
                    Some(&card("Mega Kangaskhan ex").0)
                );
            } else {
                assert_eq!(game.damage(OPP), 200);
                assert_eq!(view.board[0].as_ref().unwrap().attached_energy.len(), 3);
                assert!(view.own_discard.is_empty());
            }
        }
    }

    #[test]
    fn manectric_barrier_blocks_evolution_attackers_and_sonic_edge_ignores_defender_effects() {
        let electrike = [card("Electrike")];
        let phantump = [card("Hop's Phantump")];
        let three = [card("Lightning Energy"); 3];
        let mut slots = board("Manectric", &three);
        slots[0].under_evolutions = &electrike;
        for (attacker, expected) in [
            (evolved("Hop's Trevenant", &phantump, &three[..1]), 0),
            (slot("Electrike", &three[..1]), 30),
        ] {
            slots[OPP] = attacker;
            let mut game = Game::new(&slots, &[], &[], 6);
            game.act(ATTACK);
            assert_eq!(game.damage(OPP), 50);
            game.act(ATTACK);
            assert_eq!(game.damage(0), expected);
        }

        slots[OPP] = evolved("Manectric", &electrike, &three);
        for (attack, expected) in [(ATTACK, 0), (SECOND, 110)] {
            let mut game = Game::new(&slots, &[], &[], 6);
            game.act(Action::EndTurn);
            game.act(ATTACK);
            assert_eq!(game.damage(0), 50);
            game.act(attack);
            assert_eq!(game.damage(OPP), expected);
        }
    }

    #[test]
    fn bellibolt_streamer_attaches_basic_lightning_to_iono_creatures_without_a_turn_cap() {
        let lightning = card("Lightning Energy");
        let fire = card("Fire Energy");
        let tadbulb = [card("Iono's Tadbulb")];
        let mut slots = board("Iono's Bellibolt ex", &[]);
        slots[0].under_evolutions = &tadbulb;
        slots[1] = slot("Iono's Wattrel", &[]);
        slots[2] = slot("Tynamo", &[]);
        let stream = Action::UseAbility { slot: 0 };
        let pick = Action::ChooseCardDef {
            def_id: lightning.0,
        };
        let mut game = Game::new(&slots, &[lightning, lightning, lightning, fire], &[], 6);
        for host in [1, 0, 1] {
            assert!(game.legal().contains(&stream));
            game.act(stream);
            assert_eq!(game.legal(), [pick]);
            game.act(pick);
            assert_eq!(game.legal(), [choose_slot(0), choose_slot(1)]);
            game.act(choose_slot(host));
        }
        let view = game.view();
        assert_eq!(view.own_hand, [fire.0]);
        let attached = |at: usize| view.board[at].as_ref().unwrap().attached_energy.len();
        assert_eq!((attached(0), attached(1), attached(2)), (1, 2, 0));
        let legal = game.legal();
        assert!(!legal.contains(&stream));
        assert!(legal.contains(&Action::AttachEnergy {
            def_id: fire.0,
            slot: 2
        }));

        let four = [lightning; 4];
        slots[0].attached_energy = &four;
        let mut bolt = Game::new(&slots, &[], &[], 6);
        bolt.act(ATTACK);
        assert_eq!(bolt.damage(OPP), 230);
        bolt.act(Action::EndTurn);
        assert!(!bolt.legal().contains(&ATTACK));
        bolt.act(Action::EndTurn);
        bolt.act(Action::EndTurn);
        assert!(bolt.legal().contains(&ATTACK));
    }
}
