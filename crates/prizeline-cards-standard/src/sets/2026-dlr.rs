//! `DLR`: canonical printings, reprint aliases, and card authoring.

use super::shared::*;
use crate::author::{CardDraft, ability, attack, cost_c, pick, plain_attack, trigger};
use crate::traits::{TRAIT_LEGENDARY, TRAIT_MEGA};
use prizeline_core::RelSeat::Opponent;
use prizeline_core::bytecode::{DamageScale, TopDeckRest};
use prizeline_core::predicates::{Predicates, SlotPred};
use prizeline_core::{
    BoardFilter, COND_PARALYZED, CardFilter, Condition, Element, EnergyCost, PassiveEffect,
    PickDest, PickZone, RelSeat, TriggerKind,
};
use prizeline_dsl::{
    BuildError, VerifyError,
};

define_set! {
    "DLR";
    prelude {
        use Element::{Colorless, Fighting, Fire, Grass, Lightning, Water};
        use PickZone::{Deck, Hand};
        use RelSeat::Actor;
    }

    "4" basic("Cacnea", Grass, 70).cats(&[CoinFlipChance, ActiveAttackDamage])
        .verified("One Colorless deals a single hit of 20 on heads or 10 on tails.")
    => creature(Fire, 2).attacks(vec![attack(cost_c(1), 10, |b| {
        b.coin_flip(
            |b| {
                b.deal_active_damage(20);
            },
            |b| {
                b.deal_active_damage(10);
            },
        );
    })?]);

    "5" stage1("Cacturne", Grass, 130).cats(&[ActiveAttackDamage, BenchSnipeDamage])
        .verified("One Colorless deals 30 to a chosen enemy. One Grass deals 10 plus 50 per opposing creature with a functioning Ability.")
    => CardDraft {
        with_predicates: Some(cacturne_attacks),
        ..creature(Fire, 2).evolves("Cacnea")
    };

    "20" basic("Magmar", Fire, 90).cats(&[DeckSearchAndShuffle, ActiveAttackDamage])
        .verified("Basic Fire, 90 HP, weak Water, retreat 2. One Colorless searches the deck for up to 2 Basic Energy cards, reveals them, puts them into hand, and shuffles (nothing happens with an empty deck). Fire plus Colorless deals 30.")
    => creature(Water, 2).attacks(vec![
        attack(cost_c(1), 0, |b| {
            b.when(Condition::DeckNonEmpty(Actor), |b| {
                pick(b, Deck, CardFilter::BasicEnergy, 0, 2, PickDest::ActorHand, true);
                b.shuffle_deck(Actor);
            });
        })?,
        plain_attack(EnergyCost::single(Fire, 1, 1), 30)?,
    ]);

    "21" stage1("Magmortar", Fire, 140).cats(&[ActiveAttackDamage])
        .verified("Stage 1 Fire from Magmar, 140 HP, weak Water, retreat 3. Ability, once during its owner's turn per Magmortar: attach a Basic Fire Energy, a Basic Lightning Energy, or one of each from hand to the owner's Electivire and Magmortar in any combination (both may go to one creature). Two Fire plus Colorless deal 80. Equivalent printings: https://limitlesstcg.com/cards/MEP/112, https://limitlesstcg.com/cards/DLR/107."),
        reprints [("DLR", "107"), ("MEP", "112")]
    => creature(Water, 3)
        .evolves("Magmar")
        .ability(ability(None, false, |b| {
            let partners = PickDest::AttachToMatchingActorSlots(BoardFilter::TwoSpecies(
                registry_species("Electivire"),
                registry_species("Magmortar"),
            ));
            // One or two cards of distinct elements: Fire, Lightning, or one of each.
            let energy = CardFilter::BasicEnergyOfEitherElement(Fire, Lightning);
            b.precondition(Condition::HasZoneMatching {
                seat: Actor,
                zone: Hand,
                filter: energy,
                min: 1,
            })
            .pick_from_zone(Actor, Hand, energy, 1, 2, true, partners, false);
        })?)
        .attacks(vec![plain_attack(EnergyCost::single(Fire, 2, 1), 80)?]);

    "30" basic("Electabuzz", Lightning, 90).cats(&[DeckSearchAndShuffle, ActiveAttackDamage])
        .verified("Basic Lightning, 90 HP, weak Fighting, retreat 2. One Colorless searches the deck for up to 2 Basic creatures and puts them onto the Bench, then shuffles (nothing happens with an empty deck or a full Bench). Two Lightning plus Colorless deal 60.")
    => creature(Fighting, 2).attacks(vec![
        attack(cost_c(1), 0, |b| {
            b.when(Condition::DeckNonEmpty(Actor), |b| {
                b.when(Condition::HasBenchSpace(Actor), |b| {
                    pick(b, Deck, BASIC, 0, 2, PickDest::ActorBench, false);
                    b.shuffle_deck(Actor);
                });
            });
        })?,
        plain_attack(EnergyCost::single(Lightning, 2, 1), 60)?,
    ]);

    "31" stage1("Electivire", Lightning, 140)
        .cats(&[ActiveAttackDamage, CoinFlipChance, ApplySpecialCondition, EnergyRemoval])
        .verified("Stage 1 Lightning from Electabuzz, 140 HP, weak Fighting, retreat 3. Two Colorless deal 30, then heads Paralyzes the opposing Active. Two Lightning plus two Colorless discard any number of Basic Energy cards from the attacker (the attacker's choice, possibly zero) and deal 60 per discarded card. Equivalent printing: https://limitlesstcg.com/cards/DLR/108."),
        reprints [("DLR", "108")]
    => creature(Fighting, 3).evolves("Electabuzz").attacks(vec![
        attack(cost_c(2), 30, |b| {
            b.deal_active_damage(30).on_heads(|b| {
                b.apply_condition(Opponent, COND_PARALYZED);
            });
        })?,
        attack(EnergyCost::single(Lightning, 2, 2), 0, |b| {
            b.move_host_energy(0, VOLTAIC_HAMMER_MAX, CardFilter::BasicEnergy, false, false)
                .deal_scaled_damage(0, 60, DamageScale::LastCount, false);
        })?,
    ]);

    "53" basic("Groudon", Fighting, 150).cats(&[ActiveAttackDamage])
        .verified("Basic Fighting, 150 HP, weak Grass, retreat 4. Fighting plus Colorless deals 40. Two Fighting plus Colorless deal 100, or 270 while the Stadium in play has Legendary in its name. Equivalent printing: https://limitlesstcg.com/cards/DLR/111."),
        reprints [("DLR", "111")]
    => creature(Grass, 4).attacks(vec![
        plain_attack(EnergyCost::single(Fighting, 1, 1), 40)?,
        attack(EnergyCost::single(Fighting, 2, 1), 100, |b| {
            b.if_else(
                Condition::StadiumMatches(CardFilter::HasTrait(TRAIT_LEGENDARY)),
                |b| {
                    b.deal_active_damage(270);
                },
                |b| {
                    b.deal_active_damage(100);
                },
            );
        })?,
    ]);

    "80" basic("Azurill", Colorless, 30).cats(&[DeckSearchAndShuffle])
        .verified("The free attack fetches at most one Energy card of any kind from the deck onto a friendly Benched creature, then randomizes the deck. With no Bench no search or shuffle occurs. Equivalent printing: https://limitlesstcg.com/cards/DLR/115."),
        reprints [("DLR", "115")]
    => creature(Fighting, 0).attacks(vec![attack(EnergyCost::FREE, 0, |b| {
        let search = b.declare_label();
        let done = b.declare_label();
        b.jump_if_to(Condition::HasBenchCreature(Actor), search)
            .jump_to(done)
            .bind_label(search);
        pick(
            b,
            Deck,
            CardFilter::AnyEnergy,
            0,
            1,
            PickDest::AttachToMatchingActorSlots(BoardFilter::BenchOnly),
            false,
        );
        b.shuffle_deck(Actor).bind_label(done);
    })?]);

    "84" basic("Mega Rayquaza ex", Colorless, 280).mega_ex()
        .cats(&[ReactiveTrigger, TopDeckSplit, ActiveAttackDamage])
        .verified("Benching from hand offers a private four-card look. Attach at most one Basic Energy to the new arrival and randomize the remainder at deck bottom. Count Fire and Lightning Energy across the attacking side at 50 per unit. Same mechanics: https://limitlesstcg.com/cards/DLR/138 and https://limitlesstcg.com/cards/DLR/141."),
        reprints [("DLR", "138"), ("DLR", "141")]
    => creature(Lightning, 2)
        .resist(Fighting)
        .trigger(trigger(TriggerKind::OnBenchFromHand, true, None, |b| {
            b.precondition(Condition::DeckNonEmpty(Actor))
                .top_deck_pick_to(
                    4,
                    0,
                    1,
                    CardFilter::BasicEnergy,
                    TopDeckRest::ShuffleToBottom,
                    true,
                    PickDest::AttachToHost,
                );
        })?)
        .attacks(vec![attack(
            EnergyCost::dual(Fire, 1, Lightning, 1, 1),
            0,
            |b| {
                b.deal_scaled_damage(
                    0,
                    50,
                    DamageScale::OwnBoardEnergyOfTwoElements(Fire, Lightning),
                    false,
                );
            },
        )?]);

    "88" stage2("Talonflame ex", Colorless, 280).ex()
        .cats(&[ActiveAttackDamage, DeckSearchAndShuffle])
        .verified_src("https://limitlesstcg.com/cards/DLR/88; official-rulebook-2026-02", "Stage 2 Colorless ex 280 HP (2 prizes); may be benched directly from hand while owner has a Colorless Mega ex in play; [C][C] 150 + optional unrevealed search for up to 2 cards and shuffle; weak Lightning, resist Fighting, retreat 0"),
        reprints [("DLR", "124")]
    => CardDraft {
        hand_bench_condition: Some(Condition::HasBoardMatching {
            seat: Actor,
            filter: BoardFilter::HasTraitAndElement(TRAIT_MEGA, Colorless),
        }),
        ..creature(Lightning, 0)
            .resist(Fighting)
            .attacks(vec![attack(cost_c(2), 150, |b| {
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
            })?])
    };

    "89" supporter("Aarune").cats(&[DeckSearchAndShuffle])
        .verified("Supporter: look through the deck for up to 3 cards, each a Supporter or a Stadium in any mix, show them, add them to hand, and shuffle the deck. Aliases DLR/125, DLR/139 checked identical."),
        reprints [("DLR", "125"), ("DLR", "139")]
    => trainer(|b| {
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
    })?;

    "90" item("Adventure Lantern").cats(&[DeckSearchAndShuffle])
        .draft("Search deck for 1 Basic Fire Energy and 1 Basic Lightning Energy to hand, then shuffle"),
        reprints [("DLR", "126")]
    => trainer(|b| {
        b.precondition(Condition::DeckNonEmpty(Actor));
        for element in [Fire, Lightning] {
            pick(
                b,
                PickZone::Deck,
                CardFilter::BasicEnergyOfElement(element),
                0,
                1,
                PickDest::ActorHand,
                true,
            );
        }
        b.shuffle_deck(Actor);
    })?;

    "91" tool("Custom Vest").cats(&[ContinuousStatModifier])
        .verified("Subtract 60 after type adjustments when an opposing Mega hits a non-Mega wearer. Same mechanics: https://limitlesstcg.com/cards/DLR/127."),
        reprints [("DLR", "127")]
    => passive(PassiveEffect::DamageReductionFromTraitIfHostWithoutTrait {
        attacker_trait: TRAIT_MEGA,
        excluded_host_trait: TRAIT_MEGA,
        amount: 60,
    });

    "94" stadium("Legendary Pyroduct").traits(TRAIT_LEGENDARY).cats(&[PlayRestrictionLock])
        .verified("The left half pairs with DLR 95 in hand. The assembled Stadium suppresses Abilities on both players' Evolution creatures.")
    => CardDraft {
        is_combined_stadium: true,
        ..passive(PassiveEffect::LockAbilitiesByFilter {
            filter: BoardFilter::Evolution,
        })
    };

    "95" stadium("Legendary Pyroduct").traits(TRAIT_LEGENDARY).cats(&[PlayRestrictionLock])
        .verified("The right half pairs with DLR 94. They occupy one Stadium position and leave play together.")
    => CardDraft {
        is_combined_stadium: true,
        ..passive(PassiveEffect::LockAbilitiesByFilter {
            filter: BoardFilter::Evolution,
        })
    };

    "101" item("Tasty Rice Ball")
        .verified("The Active recovers 30 plus 30 for each earlier copy in its owner's discard. The resolving Item contributes only the base heal.")
    => trainer(|b| {
        b.precondition(Condition::OwnActiveMatches(BoardFilter::Damaged))
            .heal_active_per_discarded_copy(30, 30);
    })?;
}


/// Voltaic Hammer: the attacker picks any number of its Basic Energy cards (`u8::MAX` would
/// force discarding all of them).
const VOLTAIC_HAMMER_MAX: u8 = 60;

/// Cards Aarune may take from the deck.
const AARUNE_MAX_PICKS: u8 = 3;

fn cacturne_attacks(
    mut draft: CardDraft,
    predicates: &mut Predicates,
) -> Result<CardDraft, BuildError> {
    let abilities = predicates
        .slot(SlotPred {
            live_ability: Some(true),
            ..Default::default()
        })
        .map_err(VerifyError::InvalidPredicate)?;
    draft.attacks = vec![
        attack(cost_c(1), 30, |b| {
            b.bench_snipe_damage(30);
        })?,
        attack(EnergyCost::single(Element::Grass, 1, 0), 10, |b| {
            b.deal_scaled_damage(10, 50, DamageScale::BoardCount(Opponent, abilities), false);
        })?,
    ];
    Ok(draft)
}
