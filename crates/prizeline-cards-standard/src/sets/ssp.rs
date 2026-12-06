//! `SSP` — Surging Sparks: canonical printings, reprint aliases, and card authoring.

use super::shared::{
    ANY_AMOUNT, BASIC, DURING_OPP_NEXT_TURN, checked, opp_has, passive, predicate_draft,
    predicated_trainer, slot_pred, trainer, trainer_draft,
};
use super::{CREATURE, ENERGY, TRAINER};
use crate::author::{CardDraft, attack, cost_c, cost_p, pick, plain_attack, prog, trigger};
use crate::traits::TRAIT_TERA;
use crate::{
    PrintingAlias, PrintingId, StandardCardEntry, alias, card_ref, resolve_printing, verified,
};
use prizeline_core::RelSeat::{Actor, Opponent};
use prizeline_core::bytecode::{DamageScale, HostLockKind, SlotTarget, TopDeckRest};
use prizeline_core::predicates::{Position as SlotPosition, Predicates, SlotPred};
use prizeline_core::{
    BoardFilter, COND_CONFUSED, CardDefId, CardFilter, Condition, Element, EnergyCost,
    PassiveEffect, PickDest, PickZone, RelSeat, Stage, TriggerKind,
};
use prizeline_dsl::{
    BuildError, CreatureStage, EffectCategory, ElementType, EnergyKind, TrainerKind,
};

pub(super) const ENTRIES: &[StandardCardEntry] = &[
    StandardCardEntry {
        canonical_name: "Victini",
        canonical_set: "SSP",
        canonical_number: "21",
        element: Some(ElementType::Fire),
        hp: 70,
        categories: &[
            EffectCategory::ContinuousStatModifier,
            EffectCategory::ActiveAttackDamage,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/SSP/21",
            "Each copy adds 10 before type modifiers when a friendly Fire Evolution hits the defending Active. Its own attack hits for 30.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Charcadet",
        canonical_set: "SSP",
        canonical_number: "32",
        element: Some(ElementType::Fire),
        hp: 70,
        categories: &[EffectCategory::ActiveAttackDamage],
        provenance: verified(
            "https://limitlesstcg.com/cards/SSP/32",
            "Will-O-Wisp hits for 20 with one Fire.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Ceruledge ex",
        canonical_set: "SSP",
        canonical_number: "36",
        stage: Some(CreatureStage::Stage1),
        element: Some(ElementType::Fire),
        hp: 270,
        prize_value: 2,
        trait_mask: TRAIT_TERA,
        has_rule_box: true,
        is_tera: true,
        categories: &[
            EffectCategory::PreventBenchAttackDamage,
            EffectCategory::ActiveAttackDamage,
            EffectCategory::EnergyRemoval,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/SSP/36",
            "Tera ex (two Prizes), shielded from all attack damage on the Bench. One Fire scores 30 plus 20 per Energy card in its owner's discard; Fire, Psychic and Metal score 280 and then strip every Energy off the attacker.",
        ),
        ..CREATURE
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
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Smoochum",
        canonical_set: "SSP",
        canonical_number: "75",
        element: Some(ElementType::Psychic),
        hp: 30,
        categories: &[EffectCategory::DeckSearchAndShuffle],
        provenance: verified(
            "https://limitlesstcg.com/cards/SSP/75",
            "Delightful Kiss requires no Energy. Select zero, one or two basic Psychic Energy from the deck for a single friendly benched recipient, then shuffle.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Latias ex",
        canonical_set: "SSP",
        canonical_number: "76",
        element: Some(ElementType::Psychic),
        hp: 210,
        prize_value: 2,
        has_rule_box: true,
        categories: &[
            EffectCategory::ContinuousStatModifier,
            EffectCategory::ActiveAttackDamage,
            EffectCategory::PlayRestrictionLock,
        ],
        provenance: card_ref(
            "limitless:SSP/76; official-rulebook-2026-02",
            "Owner's Basic Pokemon retreat for free; 200 damage then this Pokemon cannot attack on its owner's next turn",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Sylveon ex",
        canonical_set: "SSP",
        canonical_number: "86",
        stage: Some(CreatureStage::Stage1),
        element: Some(ElementType::Psychic),
        hp: 270,
        prize_value: 2,
        trait_mask: TRAIT_TERA,
        has_rule_box: true,
        is_tera: true,
        categories: &[
            EffectCategory::PreventBenchAttackDamage,
            EffectCategory::PlayRestrictionLock,
            EffectCategory::ActiveAttackDamage,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/SSP/86",
            "Stage 1 Psychic Tera ex from Eevee, 270 HP, Metal weakness, retreat 2. Psychic plus two Colorless deal 160 and the Defending creature's attacks deal 100 less, before Weakness and Resistance, next turn. Water, Lightning and Psychic shuffle two chosen opposing Benched creatures with their attachments into that deck, unless a friendly creature used this attack during the previous own turn.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Dedenne",
        canonical_set: "SSP",
        canonical_number: "87",
        element: Some(ElementType::Psychic),
        hp: 70,
        categories: &[
            EffectCategory::DiscardRecovery,
            EffectCategory::ActiveAttackDamage,
        ],
        provenance: card_ref(
            "limitless:SSP/87; official-rulebook-2026-02",
            "Attack recovering 1 Trainer from discard to hand + vanilla attack",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Passimian",
        canonical_set: "SSP",
        canonical_number: "111",
        element: Some(ElementType::Fighting),
        hp: 110,
        categories: &[EffectCategory::ActiveAttackDamage],
        provenance: verified(
            "limitless:SSP/111; official-rulebook-2026-02",
            "Basic Fighting, 110 HP, weak Psychic, retreat 1; [F][C] does 20 damage per Basic creature its owner has in play",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Deino",
        canonical_set: "SSP",
        canonical_number: "117",
        element: Some(ElementType::Darkness),
        hp: 70,
        categories: &[EffectCategory::ActiveAttackDamage],
        provenance: verified(
            "https://limitlesstcg.com/cards/SSP/117",
            "Stomp Off mills one opposing card. Bite hits for 20.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Zweilous",
        canonical_set: "SSP",
        canonical_number: "118",
        stage: Some(CreatureStage::Stage1),
        element: Some(ElementType::Darkness),
        hp: 100,
        categories: &[EffectCategory::ActiveAttackDamage],
        provenance: verified(
            "https://limitlesstcg.com/cards/SSP/118",
            "Stomp Off mills two opposing cards. Darkness Fang hits for 60.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Hydreigon ex",
        canonical_set: "SSP",
        canonical_number: "119",
        stage: Some(CreatureStage::Stage2),
        element: Some(ElementType::Darkness),
        hp: 330,
        prize_value: 2,
        trait_mask: TRAIT_TERA,
        has_rule_box: true,
        is_tera: true,
        categories: &[
            EffectCategory::ActiveAttackDamage,
            EffectCategory::BenchSnipeDamage,
            EffectCategory::PreventBenchAttackDamage,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/SSP/119",
            "The 200 hit mills three opposing cards. The other attack assigns 130 to the defender and 130 apiece to two distinct opposing Bench members, or as many as are present. Tera protects this creature from attack damage while Benched.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Archaludon ex",
        canonical_set: "SSP",
        canonical_number: "130",
        stage: Some(CreatureStage::Stage1),
        element: Some(ElementType::Metal),
        hp: 300,
        prize_value: 2,
        has_rule_box: true,
        categories: &[
            EffectCategory::ReactiveTrigger,
            EffectCategory::DiscardRecovery,
            EffectCategory::ActiveAttackDamage,
            EffectCategory::ContinuousStatModifier,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/SSP/130",
            "Evolution from hand permits attaching zero to two discarded basic Metal Energy, with a friendly Metal recipient chosen for each. Three Metal units pay for 220 and suppress the attacker's Weakness through the opponent's next turn.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Eevee",
        canonical_set: "SSP",
        canonical_number: "143",
        element: Some(ElementType::Colorless),
        hp: 50,
        categories: &[
            EffectCategory::ContinuousStatModifier,
            EffectCategory::ActiveAttackDamage,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/SSP/143",
            "Basic Colorless, 50 HP, Fighting weakness, retreat 1. While Active it may evolve on its owner's first turn or the turn it came into play. Two Colorless deal 30 and 10 to itself.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Slakoth",
        canonical_set: "SSP",
        canonical_number: "145",
        element: Some(ElementType::Colorless),
        hp: 60,
        categories: &[EffectCategory::PlayRestrictionLock],
        provenance: verified(
            "https://limitlesstcg.com/cards/SSP/145",
            "Take It Easy removes up to six damage counters from its user and prevents that user from retreating on its next turn. SSP 212 is the alternate art.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Vigoroth",
        canonical_set: "SSP",
        canonical_number: "146",
        stage: Some(CreatureStage::Stage1),
        element: Some(ElementType::Colorless),
        hp: 90,
        categories: &[EffectCategory::ActiveAttackDamage],
        provenance: verified(
            "https://limitlesstcg.com/cards/SSP/146",
            "Slakoth evolves into this Stage 1. Slashing Claw hits the opposing Active for 50 at a cost of two Colorless.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Slaking ex",
        canonical_set: "SSP",
        canonical_number: "147",
        stage: Some(CreatureStage::Stage2),
        element: Some(ElementType::Colorless),
        hp: 340,
        prize_value: 2,
        has_rule_box: true,
        categories: &[
            EffectCategory::PlayRestrictionLock,
            EffectCategory::ActiveAttackDamage,
            EffectCategory::EnergyRemoval,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/SSP/147",
            "Born to Slack restricts attacks to opponents with an ex or V on the field. Great Swing hits for 280, then the attacker discards one of its Energy. SSP 227 has the same mechanics.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Amulet of Hope",
        canonical_set: "SSP",
        canonical_number: "162",
        trainer_kind: Some(TrainerKind::Tool),
        is_ace_spec: true,
        categories: &[
            EffectCategory::ReactiveTrigger,
            EffectCategory::DeckSearchAndShuffle,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/SSP/162",
            "ACE SPEC Tool. When the holder is Knocked Out by damage from an opposing attack, its owner takes up to three cards of their choice from the deck into hand, then randomizes the deck.",
        ),
        ..TRAINER
    },
    StandardCardEntry {
        canonical_name: "Brilliant Blender",
        canonical_set: "SSP",
        canonical_number: "164",
        trainer_kind: Some(TrainerKind::Item),
        is_ace_spec: true,
        categories: &[EffectCategory::DeckSearchAndShuffle],
        provenance: verified(
            "https://limitlesstcg.com/cards/SSP/164",
            "ACE SPEC. Privately search the deck, send one through five chosen cards to the discard pile, then randomize the deck.",
        ),
        ..TRAINER
    },
    StandardCardEntry {
        canonical_name: "Clemont's Quick Wit",
        canonical_set: "SSP",
        canonical_number: "167",
        trainer_kind: Some(TrainerKind::Supporter),
        provenance: verified(
            "https://limitlesstcg.com/cards/SSP/167",
            "Remove up to 60 damage from every Lightning creature the user has in play; needs at least one damaged friendly Lightning creature.",
        ),
        ..TRAINER
    },
    StandardCardEntry {
        canonical_name: "Counter Gain",
        canonical_set: "SSP",
        canonical_number: "169",
        trainer_kind: Some(TrainerKind::Tool),
        categories: &[EffectCategory::ContinuousStatModifier],
        provenance: verified(
            "https://limitlesstcg.com/cards/SSP/169",
            "While its owner has strictly more Prize cards left than the opponent, the host's attacks need one fewer Colorless; typed requirements never shrink. Same mechanics: https://limitlesstcg.com/cards/SSP/249, https://limitlesstcg.com/cards/ASC/186, https://limitlesstcg.com/cards/ASC/259.",
        ),
        ..TRAINER
    },
    StandardCardEntry {
        canonical_name: "Cyrano",
        canonical_set: "SSP",
        canonical_number: "170",
        trainer_kind: Some(TrainerKind::Supporter),
        categories: &[EffectCategory::DeckSearchAndShuffle],
        provenance: card_ref(
            "limitless:SSP/170; official-rulebook-2026-02",
            "Search deck for up to 3 Pokemon ex to hand, then shuffle",
        ),
        ..TRAINER
    },
    StandardCardEntry {
        canonical_name: "Dusk Ball",
        canonical_set: "SSP",
        canonical_number: "175",
        trainer_kind: Some(TrainerKind::Item),
        categories: &[EffectCategory::DeckSearchAndShuffle],
        provenance: verified(
            "https://limitlesstcg.com/cards/SSP/175; official-rulebook-2026-02",
            "Item: inspect bottom 7 cards of deck, optionally move 1 creature to hand, and shuffle remaining cards back into deck",
        ),
        ..TRAINER
    },
    StandardCardEntry {
        canonical_name: "Gravity Mountain",
        canonical_set: "SSP",
        canonical_number: "177",
        trainer_kind: Some(TrainerKind::Stadium),
        categories: &[EffectCategory::ContinuousStatModifier],
        provenance: card_ref(
            "limitless:SSP/177; official-rulebook-2026-02",
            "Stadium: every Stage 2 creature in play (both sides) has -30 max HP",
        ),
        ..TRAINER
    },
    StandardCardEntry {
        canonical_name: "Lisia's Appeal",
        canonical_set: "SSP",
        canonical_number: "179",
        trainer_kind: Some(TrainerKind::Supporter),
        categories: &[
            EffectCategory::SwitchActive,
            EffectCategory::ApplySpecialCondition,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/SSP/179",
            "Needs a Basic on the opposing Bench. The user picks one to swap into the opposing Active spot; only if that swap happens does the new Active become Confused.",
        ),
        ..TRAINER
    },
    StandardCardEntry {
        canonical_name: "Lively Stadium",
        canonical_set: "SSP",
        canonical_number: "180",
        trainer_kind: Some(TrainerKind::Stadium),
        categories: &[EffectCategory::ContinuousStatModifier],
        provenance: verified(
            "https://limitlesstcg.com/cards/SSP/180",
            "While in play, every Basic creature on both sides has 30 more maximum HP.",
        ),
        ..TRAINER
    },
    StandardCardEntry {
        canonical_name: "Miracle Headset",
        canonical_set: "SSP",
        canonical_number: "183",
        trainer_kind: Some(TrainerKind::Item),
        is_ace_spec: true,
        categories: &[EffectCategory::DiscardRecovery],
        provenance: verified(
            "https://limitlesstcg.com/cards/SSP/183",
            "ACE SPEC. Return one or two Supporters from the public discard pile to hand; playable only while the discard holds a Supporter.",
        ),
        ..TRAINER
    },
    StandardCardEntry {
        canonical_name: "Precious Trolley",
        canonical_set: "SSP",
        canonical_number: "185",
        trainer_kind: Some(TrainerKind::Item),
        is_ace_spec: true,
        categories: &[EffectCategory::DeckSearchAndShuffle],
        provenance: card_ref(
            "https://limitlesstcg.com/cards/SSP/185",
            "Bench any number of Basics from the deck within available space, then randomize the remaining deck.",
        ),
        ..TRAINER
    },
    StandardCardEntry {
        canonical_name: "Surfer",
        canonical_set: "SSP",
        canonical_number: "187",
        trainer_kind: Some(TrainerKind::Supporter),
        categories: &[EffectCategory::SwitchActive, EffectCategory::DrawCards],
        provenance: verified(
            "https://limitlesstcg.com/cards/SSP/187",
            "Needs a friendly Benched creature. Swap the user's Active for a Benched creature they pick; only after that swap, draw until the hand holds five cards.",
        ),
        ..TRAINER
    },
    StandardCardEntry {
        canonical_name: "Tera Orb",
        canonical_set: "SSP",
        canonical_number: "189",
        trainer_kind: Some(TrainerKind::Item),
        categories: &[EffectCategory::DeckSearchAndShuffle],
        provenance: verified(
            "https://limitlesstcg.com/cards/SSP/189",
            "Item. Restricted search for at most one Tera creature, shown publicly and taken to hand, then the deck is randomized.",
        ),
        ..TRAINER
    },
    StandardCardEntry {
        canonical_name: "Tyme",
        canonical_set: "SSP",
        canonical_number: "190",
        trainer_kind: Some(TrainerKind::Supporter),
        categories: &[EffectCategory::DrawCards],
        provenance: verified(
            "https://limitlesstcg.com/cards/SSP/190",
            "Needs a creature card in hand. The user secretly sets one aside and names it; the opponent guesses its printed HP, then it is shown and kept in hand. A right guess lets the opponent draw four, a wrong one lets the user draw four.",
        ),
        ..TRAINER
    },
    StandardCardEntry {
        canonical_name: "Enriching Energy",
        canonical_set: "SSP",
        canonical_number: "191",
        energy_kind: Some(EnergyKind::Special),
        element: Some(ElementType::Colorless),
        is_ace_spec: true,
        categories: &[
            EffectCategory::SpecialEnergyAttachTrigger,
            EffectCategory::DrawCards,
        ],
        provenance: card_ref(
            "limitless:SSP/191; official-rulebook-2026-02",
            "ACE SPEC Special Energy; provides [C]; on attach from hand draw 4",
        ),
        ..ENERGY
    },
];

/// Functional reprints that resolve to a canonical printing in this set.
pub(super) const PRINTING_ALIASES: &[PrintingAlias] = &[
    alias("SVP", "152", "SSP", "56"),
    alias("SSP", "220", "SSP", "76"),
    alias("SSP", "239", "SSP", "76"),
    alias("PRE", "41", "SSP", "86"),
    alias("PRE", "156", "SSP", "86"),
    alias("SSP", "224", "SSP", "130"),
    alias("SSP", "241", "SSP", "130"),
    alias("PRE", "74", "SSP", "143"),
    alias("SVP", "173", "SSP", "143"),
    alias("SSP", "212", "SSP", "145"),
    alias("SSP", "227", "SSP", "147"),
    alias("SSP", "229", "SSP", "167"),
    alias("SSP", "243", "SSP", "167"),
    alias("ASC", "186", "SSP", "169"),
    alias("ASC", "259", "SSP", "169"),
    alias("SSP", "249", "SSP", "169"),
    alias("SSP", "230", "SSP", "170"),
    alias("SSP", "250", "SSP", "177"),
    alias("SSP", "234", "SSP", "179"),
    alias("SSP", "246", "SSP", "179"),
    alias("ASC", "200", "SSP", "187"),
    alias("ASC", "293", "SSP", "187"),
    alias("SSP", "235", "SSP", "187"),
    alias("PRE", "143", "SSP", "190"),
];

pub(super) fn author_card(entry: &StandardCardEntry) -> Option<Result<CardDraft, BuildError>> {
    use Element::{Darkness, Fighting, Fire, Grass, Lightning, Metal, Psychic, Water};
    use PickDest::{ActorBench, ActorDiscard, ActorHand};
    use PickZone::{Deck, Discard};
    use RelSeat::Actor;
    let fire = EnergyCost::single(Element::Fire, 1, 0);
    let build = || -> Result<Option<CardDraft>, BuildError> {
        Ok(Some(match entry.canonical_number {
            // Victini
            "21" => CardDraft {
                weakness: Some(Water),
                retreat: 1,
                passive: PassiveEffect::DamageBoostForBoardFilter {
                    filter: BoardFilter::EvolutionOfElement(Fire),
                    amount: 10,
                    non_stacking: false,
                    both_players: false,
                },
                attacks: vec![plain_attack(EnergyCost::single(Fire, 1, 1), 30)?],
                ..CardDraft::default()
            },
            // Charcadet
            "32" => CardDraft {
                retreat: 1,
                weakness: Some(Element::Water),
                attacks: vec![plain_attack(fire, 20)?],
                ..CardDraft::default()
            },
            // Ceruledge ex
            "36" => CardDraft {
                weakness: Some(Element::Water),
                retreat: 2,
                evolves_from: Some("Charcadet"),
                attacks: vec![
                    attack(EnergyCost::single(Fire, 1, 0), 30, |b| {
                        b.deal_scaled_damage(
                            30,
                            20,
                            DamageScale::ZoneCount(
                                RelSeat::Actor,
                                PickZone::Discard,
                                CardFilter::AnyEnergy,
                            ),
                            false,
                        );
                    })?,
                    attack(
                        EnergyCost::triple(Fire, 1, Psychic, 1, Metal, 1, 0),
                        280,
                        |b| {
                            b.deal_active_damage(280).move_host_energy(
                                0,
                                ANY_AMOUNT,
                                CardFilter::AnyEnergy,
                                false,
                                false,
                            );
                        },
                    )?,
                ],
                ..CardDraft::default()
            },
            // Chien-Pao
            "56" => CardDraft {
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
            // Smoochum
            "75" => CardDraft {
                weakness: Some(Darkness),
                resistance: Some(Fighting),
                attacks: vec![attack(cost_c(0), 0, |b| {
                    b.attach_all_to_one_chosen_slot(
                        CardFilter::BasicEnergyOfElement(Psychic),
                        2,
                        BoardFilter::BenchOnly,
                    );
                })?],
                ..CardDraft::default()
            },
            // Latias ex
            "76" => CardDraft {
                weakness: Some(Darkness),
                resistance: Some(Fighting),
                retreat: 2,
                passive: PassiveEffect::ZeroRetreatForBoardFilter {
                    filter: BoardFilter::Basic,
                    both_players: false,
                },
                // Lasting effects expire at the start of turn `now + turns_ahead`, so 3
                // spans the owner's next turn and is gone by the one after it.
                attacks: vec![attack(EnergyCost::single(Psychic, 2, 1), 200, |b| {
                    b.deal_active_damage(200)
                        .apply_host_lock(HostLockKind::CantAttack, 3);
                })?],
                ..CardDraft::default()
            },
            // Sylveon ex
            "86" => CardDraft {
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
                    attack(
                        EnergyCost::triple(Water, 1, Lightning, 1, Psychic, 1, 0),
                        0,
                        |b| {
                            b.precondition(Condition::AttackUnusedLastOwnTurn {
                                def: def_of("SSP", "86"),
                                slot: 1,
                            })
                            .bounce_slots(
                                Opponent,
                                BoardFilter::BenchOnly,
                                2,
                                false,
                                true,
                            );
                        },
                    )?,
                ],
                ..CardDraft::default()
            },
            // Dedenne
            "87" => CardDraft {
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
            // Passimian
            "111" => CardDraft {
                weakness: Some(Psychic),
                retreat: 1,
                attacks: vec![attack(EnergyCost::single(Fighting, 1, 1), 0, |b| {
                    b.deal_scaled_damage(
                        0,
                        20,
                        DamageScale::BoardCount(Actor, BoardFilter::Basic),
                        false,
                    );
                })?],
                ..CardDraft::default()
            },
            // Deino / Zweilous
            number @ ("117" | "118") => {
                let (retreat, base, mill, colorless, damage) = if number == "117" {
                    (1, None, 1, 1, 20)
                } else {
                    (2, Some("Deino"), 2, 2, 60)
                };
                CardDraft {
                    weakness: Some(Grass),
                    retreat,
                    evolves_from: base,
                    attacks: vec![
                        attack(EnergyCost::single(Darkness, 1, 0), 0, |b| {
                            b.discard_top_deck(Opponent, mill);
                        })?,
                        plain_attack(EnergyCost::single(Darkness, 1, colorless), damage)?,
                    ],
                    ..CardDraft::default()
                }
            }
            // Hydreigon ex
            "119" => CardDraft {
                evolves_from: Some("Zweilous"),
                weakness: Some(Grass),
                retreat: 3,
                attacks: vec![
                    attack(EnergyCost::single(Darkness, 1, 1), 200, |b| {
                        b.deal_active_damage(200).discard_top_deck(Opponent, 3);
                    })?,
                    attack(
                        EnergyCost::triple(Psychic, 1, Darkness, 1, Metal, 1, 1),
                        130,
                        |b| {
                            b.deal_active_damage(130).bench_snipe_filtered(
                                130,
                                BoardFilter::BenchOnly,
                                false,
                                2,
                            );
                        },
                    )?,
                ],
                ..CardDraft::default()
            },
            // Archaludon ex
            "130" => CardDraft {
                evolves_from: Some("Duraludon"),
                weakness: Some(Fire),
                resistance: Some(Grass),
                retreat: 2,
                trigger: Some(trigger(TriggerKind::OnEvolveFromHand, true, None, |b| {
                    let metal = CardFilter::BasicEnergyOfElement(Metal);
                    b.precondition(Condition::HasZoneMatching {
                        seat: Actor,
                        zone: PickZone::Discard,
                        filter: metal,
                        min: 1,
                    });
                    pick(
                        b,
                        PickZone::Discard,
                        metal,
                        0,
                        2,
                        PickDest::AttachToMatchingActorSlots(BoardFilter::HasElement(Metal)),
                        true,
                    );
                })?),
                attacks: vec![attack(EnergyCost::single(Metal, 3, 0), 220, |b| {
                    b.deal_active_damage(220)
                        .apply_host_lock(HostLockKind::NoWeakness, 2);
                })?],
                ..Default::default()
            },
            // Eevee
            "143" => CardDraft {
                weakness: Some(Fighting),
                retreat: 1,
                attacks: vec![attack(cost_c(2), 30, |b| {
                    b.deal_active_damage(30).self_attack_damage(10);
                })?],
                ..CardDraft::default()
            }
            .gated_passive(None, PassiveEffect::EvolveIgnoringTimingWhileActive),
            // Slakoth
            "145" => CardDraft {
                weakness: Some(Fighting),
                retreat: 2,
                attacks: vec![attack(cost_c(1), 0, |b| {
                    b.heal_active(60).apply_slot_lock(
                        SlotTarget::Host,
                        HostLockKind::CantRetreatOppActive,
                        3,
                    );
                })?],
                ..CardDraft::default()
            },
            // Vigoroth
            "146" => CardDraft {
                evolves_from: Some("Slakoth"),
                weakness: Some(Fighting),
                retreat: 2,
                attacks: vec![plain_attack(cost_c(2), 50)?],
                ..CardDraft::default()
            },
            // Slaking ex
            "147" => CardDraft {
                evolves_from: Some("Vigoroth"),
                weakness: Some(Fighting),
                retreat: 4,
                // The Standard pool's rule-box creatures are exactly its ex creatures.
                passive: PassiveEffect::RequireRelativeBoardCountToAttack {
                    seat: RelSeat::Opponent,
                    filter: BoardFilter::RuleBox,
                    min: 1,
                },
                attacks: vec![attack(cost_c(2), 280, |b| {
                    b.deal_active_damage(280).discard_host_energy_by_units(1);
                })?],
                ..CardDraft::default()
            },
            // Amulet of Hope
            "162" => CardDraft {
                trigger: Some(trigger(
                    TriggerKind::OnHostKnockedOutByOppAttack,
                    false,
                    None,
                    |b| {
                        b.pick_from_zone(
                            Actor,
                            PickZone::Deck,
                            CardFilter::Any,
                            1,
                            3,
                            false,
                            PickDest::ActorHand,
                            false,
                        )
                        .shuffle_deck(Actor);
                    },
                )?),
                ..CardDraft::default()
            },
            // Brilliant Blender
            "164" => trainer_draft(|b| {
                b.precondition(Condition::DeckNonEmpty(Actor));
                pick(b, Deck, CardFilter::Any, 1, 5, ActorDiscard, false);
                b.shuffle_deck(Actor);
            })?,
            // Clemont's Quick Wit
            "167" => CardDraft {
                with_predicates: Some(clemonts_quick_wit),
                ..CardDraft::default()
            },
            // Counter Gain
            "169" => passive(PassiveEffect::AttackCostReductionIfMorePrizes { colorless: 1 }),
            // Cyrano
            // Every Rule Box Pokemon legal under the 2026-02 Standard rotation is a
            // Pokemon ex, so the Rule Box filter selects exactly the printed targets.
            "170" => CardDraft {
                trainer: Some(prog(|b| {
                    b.precondition(Condition::DeckNonEmpty(Actor));
                    pick(
                        b,
                        PickZone::Deck,
                        CardFilter::RuleBoxCreature,
                        0,
                        3,
                        PickDest::ActorHand,
                        true,
                    );
                    b.shuffle_deck(Actor);
                })?),
                ..CardDraft::default()
            },
            // Dusk Ball
            "175" => CardDraft {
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
            // Gravity Mountain
            "177" => CardDraft {
                passive: PassiveEffect::Stage2HpModifierStadium { delta: -30 },
                ..CardDraft::default()
            },
            // Lisia's Appeal
            "179" => predicate_draft(lisias_appeal),
            // Lively Stadium
            "180" => CardDraft {
                passive: PassiveEffect::MaxHpModifierStadium {
                    filter: BoardFilter::Basic,
                    delta: 30,
                },
                ..CardDraft::default()
            },
            // Miracle Headset
            "183" => trainer_draft(|b| {
                b.precondition(Condition::HasZoneMatching {
                    seat: Actor,
                    zone: Discard,
                    filter: CardFilter::Supporter,
                    min: 1,
                });
                pick(b, Discard, CardFilter::Supporter, 1, 2, ActorHand, true);
            })?,
            // Precious Trolley
            "185" => trainer(|b| {
                b.preconditions([
                    Condition::DeckNonEmpty(Actor),
                    Condition::HasBenchSpace(Actor),
                ]);
                pick(b, Deck, BASIC, 0, 8, ActorBench, false);
                b.shuffle_deck(Actor);
            })?,
            // Surfer
            // Own-seat switches are never effect-shielded, so with a Benched creature the
            // swap always happens and the draw is never reached without it.
            "187" => trainer_draft(|b| {
                b.precondition(Condition::HasBenchCreature(Actor))
                    .switch_active(Actor)
                    .draw_until_hand_size(5);
            })?,
            // Tera Orb
            "189" => CardDraft {
                trainer: Some(prog(|b| {
                    b.precondition(Condition::DeckNonEmpty(Actor));
                    pick(
                        b,
                        Deck,
                        CardFilter::HasTrait(TRAIT_TERA),
                        0,
                        1,
                        ActorHand,
                        true,
                    );
                    b.when(Condition::DeckNonEmpty(Actor), |b| {
                        b.shuffle_deck(Actor);
                    });
                })?),
                ..CardDraft::default()
            },
            // Tyme
            // Official ruling: Tyme needs at least one creature card in hand.
            "190" => trainer_draft(|b| {
                b.precondition(Condition::HasZoneMatching {
                    seat: Actor,
                    zone: PickZone::Hand,
                    filter: CardFilter::AnyCreature,
                    min: 1,
                })
                .guess_hidden_stat()
                .if_else(
                    Condition::LastCountPositive,
                    |b| {
                        b.draw(Opponent, TYME_DRAW);
                    },
                    |b| {
                        b.draw(Actor, TYME_DRAW);
                    },
                );
            })?,
            // Enriching Energy
            "191" => CardDraft {
                trigger: Some(trigger(TriggerKind::OnAttachFromHand, false, None, |b| {
                    b.draw(Actor, 4);
                })?),
                ..CardDraft::default()
            },
            _ => return Ok(None),
        }))
    };
    build().transpose()
}

const TYME_DRAW: u8 = 4;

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

fn def_of(set: &str, number: &str) -> CardDefId {
    CardDefId(resolve_printing(&PrintingId::new(set, number)).expect("registered printing") as u16)
}

fn lisias_appeal(mut d: CardDraft, preds: &mut Predicates) -> Result<CardDraft, BuildError> {
    let benched_basic = slot_pred(
        preds,
        SlotPred {
            position: SlotPosition::Bench,
            stage_mask: 1 << Stage::Basic as u8,
            ..SlotPred::default()
        },
    )?;
    d.trainer = Some(checked(preds, |b| {
        b.precondition(opp_has(benched_basic))
            .switch_active_filtered(Opponent, Actor, BoardFilter::Basic);
        // `SwitchActiveFiltered` reports a completed swap through `last_count`.
        b.when(Condition::LastCountPositive, |b| {
            b.apply_condition(Opponent, COND_CONFUSED);
        });
    })?);
    Ok(d)
}
