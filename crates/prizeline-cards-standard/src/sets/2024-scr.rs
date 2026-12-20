//! `SCR` — Stellar Crown: canonical printings, reprint aliases, and card authoring.

use super::shared::*;
use crate::author::{
    AbilityDraft, CardDraft, ability, attack, cost_c, cost_p, pick, plain_attack, trigger,
};
use prizeline_core::RelSeat::{Actor, Opponent};
use prizeline_core::bytecode::{DamageScale, HitKind, HostLockKind, TargetedHits, TopDeckRest};
use prizeline_core::predicates::{CardPred, Predicates, SlotPred};
use prizeline_core::spec::CostScope;
use prizeline_core::{
    BoardFilter, CardFilter, Condition, EffectKind, Element, EnergyCost, PassiveEffect, PickDest,
    PickZone, RelSeat, Stage, Supertype, TriggerKind,
};
use prizeline_dsl::{
    BuildError, ProgramBuilder,
    VerifyError,
};

define_set! {
    "SCR";
    prelude {
        use Element::{Darkness, Fighting, Fire, Grass, Lightning, Metal, Psychic, Water};
        use PickDest::ActorHand;
        use PickZone::Deck;
        use RelSeat::Actor;
        let fire_weak_creature = |retreat, evolves_from| CardDraft {
            weakness: Some(Element::Fire),
            retreat,
            evolves_from,
            ..CardDraft::default()
        };
        let leaf = EnergyCost::single(Grass, 1, 0);
        let water = EnergyCost::single(Water, 1, 0);
    }

    "12" basic("Applin", Grass, 40).cats(&[ActiveAttackDamage])
        .verified("One Grass unit pays for 20 damage."),
        reprints [("PRE", "9")]
    => creature(Fire, 1).attacks(vec![plain_attack(leaf, 20)?]);

    "14" stage2("Hydrapple ex", Grass, 330).ex().cats(&[ActiveAttackDamage, ContinuousStatModifier])
        .verified("Each copy can attach a basic Grass card from hand and heal the recipient by 30. The attack adds 30 per friendly Grass Energy unit to its base 30."),
        reprints [("PRE", "11"), ("SCR", "156"), ("SCR", "167")]
    => {
        let grass_card = CardFilter::BasicEnergyOfElement(Grass);
        CardDraft {
            ability: Some(ability(None, false, |b| {
                b.precondition(Condition::HasZoneMatching {
                    seat: Actor,
                    zone: PickZone::Hand,
                    filter: grass_card,
                    min: 1,
                })
                .attach_to_distinct_targets(
                    PickZone::Hand,
                    grass_card,
                    BoardFilter::Any,
                    1,
                    1,
                    0,
                    false,
                    30,
                );
            })?),
            attacks: vec![attack(cost_c(2), 30, |b| {
                b.deal_scaled_damage(
                    30,
                    30,
                    DamageScale::OwnBoardEnergyOfElement(Some(Grass)),
                    false,
                );
            })?],
            ..fire_weak_creature(3, Some("Dipplin"))
        }
    };

    "32" basic("Lapras ex", Water, 220).ex().tera()
        .cats(&[ActiveAttackDamage, TopDeckSplit, PreventBenchAttackDamage])
        .verified("Each Energy unit on the attacker contributes 40 damage. Its other attack inspects up to twenty cards, distributes chosen Energy among friendly creatures and shuffles the remainder back.")
    => creature(Metal, 2).attacks(vec![
        attack(water, 0, |b| {
            b.deal_scaled_damage(0, 40, DamageScale::HostEnergyOfElement(None), false);
        })?,
        attack(
            EnergyCost::triple(Water, 1, Psychic, 1, Metal, 1, 0),
            0,
            |b| {
                b.top_deck_pick_to(
                    20,
                    0,
                    20,
                    CardFilter::AnyEnergy,
                    TopDeckRest::ShuffleIntoDeck,
                    true,
                    PickDest::AttachToChosenActorSlots,
                );
            },
        )?,
    ]);

    "57" basic("Slowpoke", Psychic, 80).cats(&[DiscardRecovery, ActiveAttackDamage])
        .verified("Dangle Tail costs one Colorless and returns exactly one Pokemon from the attacker's discard to hand when any is there. Tackle costs Psychic plus Colorless for 30. Darkness weakness, Fighting resistance, retreat 2.")
    => creature(Darkness, 2).resist(Fighting).attacks(vec![
        attack(cost_c(1), 0, |b| {
            b.when(
                Condition::HasZoneMatching {
                    seat: Actor,
                    zone: PickZone::Discard,
                    filter: CardFilter::AnyCreature,
                    min: 1,
                },
                |b| {
                    pick(
                        b,
                        PickZone::Discard,
                        CardFilter::AnyCreature,
                        1,
                        1,
                        PickDest::ActorHand,
                        true,
                    );
                },
            );
        })?,
        plain_attack(EnergyCost::single(Psychic, 1, 1), 30)?,
    ]);

    "58" stage1("Slowking", Psychic, 120).cats(&[ActiveAttackDamage])
        .verified("Evolves from Slowpoke. Psychic plus Colorless discards the top card of the user's deck and, if it is a non-Rule Box creature, lets the user execute any printed attack on that discarded card (including copy attacks). Two Psychic plus Colorless deal 120.")
    => creature(Darkness, 3)
        .resist(Fighting)
        .evolves("Slowpoke")
        .attacks(vec![
            attack(EnergyCost::single(Psychic, 1, 1), 0, |b| {
                b.discard_top_deck(Actor, 1)
                    .copy_last_discarded_attack(CardFilter::NonRuleBoxCreature);
            })?,
            plain_attack(EnergyCost::single(Psychic, 2, 1), 120)?,
        ]);

    "63" basic("Comfey", Psychic, 70).cats(&[DrawCards, CoinFlipChance, ActiveAttackDamage])
        .verified("Basic Psychic, 70 HP, Metal weakness, retreat 1. One Psychic: both seats draw three. One Psychic: 20, or 40 on a heads flip.")
    => creature(Metal, 1).attacks(vec![
        attack(cost_p(), 0, |b| {
            b.draw(Actor, 3).draw(Opponent, 3);
        })?,
        attack(cost_p(), 20, |b| {
            b.coin_flip(
                |b| {
                    b.deal_active_damage(40);
                },
                |b| {
                    b.deal_active_damage(20);
                },
            );
        })?,
    ]);

    "81" basic("Riolu", Fighting, 70).cats(&[ActiveAttackDamage])
        .verified("Basic Fighting 70 HP, distinct from the MEG 76 and PRE 50 printings. Fighting plus Colorless attack for a flat 30. Weak Psychic, retreat 1.")
    => creature(Psychic, 1).attacks(vec![plain_attack(EnergyCost::single(Fighting, 1, 1), 30)?]);

    "106" basic("Duraludon", Metal, 130).cats(&[ActiveAttackDamage])
        .verified("Basic Metal 130 HP. One-Metal attack for a flat 30. Two Metal plus one Colorless attack for 80 plus 10 per damage counter already on the attacker. Weak Fire, resists Grass, retreat 2."),
        reprints [("PRE", "69")]
    => creature(Fire, 2).resist(Grass).attacks(vec![
        plain_attack(EnergyCost::single(Metal, 1, 0), 30)?,
        attack(EnergyCost::single(Metal, 2, 1), 80, |b| {
            b.deal_scaled_damage(80, 10, DamageScale::HostDamageCounters, false);
        })?,
    ]);

    "111" basic("Raging Bolt", Dragon, 130).traits(TRAIT_ANCIENT)
        .cats(&[BenchSnipeDamage, ActiveAttackDamage])
        .verified("Lightning plus Fighting deals 30 per Energy unit attached to the attacker to one chosen opposing creature (Weakness and Resistance only on the Active). Lightning, Fighting, and Colorless deal 130.")
    => no_weakness(3).attacks(vec![
        attack(EnergyCost::dual(Lightning, 1, Fighting, 1, 0), 0, |b| {
            b.targeted_hits(TargetedHits {
                seat: Opponent,
                filter: BoardFilter::Any,
                picks: 1,
                distinct: true,
                all_matching: false,
                per_slot_coin: false,
                base: 0,
                per_unit: 30,
                scale: DamageScale::HostEnergyOfElement(None),
                kind: HitKind::Damage {
                    apply_wr: true,
                    ignore_effects: false,
                },
            });
        })?,
        plain_attack(EnergyCost::dual(Lightning, 1, Fighting, 1, 1), 130)?,
    ]);

    "114" basic("Hoothoot", Colorless, 70).cats(&[CoinFlipChance, ActiveAttackDamage])
        .verified("Basic Colorless, 70 HP, Lightning weakness, Fighting resistance, retreat 1. One Colorless: three coins, ten damage per heads.")
    => creature(Lightning, 1)
        .resist(Fighting)
        .attacks(vec![attack(cost_c(1), 0, |b| {
            damage_per_heads(b, 3, 0, 10)
        })?]);

    "115" stage1("Noctowl", Colorless, 100)
        .cats(&[ReactiveTrigger, DeckSearchAndShuffle, ActiveAttackDamage])
        .verified("Stage 1 from Hoothoot, 100 HP, Lightning weakness, Fighting resistance, retreat 1. Optional evolve-from-hand trigger gated on a friendly Tera creature in play: find zero to two Trainers, show them, take them, randomize the deck. Two Colorless for 60."),
        reprints [("PRE", "78"), ("SVP", "141")]
    => creature(Lightning, 1)
        .resist(Fighting)
        .evolves("Hoothoot")
        .trigger(trigger(TriggerKind::OnEvolveFromHand, true, None, |b| {
            b.preconditions([
                Condition::HasBoardMatching {
                    seat: Actor,
                    filter: BoardFilter::Tera,
                },
                Condition::DeckNonEmpty(Actor),
            ]);
            pick(b, Deck, CardFilter::AnyTrainer, 0, 2, ActorHand, true);
            b.when(Condition::DeckNonEmpty(Actor), |b| {
                b.shuffle_deck(Actor);
            });
        })?)
        .attacks(vec![plain_attack(cost_c(2), 60)?]);

    "118" basic("Fan Rotom", Colorless, 70).cats(&[DeckSearchAndShuffle, ActiveAttackDamage])
        .verified("Basic Colorless, 70 HP, Lightning weakness, Fighting resistance, retreat 1. On its owner's first turn only, an Ability finds up to three Colorless creatures of any Stage with printed HP of 100 or less, shows them, takes them, and randomizes the deck; one such Ability per turn across copies. One Colorless deals 70, but only while a Stadium is in play."),
        reprints [("ASC", "171"), ("ASC", "250"), ("PRE", "85")]
    => CardDraft {
        with_predicates: Some(fan_rotom_ability),
        ..creature(Element::Lightning, 1)
            .resist(Element::Fighting)
            .attacks(vec![attack(
                EnergyCost::colorless(1),
                ASSAULT_LANDING,
                |b| {
                    b.when(Condition::StadiumInPlay, |b| {
                        b.deal_active_damage(ASSAULT_LANDING);
                    });
                },
            )?])
    };

    "119" basic("Bouffalant", Colorless, 100).cats(&[ContinuousStatModifier, ActiveAttackDamage])
        .verified("Basic Colorless, 100 HP, weak Fighting, retreat 2. While its owner has at least one other creature named Bouffalant in play (either printing), each of that owner's Basic Colorless creatures takes 60 less damage from opposing attacks after Weakness and Resistance; several copies reduce by 60 once. Three Colorless deal 130 and the attacker cannot attack during its owner's next turn. Equivalent printing: https://limitlesstcg.com/cards/SVP/136."),
        reprints [("SVP", "136")]
    => CardDraft {
        with_predicates: Some(curly_wall),
        ..creature(Element::Fighting, 2).attacks(vec![attack(cost_c(3), 130, |b| {
            b.deal_active_damage(130)
                .apply_host_lock(HostLockKind::CantAttack, UNTIL_END_OF_NEXT_OWN_TURN);
        })?])
    };

    "124" basic("Wooloo", Colorless, 70).cats(&[ActiveAttackDamage])
        .verified("Basic Colorless 70 HP. Two-Colorless attack for a flat 30, after which the attacker's player may choose to discard the Stadium in play. Weak Fighting, no Resistance, retreat 1.")
    => creature(Fighting, 1).attacks(vec![attack(cost_c(2), 30, |b| {
        b.deal_active_damage(30)
            .when(Condition::StadiumInPlay, |b| {
                let keep = b.declare_label();
                let discard = b.declare_label();
                let done = b.declare_label();
                b.choose_mode_to(&[keep, discard])
                    .bind_label(keep)
                    .jump_to(done)
                    .bind_label(discard)
                    .discard_stadium()
                    .bind_label(done);
            });
    })?]);

    "131" stadium("Area Zero Underdepths").cats(&[ContinuousStatModifier])
        .draft("Stadium: a player with a Tera Pokemon in play may have 8 Benched Pokemon; excess is discarded down to 5 when that stops applying"),
        reprints [("PRE", "94"), ("SCR", "174")]
    => passive(PassiveEffect::ExpandedBenchIfTeraInPlay { limit: 8 });

    "132" supporter("Briar").cats(&[PlayRestrictionLock])
        .verified_src(
            "https://limitlesstcg.com/cards/SCR/132; https://www.pokemon.com/uk/pokemon-tcg/pokemon-cards/series/sv07/163/",
            "Requires two opposing Prizes remaining. For this turn a friendly Tera attacker earns a bonus Prize when its damage knocks out the opposing Active. The attacker determines eligibility even when it borrows the attack.",
        ),
        reprints [("PRE", "100"), ("SCR", "163"), ("SCR", "171")]
    => trainer(|b| {
        b.precondition(Condition::OppPrizesEqual(2))
            .add_seat_lock(EffectKind::ExtraPrizeOnActiveKoIfTera, 1);
    })?;

    "133" supporter("Crispin").cats(&[DeckSearchAndShuffle])
        .draft("Search up to 2 different-type Basic Energy: 1 to hand, 1 attach"),
        reprints [("SCR", "133"), ("PRE", "105"), ("PRE", "171")]
    => trainer(|b| {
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
    })?;

    "135" item("Glass Trumpet").cats(&[DiscardRecovery])
        .verified("Item, playable only while its user has a Tera creature in play. Pick 1 or 2 different Benched Colorless creatures of the user and attach one Basic Energy card from the user's discard pile to each. Aliases ASC/189, ASC/260, PRE/110 checked identical."),
        reprints [("ASC", "189"), ("ASC", "260"), ("PRE", "110")]
    => trainer(|b| {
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
    })?;

    "136" stadium("Grand Tree").ace_spec().cats(&[DeckSearchAndShuffle])
        .verified("Once per player's turn, search for a Stage 1 for an eligible Basic. A successful evolution permits a second search for its Stage 2 on the same slot. Shuffle once at the end.")
    => stadium_draft(|b| {
        b.precondition(Condition::CanSearchAndEvolveFromDeck)
            .search_and_evolve_from_deck();
    })?;

    "137" tool("Gravity Gemstone").cats(&[ContinuousStatModifier])
        .verified("An attachment on either Active raises each Active's Retreat Cost by one Colorless Energy.")
    => passive(PassiveEffect::RetreatCostIncreaseWhileActive {
        amount: 1,
        both_actives: true,
    });

    "142" tool("Sparkling Crystal").ace_spec().cats(&[ContinuousStatModifier])
        .verified("ACE SPEC Tool. A Tera host's attacks need one fewer Energy of any type."),
        reprints [("PRE", "129")]
    => CardDraft::default().gated_passive(
        Some(Condition::HostMatches(BoardFilter::Tera)),
        PassiveEffect::AttackCostModifier {
            scope: CostScope::Host,
            colorless_delta: 0,
            any_type_reduction: 1,
            ignore_colorless: false,
        },
    );
}
const ASSAULT_LANDING: u16 = 70;

/// Global named once-per-turn group for every "Fan Call" Ability (bits 0, 1, 4, 9, 10 are taken).
pub(super) const FAN_CALL_GROUP_BIT: u8 = 11;

const FAN_CALL_MAX: u8 = 3;

const FAN_CALL_MAX_HP: u16 = 100;

/// Flip `coins_left` more coins, then deal `per_heads` for each heads seen (none on zero heads).
fn damage_per_heads(b: &mut ProgramBuilder, coins_left: u8, heads: u16, per_heads: u16) {
    if coins_left == 0 {
        if heads > 0 {
            b.deal_active_damage(heads * per_heads);
        }
        return;
    }
    b.coin_flip(
        |b| damage_per_heads(b, coins_left - 1, heads + 1, per_heads),
        |b| damage_per_heads(b, coins_left - 1, heads, per_heads),
    );
}

/// Colorless creature card of any Stage with printed HP at most 100.
fn fan_call_targets(predicates: &mut Predicates) -> Result<CardFilter, BuildError> {
    predicates
        .card(CardPred {
            supertype_mask: 1 << Supertype::Creature as u8,
            element: Some(Element::Colorless),
            max_hp: Some(FAN_CALL_MAX_HP),
            ..CardPred::default()
        })
        .map_err(|e| BuildError::Verify(VerifyError::InvalidPredicate(e)))
}

fn fan_rotom_ability(
    mut draft: CardDraft,
    predicates: &mut Predicates,
) -> Result<CardDraft, BuildError> {
    let targets = fan_call_targets(predicates)?;
    let mut b = ProgramBuilder::new();
    b.preconditions([Condition::FirstTurnOnly, Condition::DeckNonEmpty(Actor)])
        .pick_from_zone(
            Actor,
            PickZone::Deck,
            targets,
            0,
            FAN_CALL_MAX,
            false,
            PickDest::ActorHand,
            true,
        )
        .shuffle_deck(Actor);
    draft.ability = Some(AbilityDraft {
        named_group_bit: Some(FAN_CALL_GROUP_BIT),
        unlimited_per_turn: false,
        requires_opp_ko_last_turn: false,
        program: b.build_with_predicates(predicates)?,
    });
    Ok(draft)
}

/// Curly Wall: Basic Colorless allies take 60 less while another Bouffalant is in play.
fn curly_wall(draft: CardDraft, preds: &mut Predicates) -> Result<CardDraft, BuildError> {
    let basic_colorless = slot_pred(
        preds,
        SlotPred {
            stage_mask: 1 << Stage::Basic as u8,
            element: Some(Element::Colorless),
            ..SlotPred::default()
        },
    )?;
    let bouffalant = BoardFilter::HasSpecies(registry_species("Bouffalant"));
    Ok(draft.gated_passive(
        Some(Condition::BoardCountAtLeast {
            seat: Actor,
            filter: bouffalant,
            min: 2,
        }),
        PassiveEffect::DamageReductionForOwnBoardFilter {
            filter: basic_colorless,
            amount: 60,
        },
    ))
}
