//! `PBL`: canonical printings, reprint aliases, and card authoring.

use super::shared::*;
use crate::author::{CardDraft, attack, cost_c, cost_p, pick, plain_attack};
use crate::traits::TRAIT_HIDE_N_SNEAK;
use prizeline_core::RelSeat::{Actor, Opponent};
use prizeline_core::bytecode::{DamageScale, HostLockKind};
use prizeline_core::predicates::{Position as SlotPosition, Predicates, SlotPred};
use prizeline_core::spec::EnergyProvision;
use prizeline_core::{
    BoardFilter, COND_CONFUSED, CardFilter, Condition, Element, EnergyCost, PassiveEffect,
    PickDest, PickZone, RelSeat,
};
use prizeline_dsl::BuildError;

define_set! {
    "PBL";
    prelude {
        use Element::{Darkness, Fighting, Fire, Grass, Lightning, Metal, Psychic};
        use RelSeat::{Actor, Opponent};
        let fire = EnergyCost::single(Element::Fire, 1, 0);
    }

    "5" basic("Poltchageist", Grass, 30).traits(TRAIT_HIDE_N_SNEAK).cats(&[PlaceDamageCounters])
        .verified_src("limitless:PBL/5; official-rulebook-2026-02", "Basic Grass, 30 HP, weak Fire, free retreat; Hide 'n' Sneak prevents all effects of opposing attacks and Abilities done to it (damage is not an effect); [C] places 1 damage counter on the opponent's Active")
    => creature(Fire, 0)
        .passive(HIDE_N_SNEAK)
        .attacks(vec![attack(cost_c(1), 0, |b| {
            b.place_counters_on_seat_active(Opponent, 1);
        })?]);

    "6" stage1("Sinistcha", Grass, 60).traits(TRAIT_HIDE_N_SNEAK).cats(&[PlaceDamageCounters])
        .verified_src("limitless:PBL/6; official-rulebook-2026-02", "Stage 1 Grass (from Poltchageist), 60 HP, weak Fire, retreat 1; Hide 'n' Sneak; [C] places 4 damage counters on each of the opponent's creatures if its owner has 6 or more creatures with Hide 'n' Sneak in the discard pile (threshold, not scaling)")
    => creature(Fire, 1)
        .evolves("Poltchageist")
        .passive(HIDE_N_SNEAK)
        .attacks(vec![attack(cost_c(1), 0, |b| {
            b.when(SIX_HIDE_N_SNEAK_IN_DISCARD, |b| {
                b.place_counters_on_each_opp_slot(4);
            });
        })?]);

    "11" basic("Charcadet", Fire, 80).cats(&[ActiveAttackDamage, CoinFlipChance])
        .verified("Best Punch hits for 40 on heads and has no effect on tails.")
    => creature(Element::Water, 2).attacks(vec![attack(fire, 40, |b| {
        b.on_heads(|b| {
            b.deal_active_damage(40);
        });
    })?]);

    "13" basic("Goldeen", Water, 70).cats(&[ActiveAttackDamage])
        .verified("Two Colorless pay for a 30-damage attack.")
    => creature(Lightning, 1).attacks(vec![plain_attack(cost_c(2), 30)?]);

    "23" basic("Electrike", Lightning, 70).cats(&[DrawCards, ActiveAttackDamage])
        .verified("Collect draws one for a Lightning. Tackle hits for 30 with two Lightning.")
    => creature(Fighting, 1).attacks(vec![
        attack(EnergyCost::single(Lightning, 1, 0), 0, |b| {
            b.draw(Actor, 1);
        })?,
        plain_attack(EnergyCost::single(Lightning, 2, 0), 30)?,
    ]);

    "24" stage1("Manectric", Lightning, 120).cats(&[ActiveAttackDamage])
        .verified("Stage 1 from Electrike. Two Lightning hits for 50 and blocks damage from Evolution attackers to the user through the next opposing turn. Three Lightning hits for 110, disregarding effects on the defender."),
        reprints [("PBL", "89")]
    => creature(Fighting, 1).evolves("Electrike").attacks(vec![
        attack(EnergyCost::single(Lightning, 2, 0), 50, |b| {
            b.deal_active_damage(50).apply_host_lock(
                HostLockKind::PreventDamageFromEvolution,
                DURING_OPP_NEXT_TURN,
            );
        })?,
        attack(EnergyCost::single(Lightning, 3, 0), 110, |b| {
            b.deal_active_damage_opts(110, true, true, true);
        })?,
    ]);

    "33" basic("Shuppet", Psychic, 50).traits(TRAIT_HIDE_N_SNEAK).cats(&[ActiveAttackDamage])
        .verified_src("limitless:PBL/33; official-rulebook-2026-02", "Basic Psychic, 50 HP, weak Darkness, resist Fighting, retreat 1; Hide 'n' Sneak; [P] does 10")
    => creature(Darkness, 1)
        .resist(Fighting)
        .passive(HIDE_N_SNEAK)
        .attacks(vec![plain_attack(cost_p(), 10)?]);

    "34" stage1("Banette", Psychic, 80).traits(TRAIT_HIDE_N_SNEAK)
        .cats(&[ActiveAttackDamage, DeckSearchAndShuffle])
        .verified_src("limitless:PBL/34; official-rulebook-2026-02", "Stage 1 Psychic (from Shuppet), 80 HP, weak Darkness, resist Fighting, retreat 1; Hide 'n' Sneak; [P] does 80, then you may search the deck for any card, put it into hand, and shuffle")
    => creature(Darkness, 1)
        .resist(Fighting)
        .evolves("Shuppet")
        .passive(HIDE_N_SNEAK)
        .attacks(vec![attack(cost_p(), 80, |b| {
            b.deal_active_damage(80);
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
                    1,
                    PickDest::ActorHand,
                    false,
                );
                b.shuffle_deck(Actor).bind_label(done);
            });
        })?]);

    "35" basic("Spiritomb", Psychic, 60).cats(&[PlaceDamageCounters])
        .verified("With at least thirteen Hide 'n' Sneak creatures in its owner's discard, select two distinct opposing creatures, or the sole target available. Bring each target's counter total to four times its previous value.")
    => creature(Darkness, 1).resist(Fighting).attacks(vec![attack(
        EnergyCost::single(Element::Psychic, 1, 0),
        0,
        |b| {
            b.when(
                Condition::HasZoneMatching {
                    seat: Actor,
                    zone: PickZone::Discard,
                    filter: CardFilter::CreatureWithTrait(TRAIT_HIDE_N_SNEAK),
                    min: 13,
                },
                |b| {
                    b.multiply_opp_counters_with_min(2, 2, 4);
                },
            );
        },
    )?]);

    "36" basic("Litwick", Psychic, 70).cats(&[ActiveAttackDamage])
        .verified("Basic Psychic, 70 HP, Darkness weakness, Fighting resistance, retreat 1. One Psychic for 20.")
    => creature(Darkness, 1)
        .resist(Fighting)
        .attacks(vec![plain_attack(cost_p(), 20)?]);

    "37" stage1("Lampent", Psychic, 90).cats(&[DeckSearchAndShuffle])
        .verified("Evolves from Litwick. One Psychic searches the deck for at most three more of this species and benches them directly, then shuffles.")
    => creature(Darkness, 1)
        .resist(Fighting)
        .evolves("Litwick")
        .attacks(vec![attack(cost_p(), 0, |b| {
            b.when(Condition::HasBenchSpace(Actor), |b| {
                b.when(Condition::DeckNonEmpty(Actor), |b| {
                    pick(
                        b,
                        PickZone::Deck,
                        CardFilter::HasSpecies(registry_species("Lampent")),
                        0,
                        3,
                        PickDest::ActorBenchAnyStage,
                        true,
                    );
                    b.shuffle_deck(Actor);
                });
            });
        })?]);

    "38" stage2("Mega Chandelure ex", Psychic, 350).mega_ex()
        .cats(&[ContinuousStatModifier, ActiveAttackDamage])
        .verified("Mega ex (three Prizes), evolving from Lampent. From anywhere in play, each copy adds one Colorless to the opposing Active's Retreat Cost. Two Psychic hit for 130 plus 50 per Colorless in that modified Retreat Cost. Equivalent printings: https://limitlesstcg.com/cards/PBL/99, https://limitlesstcg.com/cards/PBL/115."),
        reprints [("PBL", "99"), ("PBL", "115")]
    => creature(Darkness, 2)
        .resist(Fighting)
        .evolves("Lampent")
        .passive(PassiveEffect::IncreaseOppActiveRetreatWhileInPlay { amount: 1 })
        .attacks(vec![attack(EnergyCost::single(Psychic, 2, 0), 130, |b| {
            b.deal_scaled_damage(130, 50, DamageScale::OppActiveRetreatCost, false);
        })?]);

    "39" basic("Dhelmise", Psychic, 140).cats(&[ActiveAttackDamage])
        .draft_src("https://limitlesstcg.com/cards/PBL/39", "At least four creatures with the specified ability in the user's discard raise base damage from 30 to 170."),
        reprints [("MEP", "84"), ("PBL", "91")]
    => creature(Darkness, 3)
        .resist(Fighting)
        .attacks(vec![attack(cost_p(), 30, |b| {
            b.if_else(
                discarded(CardFilter::HasTrait(TRAIT_HIDE_N_SNEAK), 4),
                |b| {
                    b.deal_active_damage(170);
                },
                |b| {
                    b.deal_active_damage(30);
                },
            );
        })?]);

    "41" stage2("Annihilape", Psychic, 150)
        .cats(&[ActiveAttackDamage, PlaceDamageCounters, CoinFlipChance])
        .verified("When attack damage would knock out this host, heads leaves it at 10 HP. Two Psychic units pay for 100 Active damage and five counters on one opposing Benched creature.")
    => creature(Darkness, 2)
        .resist(Fighting)
        .evolves("Primeape")
        .passive(PassiveEffect::CoinFlipSurviveKo { hp_left: 10 })
        .attacks(vec![attack(EnergyCost::single(Psychic, 2, 0), 100, |b| {
            b.deal_active_damage(100)
                .when(Condition::HasBenchCreature(Opponent), |b| {
                    b.choose_board_slot(Opponent, BoardFilter::BenchOnly)
                        .place_counters_on_selected_slot(5);
                });
        })?]);

    "42" basic("Mankey", Fighting, 50).cats(&[ActiveAttackDamage])
        .verified("Basic Fighting creature (50 HP, Psychic weakness, retreat 1). One Colorless deals 20 damage.")
    => creature(Psychic, 1).attacks(vec![crate::author::plain_attack(cost_c(1), 20)?]);

    "43" stage1("Primeape", Fighting, 110).cats(&[ActiveAttackDamage])
        .verified("Stage 1 Fighting creature evolving from Mankey (110 HP, Psychic weakness, retreat 2). Two Colorless deal 50 damage.")
    => creature(Psychic, 2)
        .evolves("Mankey")
        .attacks(vec![crate::author::plain_attack(cost_c(2), 50)?]);

    "46" basic("Drilbur", Fighting, 70).cats(&[DeckSearchAndShuffle, ActiveAttackDamage])
        .draft("Basic Fighting 70 HP; [C] bench up to 2 Basics from deck then shuffle; [C][C][C] 50; weak Grass, retreat 2")
    => creature(Grass, 2).attacks(vec![
        attack(cost_c(1), 0, |b| {
            pick(
                b,
                PickZone::Deck,
                CardFilter::BasicCreature { max_hp: None },
                0,
                2,
                PickDest::ActorBench,
                false,
            );
            b.shuffle_deck(Actor);
        })?,
        plain_attack(cost_c(3), 50)?,
    ]);

    "48" basic("Mega Darkrai ex", Darkness, 280).mega_ex().cats(&[ActiveAttackDamage])
        .verified("A damaged friendly Bench member raises the first hit from 110 to 220. The second attack scores an effect KO against a defender with any Special Condition.")
    => creature(Grass, 2).attacks(vec![
        attack(EnergyCost::single(Darkness, 2, 0), 110, |b| {
            let [base, bonus, done] = [(); 3].map(|()| b.declare_label());
            // Two damaged friendlies guarantee a damaged Bench. With only
            // one, the bonus applies precisely when the Active is healthy.
            b.jump_if_to(
                Condition::BoardCountAtLeast {
                    seat: Actor,
                    filter: BoardFilter::Damaged,
                    min: 2,
                },
                bonus,
            );
            b.jump_if_to(Condition::OwnActiveMatches(BoardFilter::Damaged), base)
                .jump_if_to(
                    Condition::HasBoardMatching {
                        seat: Actor,
                        filter: BoardFilter::Damaged,
                    },
                    bonus,
                )
                .bind_label(base)
                .deal_active_damage(110)
                .jump_to(done)
                .bind_label(bonus)
                .deal_active_damage(220)
                .bind_label(done);
        })?,
        attack(EnergyCost::single(Darkness, 3, 0), 0, |b| {
            b.when(Condition::OppActiveHasSpecialCondition, |b| {
                b.ko_opp_active();
            });
        })?,
    ]);

    "59" basic("Chi-Yu", Darkness, 90).cats(&[ActiveAttackDamage])
        .verified("Deal 20 below two counters on the attacker and 110 from two counters onward. Omit the Weakness adjustment and retain Resistance.")
    => creature(Grass, 1).attacks(vec![attack(EnergyCost::single(Darkness, 1, 0), 20, |b| {
        b.if_else(
            Condition::HostDamageCountersAtLeast(2),
            |b| {
                b.deal_active_damage_opts(110, false, true, false);
            },
            |b| {
                b.deal_active_damage_opts(20, false, true, false);
            },
        );
    })?]);

    "65" stage1("Mega Excadrill ex", Metal, 340).mega_ex().cats(&[ActiveAttackDamage])
        .verified("Stage 1 Mega ex from Drilbur, Metal 340 HP (3 prizes). Two-Metal attack for 90 that mills the top 2 of the opponent's deck. Three-Metal attack for 200, or 330 when the attacker holds at least 2 Energy beyond that cost. Weak Fire, resists Grass, retreat 4. Reprint https://limitlesstcg.com/cards/PBL/103 shares this text."),
        reprints [("PBL", "103")]
    => creature(Fire, 4)
        .resist(Grass)
        .evolves("Drilbur")
        .attacks(vec![
            attack(EnergyCost::single(Metal, 2, 0), 90, |b| {
                b.deal_active_damage(90).discard_top_deck(Opponent, 2);
            })?,
            attack(EnergyCost::single(Metal, 3, 0), 200, |b| {
                b.if_else(
                    Condition::HostExtraEnergyAtLeast(2),
                    |b| {
                        b.deal_active_damage(330);
                    },
                    |b| {
                        b.deal_active_damage(200);
                    },
                );
            })?,
        ]);

    "75" item("Dark Bell").cats(&[ApplySpecialCondition])
        .verified("Each Active creature, on either side, that is not Darkness becomes Confused; unplayable when both Actives are Darkness."),
        reprints [("PBL", "106")]
    => CardDraft {
        with_predicates: Some(dark_bell),
        ..CardDraft::default()
    };

    "77" supporter("Gladion's Final Battle").cats(&[ContinuousStatModifier])
        .verified("Playable only as the final card in hand. For the rest of this turn, attacks by the user's creatures without a Rule Box deal 80 extra damage to the opposing Active, added before Weakness/Resistance."),
        reprints [("PBL", "108"), ("PBL", "118")]
    => CardDraft {
        with_predicates: Some(gladions_final_battle),
        ..CardDraft::default()
    };

    "78" supporter("Gwynn").cats(&[DrawCards])
        .draft("Discard one or two non-rule-box creatures for three draws each; an empty deck permits the discard."),
        reprints [("PBL", "109"), ("PBL", "119")]
    => trainer(|b| {
        b.precondition(Condition::HasZoneMatching {
            seat: Actor,
            zone: PickZone::Hand,
            filter: CardFilter::NonRuleBoxCreature,
            min: 1,
        });
        pick(
            b,
            PickZone::Hand,
            CardFilter::NonRuleBoxCreature,
            1,
            2,
            PickDest::ActorDiscard,
            false,
        );
        b.draw_per_last_count(3);
    })?;

    "83" special_energy("Shadowy Darkness Energy").typed(Darkness).cats(&[PreventBenchAttackDamage])
        .verified("Counts as one Darkness unit while attached. While a Darkness host sits on the Bench, opposing attacks deal it no damage; no protection in the Active Spot.")
    => energy(EnergyProvision::ElementBenchDamageShield(Darkness));

    "84" special_energy("Voltaic Lightning Energy").typed(Lightning).cats(&[ContinuousStatModifier])
        .verified("Counts as one Lightning unit while attached. A Lightning host adds 20 to its attack damage against the opposing Active, applied ahead of Weakness and Resistance.")
    => energy(EnergyProvision::ElementActiveDamageBonus {
        element: Lightning,
        amount: 20,
    });
}


/// "Prevent all effects of your opponent's Pokémon's attacks and Abilities done to
/// this Pokémon. (Damage is not an effect.)"
const HIDE_N_SNEAK: PassiveEffect = PassiveEffect::PreventOppAttackAndAbilityEffects;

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

/// Creatures with Hide 'n' Sneak in the Sinistcha owner's discard pile.
const SIX_HIDE_N_SNEAK_IN_DISCARD: Condition = Condition::HasZoneMatching {
    seat: RelSeat::Actor,
    zone: PickZone::Discard,
    filter: CardFilter::HasTrait(TRAIT_HIDE_N_SNEAK),
    min: 6,
};

const fn active_is(seat: prizeline_core::RelSeat, element: Element) -> Condition {
    Condition::ActiveMatches {
        seat,
        filter: BoardFilter::HasElement(element),
    }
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
