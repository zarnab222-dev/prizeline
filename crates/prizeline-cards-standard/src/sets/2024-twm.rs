//! `TWM` — Twilight Masquerade: canonical printings, reprint aliases, and card authoring.

use super::shared::*;
use crate::author::{
    CardDraft, ability, attack, cost_c, cost_p, cost_rp, pick, plain_attack, trigger,
};
use crate::traits::{TRAIT_FESTIVAL, TRAIT_FUTURE};
use prizeline_core::RelSeat::{Actor, Opponent};
use prizeline_core::bytecode::{
    AttackerAction, DamageScale, HitKind, HostLockKind, SlotAction, SlotTarget, TargetedHits,
    TopDeckRest,
};
use prizeline_core::spec::EnergyProvision;
use prizeline_core::{
    BoardFilter, COND_BURNED, COND_CONFUSED, COND_POISONED, CardFilter, Condition, Element,
    EnergyCost, PassiveEffect, PickDest, PickZone, RelSeat, TriggerKind,
};
use prizeline_dsl::ProgramBuilder;

define_set! {
    "TWM";
    prelude {
        use Element::{Darkness, Fighting, Fire, Grass, Lightning, Metal, Psychic, Water};
        use RelSeat::{Actor, Opponent};
        let fire_colorless = EnergyCost::single(Fire, 1, 1);
        let leaf = EnergyCost::single(Grass, 1, 0);
        let water = EnergyCost::single(Water, 1, 0);
        let grass = EnergyCost::single(Element::Grass, 1, 0);
        let gc = EnergyCost::single(Element::Grass, 1, 1);
    }

    "14" basic("Grookey", Grass, 70).cats(&[ActiveAttackDamage])
        .verified("One Grass pays for 10 damage. Two Grass pay for 30.")
    => creature(Fire, 1).attacks(vec![
        plain_attack(EnergyCost::single(Grass, 1, 0), 10)?,
        plain_attack(EnergyCost::single(Grass, 2, 0), 30)?,
    ]);

    "15" stage1("Thwackey", Grass, 100).cats(&[DeckSearchAndShuffle, ActiveAttackDamage])
        .verified("Each copy can privately tutor one card per turn while its Active has a working Festival Lead. Two Grass pay for a 50-damage hit.")
    => creature(Fire, 2)
        .evolves("Grookey")
        .ability(ability(None, false, |b| {
            b.preconditions([
                Condition::OwnActiveHasAbilityWithTrait(TRAIT_FESTIVAL),
                Condition::DeckNonEmpty(Actor),
            ]);
            pick(
                b,
                PickZone::Deck,
                CardFilter::Any,
                1,
                1,
                PickDest::ActorHand,
                false,
            );
            b.shuffle_deck(Actor);
        })?)
        .attacks(vec![plain_attack(EnergyCost::single(Grass, 2, 0), 50)?]);

    "17" basic("Applin", Grass, 40).cats(&[ActiveAttackDamage, CoinFlipChance])
        .draft("Grass printing: 10 damage, plus 20 more on a heads coin flip")
    => creature(Fire, 1).attacks(vec![attack(EnergyCost::single(Grass, 1, 0), 10, |b| {
        b.coin_flip(
            |b| {
                b.deal_active_damage(30);
            },
            |b| {
                b.deal_active_damage(10);
            },
        );
    })?]);

    "18" stage1("Dipplin", Grass, 80).traits(TRAIT_FESTIVAL)
        .cats(&[ActiveAttackDamage, ContinuousStatModifier])
        .verified("Each friendly bench slot occupied adds 20 damage. Festival Grounds permits a second attack, including after a replacement is promoted."),
        reprints [("PRE", "10"), ("TWM", "170")]
    => creature(Fire, 2)
        .evolves("Applin")
        .passive(PassiveEffect::AllowSecondAttackWhileConditionShieldStadium)
        .attacks(vec![attack(leaf, 0, |b| {
            b.deal_scaled_damage(
                0,
                20,
                DamageScale::BoardCount(Actor, BoardFilter::BenchOnly),
                false,
            );
        })?]);

    "20" basic("Poltchageist", Grass, 30)
        .cats(&[PreventBenchAttackDamage, PreventBenchCounters, ActiveAttackDamage])
        .verified("On the Bench, its Ability shields only itself against damage and effects from opposing attacks. One Grass deals 10."),
        reprints [("TWM", "171")]
    => creature(Fire, 1)
        .passive(PassiveEffect::PreventBenchDamageAndEffectsToSelf)
        .attacks(vec![plain_attack(grass, 10)?]);

    "22" stage1("Sinistcha", Grass, 70)
        .cats(&[PlaceDamageCounters, EnergyRemoval, ActiveAttackDamage])
        .verified("Either attack costs one Grass. Divide four counters across the opposing board, or discard zero to three attached Grass-providing cards from friendly hosts for 70 damage apiece.")
    => creature(Fire, 1).evolves("Poltchageist").attacks(vec![
        attack(grass, 0, |b| {
            b.targeted_hits(counters(4, 1, 0, DamageScale::None));
        })?,
        attack(grass, 0, |b| {
            b.discard_own_board_energy_filtered(
                CardFilter::EnergyProviding(Element::Grass),
                BoardFilter::Any,
                0,
                3,
            )
            .deal_scaled_damage(0, 70, DamageScale::LastCount, false);
        })?,
    ]);

    "23" stage1("Sinistcha ex", Grass, 240).ex()
        .cats(&[PlaceDamageCounters, DiscardRecovery, ActiveAttackDamage])
        .verified("One Colorless places two counters per discarded Basic Grass on a single enemy, then recycles all counted cards into the deck. Grass plus Colorless deals 120 and heals 30 on every friendly creature."),
        reprints [("TWM", "189"), ("TWM", "210")]
    => creature(Fire, 1).evolves("Poltchageist").attacks(vec![
        attack(cost_c(1), 0, |b| {
            let filter = CardFilter::BasicEnergyOfElement(Element::Grass);
            b.when(
                Condition::HasZoneMatching {
                    seat: Actor,
                    zone: PickZone::Discard,
                    filter,
                    min: 1,
                },
                |b| {
                    b.targeted_hits(counters(
                        1,
                        0,
                        2,
                        DamageScale::ZoneCount(Actor, PickZone::Discard, filter),
                    ));
                    pick(
                        b,
                        PickZone::Discard,
                        filter,
                        u8::MAX,
                        u8::MAX,
                        PickDest::ActorDeck,
                        true,
                    );
                    b.shuffle_deck(Actor);
                },
            );
        })?,
        attack(gc, 120, |b| {
            b.deal_active_damage(120).heal_board(Actor, 30);
        })?,
    ]);

    "25" basic("Teal Mask Ogerpon ex", Grass, 210).ex().tera()
        .cats(&[PreventBenchAttackDamage, DrawCards, ActiveAttackDamage])
        .verified_src("limitless:TWM/25; limitless:TWM/190; limitless:TWM/211; limitless:TWM/221; limitless:PRE/12; limitless:PRE/145; limitless:PRE/177; limitless:SVP/166; official-rulebook-2026-02", "Basic Grass Tera ex, 210 HP, weak Fire, retreat 1; Teal Dance (once during your turn, per copy) attaches a Basic Grass Energy from hand to itself and, if attached, draws a card; [G][G][G] Myriad Leaf Shower does 30 plus 30 per Energy attached to both Active creatures"),
        reprints [("PRE", "12"), ("PRE", "145"), ("PRE", "177"), ("SVP", "166"), ("TWM", "190"), ("TWM", "211"), ("TWM", "221")]
    => {
        let grass = CardFilter::BasicEnergyOfElement(Grass);
        CardDraft {
            weakness: Some(Fire),
            retreat: 1,
            // "Once during your turn" binds each copy separately: no named group.
            ability: Some(ability(None, false, |b| {
                b.precondition(Condition::HasZoneMatching {
                    seat: Actor,
                    zone: PickZone::Hand,
                    filter: grass,
                    min: 1,
                });
                // The precondition guarantees the attach, so the draw that is
                // conditional on attaching always follows (an empty deck draws 0).
                pick(
                    b,
                    PickZone::Hand,
                    grass,
                    1,
                    1,
                    PickDest::AttachToHost,
                    false,
                );
                b.draw(Actor, 1);
            })?),
            attacks: vec![attack(EnergyCost::single(Grass, 3, 0), 30, |b| {
                b.deal_scaled_damage(30, 30, DamageScale::BothActivesAttachedEnergy, false);
            })?],
            ..CardDraft::default()
        }
    };

    "38" stage2("Chandelure", Fire, 130).cats(&[DrawCards, ActiveAttackDamage])
        .verified("Evolves from Lampent. Once per turn each player may be made to draw one card. One Fire deals 30 per card in the opposing hand.")
    => creature(Water, 2)
        .evolves("Lampent")
        .ability(ability(None, false, |b| {
            b.any_preconditions([
                Condition::DeckNonEmpty(Actor),
                Condition::DeckNonEmpty(Opponent),
            ])
            .draw(Actor, 1)
            .draw(Opponent, 1);
        })?)
        .attacks(vec![attack(EnergyCost::single(Fire, 1, 0), 0, |b| {
            b.deal_scaled_damage(0, 30, DamageScale::HandSize(Opponent), false);
        })?]);

    "39" basic("Chi-Yu", Fire, 110).cats(&[DrawCards, ActiveAttackDamage])
        .draft("Draw two or attack for 60; a Stadium doubles the latter's base damage and is discarded.")
    => creature(Water, 1).attacks(vec![
        attack(cost_c(1), 0, |b| {
            b.draw(Actor, 2);
        })?,
        attack(fire_colorless, 60, |b| {
            b.if_else(
                Condition::StadiumInPlay,
                |b| {
                    b.deal_active_damage(120).discard_stadium();
                },
                |b| {
                    b.deal_active_damage(60);
                },
            );
        })?,
    ]);

    "44" basic("Goldeen", Water, 50).traits(TRAIT_FESTIVAL)
        .cats(&[CoinFlipChance, EnergyRemoval, ContinuousStatModifier])
        .verified("Festival Lead lets it attack twice while Festival Grounds is in play, including after a knockout and promotion. Two Colorless deal 10, then flip once; heads discards one Energy from the opposing Active."),
        reprints [("PRE", "20")]
    => creature(Lightning, 1)
        .passive(PassiveEffect::AllowSecondAttackWhileConditionShieldStadium)
        .attacks(vec![attack(cost_c(2), 10, |b| {
            b.deal_active_damage(10).on_heads(|b| {
                b.slot_op(
                    SlotTarget::OppActive,
                    SlotAction::DiscardEnergy {
                        special_only: false,
                    },
                );
            });
        })?]);

    "53" stage1("Froslass", Water, 90).cats(&[PlaceDamageCounters, ActiveAttackDamage])
        .verified("Stage 1 from Snorunt. Passive Ability: each Checkup, every creature in play on either side that has an Ability gets one damage counter, Froslass copies excepted. Attack: Water plus one Colorless for 60. Same mechanics: https://limitlesstcg.com/cards/TWM/174, https://limitlesstcg.com/cards/SVP/117."),
        reprints [("SVP", "117"), ("TWM", "174")]
    => creature(Metal, 1)
        .evolves("Snorunt")
        .passive(PassiveEffect::CheckupPlaceCountersOnAbilities { counters: 1 })
        .attacks(vec![plain_attack(EnergyCost::single(Water, 1, 1), 60)?]);

    "56" basic("Froakie", Water, 60).cats(&[DeckSearchAndShuffle, ActiveAttackDamage])
        .verified("May recruit up to two Basics sharing its name from deck to open Bench slots. Its other attack deals 10.")
    => creature(Lightning, 1).attacks(vec![
        attack(water, 0, |b| {
            b.when(Condition::HasBenchSpace(Actor), |b| {
                pick(
                    b,
                    PickZone::Deck,
                    CardFilter::SameSpeciesAsSource,
                    0,
                    2,
                    PickDest::ActorBench,
                    false,
                );
                b.shuffle_deck(Actor);
            });
        })?,
        plain_attack(water, 10)?,
    ]);

    "59" basic("Finizen", Water, 70).cats(&[ActiveAttackDamage, PlayRestrictionLock])
        .verified("One Water deals 30 and prevents the attacker from attacking on its next turn.")
    => creature(Lightning, 1).attacks(vec![attack(EnergyCost::single(Water, 1, 0), 30, |b| {
        b.deal_active_damage(30)
            .apply_host_lock(HostLockKind::CantAttack, 3);
    })?]);

    "60" stage1("Palafin", Water, 100)
        .cats(&[ReactiveTrigger, DeckSearchAndShuffle, ActiveAttackDamage])
        .verified("Once during its owner's turn, moving from Active to Bench may swap in a Palafin ex searched from deck; attachments, damage, and time in play stay on the slot, the old card goes to the deck, and the deck is shuffled. Water plus Colorless deals 30.")
    => {
        let palafin_ex = registry_species("Palafin ex");
        CardDraft {
            evolves_from: Some("Finizen"),
            weakness: Some(Lightning),
            retreat: 1,
            trigger: Some(trigger(
                TriggerKind::OnMoveActiveToBench,
                true,
                None,
                |b| {
                    b.precondition(Condition::DeckNonEmpty(Actor))
                        .swap_host_with_deck_card(CardFilter::HasSpecies(palafin_ex));
                },
            )?),
            attacks: vec![plain_attack(EnergyCost::single(Water, 1, 1), 30)?],
            ..CardDraft::default()
        }
    };

    "61" stage1("Palafin ex", Water, 340).ex().cats(&[ActiveAttackDamage, PlayRestrictionLock])
        .verified("Enters play only through Palafin's swap Ability. One Water deals 250 and the attacker cannot attack during its owner's next turn."),
        reprints [("PRE", "151"), ("SVP", "126"), ("TWM", "193")]
    => CardDraft {
        enter_only_via_effect: true,
        ..creature(Lightning, 2)
            .evolves("Finizen")
            .attacks(vec![attack(EnergyCost::single(Water, 1, 0), 250, |b| {
                b.deal_active_damage(250)
                    .apply_host_lock(HostLockKind::CantAttack, UNTIL_END_OF_NEXT_OWN_TURN);
            })?])
    };

    "64" basic("Wellspring Mask Ogerpon ex", Water, 210).ex().tera()
        .cats(&[PreventBenchAttackDamage, ActiveAttackDamage, PlayRestrictionLock, SelfBounceOrShuffle, BenchSnipeDamage])
        .verified("Basic Water Tera ex, 210 HP, weak Lightning, retreat 1; the Tera rule shields it from all attack damage while Benched. [C] deals 20 and the defending Active cannot retreat during the opponent's next turn. [W][C][C] deals 100, then the attacker may return 3 of its attached Energy cards to its owner's deck (shuffled); only if it does, 120 more goes to one chosen opposing Benched creature (no Weakness/Resistance on the Bench). Aliases TWM/194, TWM/213, PRE/27, PRE/152 checked identical."),
        reprints [("PRE", "27"), ("PRE", "152"), ("TWM", "194"), ("TWM", "213")]
    => creature(Lightning, 1).attacks(vec![
        attack(cost_c(1), 20, |b| {
            b.deal_active_damage(20)
                .apply_host_lock(HostLockKind::CantRetreatOppActive, DURING_OPP_NEXT_TURN);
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
                        Some(Condition::HostEnergyUnitsAtLeast {
                            element: None,
                            min: TORRENTIAL_PUMP_SHUFFLE,
                        }),
                        pump,
                    ),
                ])
                .bind_label(decline)
                .jump_to(done)
                .bind_label(pump)
                .shuffle_host_energy_by_units_to_deck(TORRENTIAL_PUMP_SHUFFLE)
                .bench_snipe_filtered(120, BoardFilter::BenchOnly, false, 1)
                .bind_label(done);
        })?,
    ]);

    "77" basic("Iron Thorns ex", Lightning, 230).ex().traits(TRAIT_FUTURE)
        .cats(&[PlayRestrictionLock, ActiveAttackDamage])
        .verified_src("https://limitlesstcg.com/cards/TWM/77; official-rulebook-2026-02", "Basic Lightning ex 230 HP (2 prizes, Future trait); while Active, non-Future Rule Box creatures on both boards have no Abilities; [L][C][C] 140 + move 1 Energy from this attacker to 1 friendly Bench slot; weak Fighting, retreat 4"),
        reprints [("PRE", "32"), ("TWM", "196")]
    => creature(Fighting, 4)
        .passive(PassiveEffect::LockAbilitiesWhileActive {
            filter: BoardFilter::RuleBoxWithoutTrait(TRAIT_FUTURE),
            opp_active_only: false,
        })
        .attacks(vec![attack(
            EnergyCost::single(Lightning, 1, 2),
            140,
            |b| {
                b.deal_active_damage(140).move_host_energy_to_bench(false);
            },
        )?]);

    "80" basic("Abra", Psychic, 40).cats(&[SelfBounceOrShuffle, ActiveAttackDamage])
        .verified("Its controller may use the ability from the Active Spot during their turn to shuffle the creature and its attachments into their deck. Its attack deals 10.")
    => creature(Darkness, 1)
        .resist(Fighting)
        .ability(ability(None, false, |b| {
            b.precondition(Condition::HostIsActive)
                .bounce_or_shuffle_host(true)
                .shuffle_deck(Actor);
        })?)
        .attacks(vec![plain_attack(cost_p(), 10)?]);

    "82" stage2("Alakazam", Psychic, 140)
        .cats(&[ApplySpecialCondition, MoveDamageCounters, ActiveAttackDamage])
        .verified("The first attack Confuses the opposing Active and permits optional redistribution of opposing damage counters. The second deals 10 plus 50 per Energy unit on the opposing Active.")
    => creature(Darkness, 1)
        .resist(Fighting)
        .evolves("Kadabra")
        .attacks(vec![
            attack(cost_p(), 0, |b| {
                b.apply_condition(Opponent, COND_CONFUSED)
                    .move_opp_damage_counters(u8::MAX)
                    // An expanded Bench can hold more than one byte's worth of counters.
                    .when(Condition::LastCountAtLeast(u8::MAX), |b| {
                        b.move_opp_damage_counters(u8::MAX);
                    });
            })?,
            attack(cost_p(), 10, |b| {
                b.deal_scaled_damage(10, 50, DamageScale::OppActiveAttachedEnergy, false);
            })?,
        ]);

    "93" basic("Enamorus", Psychic, 120).cats(&[ActiveAttackDamage])
        .verified("The first attack deals 30. The second deals 200 if a type is present on both boards, including either Bench, and 80 otherwise.")
    => creature(Metal, 1).attacks(vec![
        plain_attack(cost_c(1), 30)?,
        attack(EnergyCost::single(Psychic, 1, 2), 80, shared_type_attack)?,
    ]);

    "95" basic("Munkidori", Psychic, 110)
        .cats(&[MoveDamageCounters, ActiveAttackDamage, ApplySpecialCondition])
        .verified("Once per turn with Darkness attached, transfer one to three counters from one friendly creature to one opposing creature. The attack deals 60 and causes Confusion."),
        reprints [("ASC", "99"), ("PRE", "44")]
    => creature(Darkness, 1)
        .resist(Fighting)
        .ability(ability(None, false, |b| {
            b.preconditions([
                Condition::HostHasEnergy(Darkness),
                Condition::HasBoardMatching {
                    seat: Actor,
                    filter: BoardFilter::Damaged,
                },
            ])
            .move_damage_counters(3);
        })?)
        .attacks(vec![attack(EnergyCost::single(Psychic, 1, 1), 60, |b| {
            b.deal_active_damage(60)
                .apply_condition(Opponent, COND_CONFUSED);
        })?]);

    "106" stage2("Greninja ex", Fighting, 310).ex().tera()
        .cats(&[ActiveAttackDamage, DeckSearchAndShuffle, EnergyRemoval, BenchSnipeDamage, PreventBenchAttackDamage])
        .verified("After 170 damage, the attacker may privately fetch one card and shuffle. The other attack hits two distinct opposing targets for 120 apiece (one if alone) before discarding two attached Energy units.")
    => creature(Psychic, 1).evolves("Frogadier").attacks(vec![
        attack(water, 170, |b| {
            b.deal_active_damage(170);
            b.when(Condition::DeckNonEmpty(Actor), |b| {
                let skip = b.declare_label();
                let search = b.declare_label();
                b.choose_mode_to(&[skip, search]).bind_label(search);
                pick(
                    b,
                    PickZone::Deck,
                    CardFilter::Any,
                    1,
                    1,
                    PickDest::ActorHand,
                    false,
                );
                b.shuffle_deck(Actor).bind_label(skip);
            });
        })?,
        attack(EnergyCost::single(Water, 1, 2), 0, |b| {
            // Attached Energy modifiers still apply during damage calculation.
            // https://www.pokemon-card.com/rules/faq/search.php?freeword=ぶんしんれんだ&regulation_faq_main_item1=all
            b.bench_snipe_filtered(120, BoardFilter::Any, false, 2)
                .discard_host_energy_by_units(2);
        })?,
    ]);

    "111" basic("Okidogi", Fighting, 130).cats(&[ContinuousStatModifier, ActiveAttackDamage])
        .verified("Two Fighting units pay for a 70-damage attack. Providing Darkness on this host raises its HP ceiling by 100 and adds 100 to its attacks against the opposing Active before type modifiers."),
        reprints [("PRE", "57"), ("SFA", "74")]
    => {
        let dark = Condition::HostHasEnergy(Darkness);
        CardDraft {
            weakness: Some(Psychic),
            retreat: 2,
            attacks: vec![plain_attack(EnergyCost::single(Fighting, 2, 0), 70)?],
            ..Default::default()
        }
        .gated_passive(Some(dark), PassiveEffect::MaxHpBonus { amount: 100 })
        .passive2(
            Some(dark),
            PassiveEffect::HostDamageBoostVsFilter {
                defender: BoardFilter::ActiveOnly,
                require_non_rule_box: false,
                amount: 100,
            },
        )
    };

    "112" basic("Cornerstone Mask Ogerpon ex", Fighting, 210).ex().tera()
        .cats(&[ActiveAttackDamage, PreventBenchAttackDamage, ContinuousStatModifier])
        .verified("Opposing attackers with an Ability deal no damage to this host. Its 140 damage bypasses W/R and defensive effects."),
        reprints [("PRE", "58")]
    => creature(Grass, 1)
        .passive(PassiveEffect::PreventDamageFromOppWithAbility)
        .attacks(vec![attack(
            EnergyCost::single(Fighting, 1, 2),
            140,
            |b| {
                b.deal_raw_active_damage(140, true);
            },
        )?]);

    "118" basic("Brute Bonnet", Darkness, 120).traits(TRAIT_ANCIENT)
        .cats(&[ApplySpecialCondition, ActiveAttackDamage])
        .verified("The first attack inflicts Poison. The second starts at 50 and gains another 50 per existing counter on the defender.")
    => creature(Grass, 3).attacks(vec![
        attack(EnergyCost::single(Darkness, 1, 0), 0, |b| {
            b.apply_condition(Opponent, COND_POISONED);
        })?,
        attack(EnergyCost::single(Darkness, 3, 0), 50, |b| {
            b.deal_scaled_damage(50, 50, DamageScale::OppActiveDamageCounters, false);
        })?,
    ]);

    "123" basic("Heatran", Metal, 140)
        .cats(&[ActiveAttackDamage, EnergyRemoval, ReactiveTrigger, ApplySpecialCondition])
        .verified("An opposing attack that damages an Active Heatran burns its attacker, including on a knockout. Steel Burst consumes every attached card providing Metal and scores 50 per card.")
    => creature(Fire, 4)
        .resist(Grass)
        .trigger(trigger(
            TriggerKind::OnActiveDamagedByOppAttack,
            false,
            None,
            |b| {
                b.act_on_attacker(AttackerAction::ApplyCondition(COND_BURNED));
            },
        )?)
        .attacks(vec![attack(EnergyCost::single(Metal, 1, 2), 0, |b| {
            b.move_host_energy(0, u8::MAX, CardFilter::EnergyProviding(Metal), false, false)
                .deal_scaled_damage(0, 50, DamageScale::LastCount, false);
        })?]);

    "126" basic("Applin", Dragon, 40).cats(&[DeckSearchAndShuffle, ActiveAttackDamage])
        .verified("Basic Dragon, 40 HP, no Weakness, retreat 1. One Colorless fetches any one creature from the deck, shown to the opponent, then the deck is randomized; Grass plus Fire pays for a plain 30."),
        reprints [("TWM", "185")]
    => no_weakness(1).attacks(vec![
        attack(cost_c(1), 0, |b| {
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
        })?,
        plain_attack(EnergyCost::dual(Grass, 1, Fire, 1, 0), 30)?,
    ]);

    "128" basic("Dreepy", Dragon, 70).cats(&[ActiveAttackDamage])
        .verified("Basic Dragon, 70 HP, no Weakness, retreat 1. One Psychic pays for a plain 10; Fire plus Psychic pays for a plain 40."),
        reprints [("ASC", "158"), ("ASC", "247"), ("PRE", "71")]
    => no_weakness(1).attacks(vec![
        plain_attack(cost_p(), 10)?,
        plain_attack(cost_rp(), 40)?,
    ]);

    "129" stage1("Drakloak", Dragon, 90).cats(&[TopDeckSplit, ActiveAttackDamage])
        .verified("Once per turn, inspect the first two cards privately, keep one and move the other to the bottom. Fire and Psychic pay for 70 damage."),
        reprints [("ASC", "159"), ("ASC", "248"), ("PRE", "72")]
    => no_weakness(1)
        .evolves("Dreepy")
        .ability(ability(None, false, |b| {
            b.precondition(Condition::DeckNonEmpty(Actor))
                .top_deck_split(2);
        })?)
        .attacks(vec![plain_attack(cost_rp(), 70)?]);

    "130" stage2("Dragapult ex", Dragon, 320).ex().tera()
        .cats(&[PreventBenchAttackDamage, ActiveAttackDamage, PlaceDamageCounters])
        .verified("Tera shields this creature from attack damage on the Bench. The first attack hits for 70. The second deals 200 to the Active and allocates six counters across the opposing Bench."),
        reprints [("ASC", "160"), ("PRE", "73"), ("PRE", "165")]
    => no_weakness(1).evolves("Drakloak").attacks(vec![
        plain_attack(cost_c(1), 70)?,
        attack(cost_rp(), 200, |b| {
            b.deal_active_damage(200).distribute_bench_counters(6);
        })?,
    ]);

    "131" basic("Tatsugiri", Dragon, 70).cats(&[DeckSearchAndShuffle, ActiveAttackDamage])
        .verified("Only while Active, privately inspect up to the first six cards, show at most one Supporter taken into hand, and shuffle the rest into the deck. The attack hits for 50. Equivalent printings: https://limitlesstcg.com/cards/TWM/186 and https://limitlesstcg.com/cards/SVP/118."),
        reprints [("SVP", "118"), ("TWM", "186")]
    => no_weakness(1)
        .ability(ability(None, false, |b| {
            b.preconditions([Condition::HostIsActive, Condition::DeckNonEmpty(Actor)])
                .top_deck_pick_revealed(
                    6,
                    0,
                    1,
                    CardFilter::Supporter,
                    TopDeckRest::ShuffleIntoDeck,
                );
        })?)
        .attacks(vec![plain_attack(
            EnergyCost::dual(Fire, 1, Water, 1, 0),
            50,
        )?]);

    "141" basic("Bloodmoon Ursaluna ex", Colorless, 260).ex()
        .cats(&[ContinuousStatModifier, ActiveAttackDamage, PlayRestrictionLock])
        .verified_src("https://limitlesstcg.com/cards/TWM/141; official-rulebook-2026-02", "Basic Colorless ex 260 HP (2 prizes); passive reduces Colorless attack cost by 1 per Prize taken by opponent; [C][C][C][C][C] 240 and cannot attack on owner's next turn; weak Fighting, retreat 3"),
        reprints [("PRE", "168"), ("SVP", "177"), ("TWM", "202"), ("TWM", "216"), ("TWM", "222")]
    => creature(Fighting, 3)
        .passive(PassiveEffect::AttackCostColorlessReductionPerOppPrizeTaken)
        .attacks(vec![attack(cost_c(5), 240, |b| {
            b.deal_active_damage(240)
                .apply_host_lock(HostLockKind::CantAttack, UNTIL_END_OF_NEXT_OWN_TURN);
        })?]);

    "142" item("Accompanying Flute").cats(&[DeckSearchAndShuffle])
        .verified("Reveal the opponent's top five cards; the user may bench any of the Basic creatures among them onto the opponent's side, and the rest are shuffled back into that deck.")
    => trainer(|b| {
        b.preconditions([
            Condition::DeckNonEmpty(Opponent),
            Condition::HasBenchSpace(Opponent),
        ])
        .reveal_top_to_bench(Opponent, 5, 5, CardFilter::BasicCreature { max_hp: None });
    })?;

    "143" item("Bug Catching Set").cats(&[DeckSearchAndShuffle])
        .verified("Inspect seven. Move zero to two revealed Grass creatures or basic Grass Energy to hand, then shuffle the remaining deck."),
        reprints [("PRE", "102")]
    => trainer(|b| {
        b.precondition(Condition::DeckNonEmpty(Actor))
            .top_deck_pick_revealed(
                7,
                0,
                2,
                CardFilter::CreatureOrBasicEnergyOfElement(Grass),
                TopDeckRest::ShuffleIntoDeck,
            );
    })?;

    "145" supporter("Carmine").cats(&[DrawCards])
        .verified("Supporter that is legal on the very first turn of the player who starts. Its player throws away the rest of their hand, then draws five."),
        reprints [("PRE", "103")]
    => CardDraft {
        allow_turn_one_first_supporter: true,
        ..trainer(|b| {
            b.any_preconditions([
                Condition::DeckNonEmpty(RelSeat::Actor),
                Condition::HasHandDiscardable(1),
            ])
            .discard_hand_down_to(RelSeat::Actor, 0)
            .draw(RelSeat::Actor, 5);
        })?
    };

    "146" stadium("Community Center").cats(&[ContinuousStatModifier])
        .verified("Once per player's turn, after that player has played a Supporter from hand this turn, they may remove 10 damage from each of their creatures. Unusable when none of their creatures is damaged.")
    => stadium_draft(|b| {
        b.preconditions([
            Condition::SupporterPlayedThisTurn { trait_mask: 0 },
            Condition::HasBoardMatching {
                seat: Actor,
                filter: BoardFilter::Damaged,
            },
        ])
        .heal_board(Actor, 10);
    })?;

    "148" item("Enhanced Hammer").cats(&[EnergyRemoval])
        .verified_src("https://limitlesstcg.com/cards/TWM/148; official-rulebook-2026-02", "Item: one Special Energy attached to any opposing creature goes to its owner's discard; basic Energy is never a target, and it is unplayable without such a target."),
        reprints [("TWM", "224")]
    => trainer(|b| {
        b.precondition(Condition::HasBoardMatching {
            seat: Opponent,
            filter: BoardFilter::HasAttachedEnergy { special_only: true },
        })
        .discard_opp_energy(true);
    })?;

    "149" stadium("Festival Grounds").cats(&[ContinuousStatModifier])
        .verified("An attached Energy clears existing conditions and shields its host against new ones on either side."),
        reprints [("PRE", "108")]
    => passive(PassiveEffect::ClearAndPreventConditionsWithEnergyStadium);

    "150" tool("Handheld Fan").cats(&[ReactiveTrigger])
        .draft("Active host taking attack damage redirects an attacking Energy to its owner's Bench.")
    => CardDraft::default().trigger(trigger(
        TriggerKind::OnActiveDamagedByOppAttack,
        false,
        None,
        |b| {
            b.move_opp_active_energy_to_bench();
        },
    )?);

    "151" supporter("Hassel").cats(&[DeckSearchAndShuffle])
        .verified("Gated on a friendly Knock Out during the previous opposing turn. Privately keep one to three of the first eight deck cards, then randomize the rest back in."),
        reprints [("TWM", "205")]
    => trainer(|b| {
        b.preconditions([Condition::OppKoLastTurn, Condition::DeckNonEmpty(Actor)])
            .top_deck_pick(8, 1, 3, CardFilter::Any, TopDeckRest::ShuffleIntoDeck);
    })?;

    "153" stadium("Jamming Tower").cats(&[PlayRestrictionLock])
        .draft("Suspend attached Tool effects for both players."),
        reprints [("ASC", "261"), ("DRI", "243")]
    => passive(PassiveEffect::DisableAllToolsStadium);

    "154" supporter("Kieran").cats(&[SwitchActive, ContinuousStatModifier])
        .verified("Pick one mode: swap the user's Active with a Benched creature they pick (offered only with a Bench), or for the rest of this turn the user's attacks deal 30 extra damage to an opposing Active ex or V, added before Weakness/Resistance."),
        reprints [("PRE", "113"), ("PRE", "174"), ("TWM", "206"), ("TWM", "218")]
    => trainer(|b| {
        let switch = b.declare_label();
        let boost = b.declare_label();
        b.choose_mode_to_when(&[
            (Some(Condition::HasBenchCreature(Actor)), switch),
            (None, boost),
        ])
        .bind_label(switch)
        .switch_active(Actor)
        .halt()
        .bind_label(boost)
        .add_turn_damage_boost(BoardFilter::Any, ACTIVE_EX, 30);
    })?;

    "155" supporter("Lana's Aid").cats(&[DiscardRecovery])
        .draft("Recover up to 3 non-Rule-Box Pokemon and/or Basic Energy from discard to hand")
    => trainer(|b| {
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
    })?;

    "157" supporter("Lucian").cats(&[HandShuffleDraw, CoinFlipChance])
        .verified("Both hands go to the bottom of their decks in random order. If at least one card moved, each seat flips once and draws six on heads or three on tails."),
        reprints [("TWM", "208")]
    => trainer(|b| {
        let actor_moved = b.declare_label();
        let draws = b.declare_label();
        b.any_preconditions([
            Condition::HasHandDiscardable(1),
            Condition::HandNonEmpty(Opponent),
        ])
        .shuffle_hand_to_bottom_deck(Actor)
        .jump_if_to(Condition::LastCountPositive, actor_moved)
        .shuffle_hand_to_bottom_deck(Opponent)
        .jump_if_to(Condition::LastCountPositive, draws)
        .halt()
        .bind_label(actor_moved)
        .shuffle_hand_to_bottom_deck(Opponent)
        .bind_label(draws);
        for seat in [Actor, Opponent] {
            b.coin_flip(
                |b| {
                    b.draw(seat, 6);
                },
                |b| {
                    b.draw(seat, 3);
                },
            );
        }
    })?;

    "158" tool("Lucky Helmet").cats(&[ReactiveTrigger, DrawCards])
        .draft("Tool: when Active host is damaged by opp attack (even if KO'd), draw 2")
    => CardDraft::default().trigger(trigger(
        TriggerKind::OnActiveDamagedByOppAttack,
        false,
        None,
        |b| {
            b.draw(Actor, 2);
        },
    )?);

    "162" item("Scoop Up Cyclone").ace_spec().cats(&[SelfBounceOrShuffle])
        .verified("ACE SPEC. Return one of the user's creatures, with every card attached to or under it, to the hand."),
        reprints [("PLB", "95"), ("PRE", "128")]
    => trainer(|b| {
        b.bounce_slots(Actor, BoardFilter::Any, 1, false, false);
    })?;

    "163" item("Secret Box").ace_spec().cats(&[DeckSearchAndShuffle])
        .verified_src("https://limitlesstcg.com/cards/TWM/163; official-rulebook-2026-02", "ACE SPEC Item: requires discarding 3 other hand cards; search deck for up to 1 Item, 1 Tool, 1 Supporter, and 1 Stadium, reveal to hand, then shuffle")
    => trainer(|b| {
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
            pick(b, PickZone::Deck, filter, 0, 1, PickDest::ActorHand, true);
        }
        b.shuffle_deck(Actor);
    })?;

    "165" item("Unfair Stamp").ace_spec().cats(&[HandShuffleDraw])
        .draft("ACE SPEC; gated on opp KO last turn; both shuffle hand, draw 5 / 2")
    => trainer(|b| {
        b.precondition(Condition::OppKoLastTurn)
            .shuffle_hand_into_deck(Actor)
            .shuffle_hand_into_deck(Opponent)
            .draw(Actor, 5)
            .draw(Opponent, 2);
    })?;

    "166" special_energy("Boomerang Energy").typed(Colorless).cats(&[DiscardRecovery])
        .verified("One Colorless unit. When its own host's attack effect sends it to the discard, it is reattached to that host once the attack finishes; other discards (retreat payment, opposing effects) keep it in the pile.")
    => energy(EnergyProvision::ReturnAfterHostAttackDiscard);

    "167" special_energy("Legacy Energy").typed(Colorless).ace_spec()
        .draft("One flexible unit; the first qualifying attack-damage knockout reduces the prize award.")
    => CardDraft {
        energy_provision: EnergyProvision::AnyElement(1),
        passive: PassiveEffect::ReducePrizeTakenByOneOncePerGame,
        ..CardDraft::default()
    };
}
/// Energy cards Torrential Pump shuffles back as its optional cost.
const TORRENTIAL_PUMP_SHUFFLE: u8 = 3;

/// A lock placed on the opposing Active lasts through the opponent's next turn only.
const DURING_OPP_NEXT_TURN: u8 = 2;

fn counters(picks: u8, base: u16, per_unit: u16, scale: DamageScale) -> TargetedHits {
    TargetedHits {
        seat: Opponent,
        filter: BoardFilter::Any,
        picks,
        distinct: false,
        all_matching: false,
        per_slot_coin: false,
        base,
        per_unit,
        scale,
        kind: HitKind::Counters,
    }
}

fn shared_type_attack(b: &mut ProgramBuilder) {
    use Element::{
        Colorless, Darkness, Dragon, Fighting, Fire, Grass, Lightning, Metal, Psychic, Water,
    };

    let bonus = b.declare_label();
    let end = b.declare_label();
    for element in [
        Colorless, Grass, Fire, Water, Lightning, Psychic, Fighting, Darkness, Metal, Dragon,
    ] {
        let filter = BoardFilter::HasElement(element);
        b.when(
            Condition::HasBoardMatching {
                seat: Actor,
                filter,
            },
            |b| {
                b.jump_if_to(
                    Condition::HasBoardMatching {
                        seat: Opponent,
                        filter,
                    },
                    bonus,
                );
            },
        );
    }
    b.deal_active_damage(80)
        .jump_to(end)
        .bind_label(bonus)
        .deal_active_damage(200)
        .bind_label(end);
}
