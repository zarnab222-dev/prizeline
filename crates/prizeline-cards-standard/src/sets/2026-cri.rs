//! `CRI`: canonical printings, reprint aliases, and card authoring.

use super::shared::*;
use crate::author::{
    CardDraft, ability, attack, cost_c, cost_p,
    pick, plain_attack, trigger,
};
use prizeline_core::RelSeat::{Actor, Opponent};
use prizeline_core::bytecode::{
    AttackerAction, DamageScale, HostLockKind, SlotAction, SlotTarget,
};
use prizeline_core::predicates::{Position, Predicates, SlotPred};
use prizeline_core::spec::EnergyProvision;
use prizeline_core::{
    BoardFilter, COND_CONFUSED, COND_PARALYZED, COND_POISON_HEAVY,
    COND_POISONED, CardFilter, Condition, EffectKind, Element, EnergyCost, PassiveEffect,
    PickDest, PickZone, RelSeat, TriggerKind,
};
use prizeline_dsl::BuildError;

define_set! {
    "CRI";
    prelude {
        use Element::{
            Darkness, Fighting, Fire, Grass, Lightning, Metal, Psychic, Water,
        };
        use PickZone::{Deck, Discard, Hand};
        use RelSeat::Actor;
        use PickDest::{ActorDeck, ActorDiscard};
        let leaf = EnergyCost::single(Grass, 1, 0);
        let water = EnergyCost::single(Water, 1, 0);
        let two_water = EnergyCost::single(Water, 2, 0);
        let lightning_colorless = EnergyCost::single(Lightning, 1, 1);
    }

    "1" basic("Weedle", Grass, 50).cats(&[CoinFlipChance, ActiveAttackDamage])
        .verified("Basic Grass, 50 HP, Fire Weakness, retreat 1. Its single-Grass attack flips one coin and deals 30 only on heads; tails deals nothing.")
    => creature(Fire, 1).attacks(vec![attack(EnergyCost::single(Grass, 1, 0), 30, |b| {
        flip_damage(b, 30, 0);
    })?]);

    "2" stage1("Kakuna", Grass, 80).cats(&[ActiveAttackDamage, ContinuousStatModifier])
        .verified("Reduce incoming attack damage by 20 after type modifiers. A single Grass pays for 20 damage.")
    => creature(Fire, 3)
        .evolves("Weedle")
        .passive(PassiveEffect::DamageReductionFromAttacks { amount: 20 })
        .attacks(vec![plain_attack(leaf, 20)?]);

    "3" stage2("Beedrill ex", Grass, 310).ex().cats(&[ActiveAttackDamage])
        .verified("One Grass pays for 110 damage per friendly Beedrill or Beedrill ex in play, including the attacker."),
        reprints [("CRI", "98")]
    => creature(Fire, 1)
        .evolves("Kakuna")
        .attacks(vec![attack(leaf, 0, |b| {
            let bees = beedrill_filter(crate::worlds_2026::card_def_id);
            b.deal_scaled_damage(0, 110, DamageScale::BoardCount(Actor, bees), false);
        })?]);

    "5" basic("Chespin", Grass, 70).cats(&[ActiveAttackDamage])
        .verified("Basic Grass, 70 HP, weak Fire, retreat 2. One Grass deals 10; two Grass deal 30. Equivalent printing: https://limitlesstcg.com/cards/CRI/87."),
        reprints [("CRI", "87")]
    => creature(Fire, 2).attacks(vec![
        plain_attack(leaf, 10)?,
        plain_attack(EnergyCost::single(Grass, 2, 0), 30)?,
    ]);

    "6" stage1("Quilladin", Grass, 100).cats(&[ActiveAttackDamage, DeckSearchAndShuffle])
        .verified("Stage 1 Grass from Chespin, 100 HP, weak Fire, retreat 3. One Grass deals 20, then searches the deck for up to one Basic Grass Energy to attach to itself and shuffles (skipped when the deck is empty). Two Grass plus one Colorless deal 80.")
    => creature(Fire, 3).evolves("Chespin").attacks(vec![
        attack(leaf, 20, |b| {
            b.deal_active_damage(20);
            b.when(Condition::DeckNonEmpty(Actor), |b| {
                pick(
                    b,
                    PickZone::Deck,
                    CardFilter::BasicEnergyOfElement(Grass),
                    0,
                    1,
                    PickDest::AttachToHost,
                    true,
                );
                b.shuffle_deck(Actor);
            });
        })?,
        plain_attack(EnergyCost::single(Grass, 2, 1), 80)?,
    ]);

    "8" basic("Vulpix", Fire, 70).cats(&[ApplySpecialCondition])
        .verified("Basic Fire, 70 HP, weak Water, retreat 1. One Fire inflicts Burn on the opposing Active.")
    => creature(Water, 1).attacks(vec![attack(EnergyCost::single(Fire, 1, 0), 0, |b| {
        b.apply_condition(Opponent, prizeline_core::COND_BURNED);
    })?]);

    "9" stage1("Ninetales", Fire, 120).cats(&[MoveDamageCounters, ActiveAttackDamage])
        .verified("Stage 1 Fire from Vulpix, 120 HP, weak Water, retreat 1. One Fire moves every damage counter from one chosen damaged friendly Benched creature to the opposing Active (skipped with no damaged Bench; blocked by counter-movement locks and defender effect shields). Two Fire deal 70.")
    => crate::author::CardDraft {
        with_predicates: Some(cri_9_attacks),
        ..creature(Water, 1).evolves("Vulpix")
    };

    "10" basic("Ho-Oh", Fire, 130).cats(&[DiscardRecovery, ActiveAttackDamage, EnergyRemoval])
        .verified("Basic Fire, 130 HP, weak Water, retreat 2. One Fire puts up to three Basic creatures from the owner's discard onto the Bench (skipped when the Bench is full or discard has no Basics). Three Fire deal 130 and discard one Fire Energy unit from the attacker.")
    => creature(Water, 2).attacks(vec![
        attack(EnergyCost::single(Fire, 1, 0), 0, |b| {
            b.when(Condition::HasBenchSpace(Actor), |b| {
                b.when(
                    Condition::HasZoneMatching {
                        seat: Actor,
                        zone: Discard,
                        filter: BASIC,
                        min: 1,
                    },
                    |b| {
                        pick(b, Discard, BASIC, 0, 3, PickDest::ActorBench, false);
                    },
                );
            });
        })?,
        energy_discard_attack(EnergyCost::single(Fire, 3, 0), 130, 1, Some(Fire))?,
    ]);

    "11" basic("Fennekin", Fire, 70).cats(&[DeckSearchAndShuffle, ActiveAttackDamage])
        .verified("Basic Fire, 70 HP, weak Water, retreat 1. One Colorless searches the deck for up to two Basic creatures, puts them onto the Bench, and shuffles (skipped when the deck is empty or Bench is full). One Fire deals 10.")
    => creature(Water, 1).attacks(vec![
        attack(cost_c(1), 0, |b| {
            b.when(Condition::DeckNonEmpty(Actor), |b| {
                b.when(Condition::HasBenchSpace(Actor), |b| {
                    pick(b, PickZone::Deck, BASIC, 0, 2, PickDest::ActorBench, false);
                    b.shuffle_deck(Actor);
                });
            });
        })?,
        plain_attack(EnergyCost::single(Fire, 1, 0), 10)?,
    ]);

    "12" stage1("Braixen", Fire, 100).cats(&[ActiveAttackDamage, EnergyRemoval])
        .verified("Stage 1 Fire from Fennekin, 100 HP, weak Water, retreat 1. Two Fire deal 80 and discard one attached Energy card from the attacker.")
    => creature(Water, 1).evolves("Fennekin").attacks(vec![energy_discard_attack(EnergyCost::single(Fire, 2, 0), 80, 1, None)?]);

    "14" basic("Litleo", Fire, 70).cats(&[ActiveAttackDamage])
        .verified("Basic Fire, 70 HP, weak Water, retreat 1. One Colorless deals 10.")
    => creature(Water, 1).attacks(vec![plain_attack(cost_c(1), 10)?]);

    "16" basic("Remoraid", Water, 70).cats(&[ActiveAttackDamage])
        .verified("Basic Water, 70 HP, weak Lightning, retreat 1. One Water deals 20.")
    => creature(Lightning, 1).attacks(vec![plain_attack(water, 20)?]);

    "19" basic("Keldeo", Water, 110).cats(&[ActiveAttackDamage, BenchSnipeDamage])
        .verified("Basic Water, 110 HP, weak Lightning, retreat 1. One Water deals 20 to the opposing Active and 20 to one chosen opposing Benched creature (no Weakness/Resistance on Bench; skipped with empty Bench). Two Water deal 70 and move one Energy card from itself to a friendly Benched creature (skipped with empty Bench).")
    => creature(Lightning, 1).attacks(vec![
        attack(water, 20, |b| {
            b.deal_active_damage(20)
                .bench_snipe_filtered(20, BoardFilter::BenchOnly, false, 1);
        })?,
        attack(two_water, 70, |b| {
            b.deal_active_damage(70).move_host_energy_to_bench(false);
        })?,
    ]);

    "20" basic("Froakie", Water, 70).cats(&[DrawCards, ActiveAttackDamage])
        .verified("Its Colorless attack draws one. Its Water attack deals 10."),
        reprints [("CRI", "88")]
    => creature(Lightning, 1).attacks(vec![
        attack(cost_c(1), 0, |b| {
            b.draw(Actor, 1);
        })?,
        plain_attack(water, 10)?,
    ]);

    "21" stage1("Frogadier", Water, 100).cats(&[DeckSearchAndShuffle, ActiveAttackDamage])
        .verified("Searches for zero to three creatures, publicly identifies the picks, then shuffles. Its second attack deals 50."),
        reprints [("CRI", "89")]
    => creature(Lightning, 1).evolves("Froakie").attacks(vec![
        attack(water, 0, |b| {
            pick(
                b,
                PickZone::Deck,
                CardFilter::AnyCreature,
                0,
                3,
                PickDest::ActorHand,
                true,
            );
            b.shuffle_deck(Actor);
        })?,
        plain_attack(two_water, 50)?,
    ]);

    "22" stage2("Mega Greninja ex", Water, 350).mega_ex()
        .cats(&[PlaceDamageCounters, EnergyRemoval, ActiveAttackDamage])
        .verified("While Active, each copy may pay a Basic Water from hand to place six counters once per turn. Returning one attached Water adds 80 to its 120 damage."),
        reprints [("CRI", "100"), ("CRI", "116"), ("CRI", "122"), ("MEP", "81")]
    => creature(Lightning, 1)
        .evolves("Frogadier")
        .ability(ability(None, false, |b| {
            let cost = CardFilter::BasicEnergyOfElement(Water);
            b.preconditions([
                Condition::HostIsActive,
                Condition::HasZoneMatching {
                    seat: Actor,
                    zone: PickZone::Hand,
                    filter: cost,
                    min: 1,
                },
            ]);
            pick(b, PickZone::Hand, cost, 1, 1, PickDest::ActorDiscard, false);
            b.place_counters_on_chosen_opp_slot(6);
        })?)
        .attacks(vec![attack(two_water, 120, |b| {
            b.move_host_energy(0, 1, CardFilter::EnergyProviding(Water), true, false)
                .deal_scaled_damage(120, 80, DamageScale::LastCount, false);
        })?]);

    "23" basic("Bergmite", Water, 80).cats(&[ActiveAttackDamage])
        .verified("Basic Water, 80 HP, weak Metal, retreat 2. One Water deals 10; one Water plus two Colorless deal 50.")
    => creature(Metal, 2).attacks(vec![
        plain_attack(water, 10)?,
        plain_attack(EnergyCost::single(Water, 1, 2), 50)?,
    ]);

    "24" stage1("Avalugg", Water, 160).cats(&[ActiveAttackDamage])
        .verified("Stage 1 Water from Bergmite, 160 HP, weak Metal, retreat 4. One Water discards up to the top six cards of the owner's deck and deals 60 per Basic Water Energy discarded. Two Water plus two Colorless deal 160.")
    => creature(Metal, 4).evolves("Bergmite").attacks(vec![
        attack(water, 0, |b| {
            b.discard_top_deck_count_matching(
                Actor,
                6,
                CardFilter::BasicEnergyOfElement(Water),
            )
            .deal_scaled_damage(0, 60, DamageScale::LastCount, false);
        })?,
        plain_attack(EnergyCost::single(Water, 2, 2), 160)?,
    ]);

    "25" basic("Wimpod", Water, 70).cats(&[ActiveAttackDamage])
        .verified("Basic Water, 70 HP, weak Lightning, retreat 2. One Water deals 10; two Colorless deal 20.")
    => creature(Lightning, 2).attacks(vec![
        plain_attack(water, 10)?,
        plain_attack(cost_c(2), 20)?,
    ]);

    "27" basic("Mareep", Lightning, 70)
        .cats(&[ActiveAttackDamage, CoinFlipChance, ApplySpecialCondition])
        .verified("Lightning plus Colorless deals 20, then heads inflicts Paralysis on the defender.")
    => creature(Fighting, 2).attacks(vec![attack(lightning_colorless, 20, |b| {
        b.deal_active_damage(20).on_heads(|b| {
            b.apply_condition(Opponent, COND_PARALYZED);
        });
    })?]);

    "28" stage1("Flaaffy", Lightning, 90).cats(&[ActiveAttackDamage, PlayRestrictionLock])
        .verified("Lightning plus Colorless deals 40 and bars the opponent from playing Items from hand for their next turn.")
    => creature(Fighting, 2).evolves("Mareep").attacks(vec![attack(
        lightning_colorless,
        40,
        |b| {
            b.deal_active_damage(40)
                .add_seat_lock(EffectKind::ItemLock, 2);
        },
    )?]);

    "29" stage2("Ampharos", Lightning, 160)
        .cats(&[ContinuousStatModifier, ActiveAttackDamage, PlayRestrictionLock])
        .verified("While both hands hold the same number of cards, its attacks deal 80 more to the opposing Active before Weakness and Resistance. Lightning plus Colorless deals 140 and that attack is unusable during its owner's next turn."),
        reprints [("CRI", "90"), ("MEP", "75")]
    => creature(Fighting, 2)
        .evolves("Flaaffy")
        .passive(PassiveEffect::ActiveDamageBoostWhileCondition {
            cond: Condition::HandSizesEqual,
            amount: 80,
        })
        .attacks(vec![attack(
            EnergyCost::single(Lightning, 1, 1),
            140,
            |b| {
                b.deal_active_damage(140)
                    .apply_host_lock(HostLockKind::CantUseAttackSlot, UNTIL_END_OF_NEXT_OWN_TURN);
            },
        )?]);

    "30" basic("Emolga", Lightning, 70).cats(&[DeckSearchAndShuffle, ActiveAttackDamage, SelfBounceOrShuffle])
        .verified("Basic Lightning, 70 HP, weak Fighting, retreat 1. One Colorless searches the deck for up to two Basic Energy cards, reveals them, puts them into hand, and shuffles (skipped when the deck is empty). One Lightning deals 30 and returns the attacker and all attached cards to hand.")
    => creature(Fighting, 1).attacks(vec![
        attack(cost_c(1), 0, |b| {
            b.when(Condition::DeckNonEmpty(Actor), |b| {
                pick(
                    b,
                    PickZone::Deck,
                    CardFilter::BasicEnergy,
                    0,
                    2,
                    PickDest::ActorHand,
                    true,
                );
                b.shuffle_deck(Actor);
            });
        })?,
        attack(EnergyCost::single(Lightning, 1, 0), 30, |b| {
            b.deal_active_damage(30).bounce_or_shuffle_host(false);
        })?,
    ]);

    "31" basic("Deoxys", Psychic, 110).cats(&[DeckSearchAndShuffle, ActiveAttackDamage])
        .verified("Basic Psychic, 110 HP, weak Darkness, resists Fighting, retreat 1. One Colorless searches the deck for up to two Basic Psychic Energy cards to attach to itself and shuffles (skipped when the deck is empty). Two Psychic plus one Colorless deal 80 plus 20 per Energy unit attached to the opposing Active.")
    => creature(Darkness, 1).resist(Fighting).attacks(vec![
        attack(cost_c(1), 0, |b| {
            b.when(Condition::DeckNonEmpty(Actor), |b| {
                pick(
                    b,
                    PickZone::Deck,
                    CardFilter::BasicEnergyOfElement(Element::Psychic),
                    0,
                    2,
                    PickDest::AttachToHost,
                    true,
                );
                b.shuffle_deck(Actor);
            });
        })?,
        attack(EnergyCost::single(Element::Psychic, 2, 1), 80, |b| {
            b.deal_scaled_damage(80, 20, DamageScale::OppActiveAttachedEnergy, false);
        })?,
    ]);

    "32" basic("Deoxys", Psychic, 120).cats(&[ActiveAttackDamage, BenchSnipeDamage])
        .verified("Basic Psychic, 120 HP, Darkness Weakness, Fighting Resistance, retreat 2. Three Psychic deal 120 to the opposing Active; when carrying at least two extra Energy units beyond the attack's effective cost, also deal 120 to one chosen opposing Benched creature (no Weakness or Resistance on Bench; respects bench damage shields).")
    => creature(Darkness, 2).resist(Fighting).attacks(vec![attack(
        EnergyCost::single(Psychic, 3, 0),
        120,
        |b| {
            b.deal_active_damage(120)
                .when(Condition::HostExtraEnergyAtLeast(2), |b| {
                    b.bench_snipe_filtered(120, BoardFilter::BenchOnly, false, 1);
                });
        },
    )?]);

    "34" basic("Deoxys", Psychic, 100).cats(&[ActiveAttackDamage, DrawCards])
        .verified("Basic Psychic, 100 HP, Darkness Weakness, Fighting Resistance, free retreat. One Psychic deals 30 and lets its owner optionally draw until holding five cards (no prompt when already at five or more cards or with an empty deck).")
    => creature(Darkness, 0).resist(Fighting).attacks(vec![attack(
        cost_p(),
        30,
        |b| {
            b.deal_active_damage(30);
            b.when(Condition::HandSizeBelow(5), |b| {
                b.when(Condition::DeckNonEmpty(Actor), |b| {
                    let skip = b.declare_label();
                    let draw = b.declare_label();
                    let end = b.declare_label();
                    b.choose_mode_to(&[skip, draw])
                        .bind_label(skip)
                        .jump_to(end)
                        .bind_label(draw)
                        .draw_until_hand_size(5)
                        .bind_label(end);
                });
            });
        },
    )?]);

    "35" basic("Mega Floette ex", Psychic, 250).mega_ex()
        .cats(&[ActiveAttackDamage, DeckSearchAndShuffle])
        .verified("Basic Psychic Mega Evolution ex (three Prizes), 250 HP, Metal Weakness, retreat 1. One Psychic heals 30 damage from every creature on both boards (respects effect shields). Three Psychic deal 200, search the deck for up to four Basic Psychic Energy cards, reveal and attach them to friendly Benched creatures in any combination, and shuffle (skipped when the deck is empty). Equivalent printings: https://limitlesstcg.com/cards/CRI/101, https://limitlesstcg.com/cards/CRI/117."),
        reprints [("CRI", "101"), ("CRI", "117")]
    => creature(Metal, 1).attacks(vec![
        attack(cost_p(), 0, |b| {
            b.heal_board(Actor, 30).heal_board(Opponent, 30);
        })?,
        attack(EnergyCost::single(Psychic, 3, 0), 200, |b| {
            b.deal_active_damage(200);
            b.when(Condition::DeckNonEmpty(Actor), |b| {
                pick(
                    b,
                    Deck,
                    CardFilter::BasicEnergyOfElement(Psychic),
                    0,
                    4,
                    PickDest::AttachToMatchingActorSlots(BoardFilter::BenchOnly),
                    true,
                );
                b.shuffle_deck(Actor);
            });
        })?,
    ]);

    "37" stage1("Meowstic", Psychic, 100).cats(&[ActiveAttackDamage, EnergyRemoval])
        .verified("Stage 1 Psychic from Espurr, 100 HP, Darkness Weakness, Fighting Resistance, retreat 1. Psychic plus Colorless deals 80 and lets its owner optionally move one Energy card from the opposing Active to an opposing Benched creature (skipped when no opposing Bench exists or the opposing Active carries no Energy).")
    => creature(Darkness, 1).resist(Fighting).evolves("Espurr").attacks(vec![attack(
        EnergyCost::single(Psychic, 1, 1),
        80,
        |b| {
            b.deal_active_damage(80);
            b.when(Condition::HasBenchCreature(Opponent), |b| {
                b.when(
                    Condition::ActiveMatches {
                        seat: Opponent,
                        filter: BoardFilter::HasAttachedEnergy {
                            special_only: false,
                        },
                    },
                    |b| {
                        let skip = b.declare_label();
                        let move_energy = b.declare_label();
                        let end = b.declare_label();
                        b.choose_mode_to(&[skip, move_energy])
                            .bind_label(skip)
                            .jump_to(end)
                            .bind_label(move_energy)
                            .move_opp_active_energy_to_bench()
                            .bind_label(end);
                    },
                );
            });
        },
    )?]);

    "40" basic("Pumpkaboo", Psychic, 60).cats(&[ActiveAttackDamage])
        .verified("Basic Psychic, 60 HP, Darkness Weakness, Fighting Resistance, retreat 2. One Psychic deals 20.")
    => creature(Darkness, 2)
        .resist(Fighting)
        .attacks(vec![plain_attack(cost_p(), 20)?]);

    "41" stage1("Gourgeist ex", Psychic, 270).ex()
        .cats(&[ActiveAttackDamage, OpponentHandRevealDiscard])
        .verified("Stage 1 Psychic ex from Pumpkaboo (two Prizes), 270 HP, Darkness Weakness, Fighting Resistance, retreat 2. One Psychic deals 30 plus 50 for each damaged friendly Benched creature. Two Psychic deal 140 and discard one random card from the opponent's hand (no-op when empty). Equivalent printing: https://limitlesstcg.com/cards/CRI/102."),
        reprints [("CRI", "102")]
    => CardDraft {
        with_predicates: Some(cri_41_gourgeist_ex_attacks),
        ..creature(Darkness, 2).resist(Fighting).evolves("Pumpkaboo")
    };

    "42" basic("Xerneas", Psychic, 130).cats(&[ActiveAttackDamage])
        .verified("Basic Psychic, 130 HP, Metal Weakness, retreat 2. Three Psychic deal 30 per Psychic Energy unit attached across all friendly creatures. Equivalent printing: https://limitlesstcg.com/cards/CRI/91."),
        reprints [("CRI", "91")]
    => creature(Metal, 2).attacks(vec![attack(EnergyCost::single(Psychic, 3, 0), 0, |b| {
        b.deal_scaled_damage(
            0,
            30,
            DamageScale::OwnBoardEnergyOfElement(Some(Psychic)),
            false,
        );
    })?]);

    "43" basic("Sudowoodo", Fighting, 110).cats(&[DeckSearchAndShuffle, ActiveAttackDamage])
        .verified("Basic Fighting, 110 HP, Grass Weakness, retreat 1. One Colorless searches the deck for up to two Transformation Tome cards, reveals them, puts them into hand, and shuffles (skipped when the deck is empty). One Fighting deals 30 ignoring Resistance (Weakness still applies).")
    => creature(Grass, 1).attacks(vec![
        attack(cost_c(1), 0, |b| {
            b.when(Condition::DeckNonEmpty(Actor), |b| {
                pick(
                    b,
                    Deck,
                    CardFilter::HasSpecies(registry_species("Transformation Tome")),
                    0,
                    2,
                    PickDest::ActorHand,
                    true,
                );
                b.shuffle_deck(Actor);
            });
        })?,
        attack(EnergyCost::single(Fighting, 1, 0), 30, |b| {
            b.deal_active_damage_opts(30, true, false, false);
        })?,
    ]);

    "44" basic("Phanpy", Fighting, 80).cats(&[ActiveAttackDamage])
        .verified("Basic Fighting, 80 HP, Grass Weakness, retreat 2. One Fighting deals 10; three Colorless deal 40.")
    => creature(Grass, 2).attacks(vec![
        plain_attack(EnergyCost::single(Fighting, 1, 0), 10)?,
        plain_attack(cost_c(3), 40)?,
    ]);

    "46" basic("Baltoy", Fighting, 70).cats(&[CoinFlipChance, ActiveAttackDamage])
        .verified("Basic Fighting, 70 HP, Grass Weakness, retreat 2. One Fighting flips coins until tails and deals 30 per heads as one hit (no hit on zero heads).")
    => creature(Grass, 2).attacks(vec![attack(EnergyCost::single(Fighting, 1, 0), 0, |b| {
        b.flip_coins_until_tails()
            .deal_scaled_damage(0, 30, DamageScale::LastCount, false);
    })?]);

    "48" stage2("Mega Gallade ex", Fighting, 350).mega_ex()
        .cats(&[ActiveAttackDamage])
        .verified("Stage 2 Fighting Mega Evolution ex from Kirlia (three Prizes), 350 HP, Psychic Weakness, retreat 2. One Fighting deals 200 while undamaged, or 50 when bearing any damage counters. Two Fighting plus Colorless deal 240.")
    => creature(Psychic, 2).evolves("Kirlia").attacks(vec![
        attack(EnergyCost::single(Fighting, 1, 0), 50, |b| {
            b.if_else(
                Condition::HostDamaged,
                |b| {
                    b.deal_active_damage(50);
                },
                |b| {
                    b.deal_active_damage(200);
                },
            );
        })?,
        plain_attack(EnergyCost::single(Fighting, 2, 1), 240)?,
    ]);

    "49" basic("Zubat", Darkness, 40).cats(&[ApplySpecialCondition])
        .verified("Basic Darkness, 40 HP, Lightning Weakness, Fighting Resistance, free retreat. One Darkness Confuses the opposing Active.")
    => creature(Lightning, 0)
        .resist(Fighting)
        .attacks(vec![attack(EnergyCost::single(Darkness, 1, 0), 0, |b| {
            b.apply_condition(Opponent, COND_CONFUSED);
        })?]);

    "50" stage1("Golbat", Darkness, 80).cats(&[ActiveAttackDamage, ContinuousStatModifier])
        .verified("Stage 1 Darkness from Zubat, 80 HP, Lightning Weakness, Fighting Resistance, retreat 1. One Darkness deals 30 and prevents attack damage from Basic attackers to this creature during the opponent's next turn.")
    => creature(Lightning, 1)
        .resist(Fighting)
        .evolves("Zubat")
        .attacks(vec![attack(EnergyCost::single(Darkness, 1, 0), 30, |b| {
            b.deal_active_damage(30)
                .apply_host_lock(HostLockKind::PreventDamageFromBasic, DURING_OPP_NEXT_TURN);
        })?]);

    "51" stage2("Crobat", Darkness, 130)
        .cats(&[DeckSearchAndShuffle, ActiveAttackDamage, ApplySpecialCondition])
        .verified("Stage 2 Darkness from Golbat, 130 HP, Lightning Weakness, Fighting Resistance, retreat 1. Once per turn per copy while Active and deck is non-empty, search the deck for one card privately, shuffle the remaining deck, and place that card on top. One Darkness deals 80 and leaves the opposing Active both Confused and Poisoned. Equivalent printing: https://limitlesstcg.com/cards/CRI/93."),
        reprints [("CRI", "93")]
    => creature(Lightning, 1)
        .resist(Fighting)
        .evolves("Golbat")
        .ability(ability(None, false, |b| {
            b.preconditions([Condition::HostIsActive, Condition::DeckNonEmpty(Actor)]);
            pick(
                b,
                Deck,
                CardFilter::Any,
                1,
                1,
                PickDest::ActorTopDeckOrdered,
                false,
            );
        })?)
        .attacks(vec![attack(EnergyCost::single(Darkness, 1, 0), 80, |b| {
            b.deal_active_damage(80)
                .apply_condition(Opponent, COND_CONFUSED | COND_POISONED);
        })?]);

    "52" basic("Qwilfish", Darkness, 90)
        .cats(&[ReactiveTrigger, ApplySpecialCondition, ActiveAttackDamage])
        .verified("Basic Darkness, 90 HP, Fighting Weakness, retreat 1. Whenever this creature is Active and damaged by an opposing attack (even if Knocked Out), Poison the attacking creature. One Darkness deals 30, plus 50 more if the opposing Active is Poisoned.")
    => CardDraft {
        with_predicates: Some(cri_52_qwilfish_attacks),
        ..creature(Fighting, 1).trigger(trigger(
            TriggerKind::OnActiveDamagedByOppAttack,
            false,
            None,
            |b| {
                b.act_on_attacker(AttackerAction::ApplyCondition(COND_POISONED));
            },
        )?)
    };

    "53" basic("Stunky", Darkness, 70).cats(&[ActiveAttackDamage])
        .verified("Basic Darkness, 70 HP, Fighting Weakness, retreat 2. One Darkness deals 20.")
    => creature(Fighting, 2).attacks(vec![plain_attack(EnergyCost::single(Darkness, 1, 0), 20)?]);

    "56" basic("Trubbish", Darkness, 70)
        .cats(&[ActiveAttackDamage, CoinFlipChance, EnergyRemoval])
        .verified("Basic Darkness, 70 HP, Fighting Weakness, no Resistance, retreat 2. One Darkness deals 10, then flips a coin; heads discards one Energy card from the opposing Active (skipped if shielded from attack effects or carrying no Energy).")
    => creature(Fighting, 2).attacks(vec![attack(EnergyCost::single(Darkness, 1, 0), 10, |b| {
        b.deal_active_damage(10).on_heads(|b| {
            discard_opp_active_energy(b, false);
        });
    })?]);

    "58" basic("Skrelp", Darkness, 70).cats(&[ActiveAttackDamage])
        .verified("Basic Darkness, 70 HP, weak Fighting, retreat 1. One Colorless deals 10.")
    => creature(Fighting, 1).attacks(vec![plain_attack(cost_c(1), 10)?]);

    "59" basic("Beldum", Metal, 70).cats(&[ActiveAttackDamage])
        .verified("Basic Metal 70 HP, distinct from the TEF 113 printing. One-Metal attack for a flat 10; Metal plus Colorless attack for a flat 20. Weak Fire, resists Grass, retreat 1.")
    => creature(Fire, 1).resist(Grass).attacks(vec![
        plain_attack(EnergyCost::single(Metal, 1, 0), 10)?,
        plain_attack(EnergyCost::single(Metal, 1, 1), 20)?,
    ]);

    "60" stage1("Metang", Metal, 100).cats(&[ActiveAttackDamage, ContinuousStatModifier])
        .verified("Stage 1 Metal from Beldum, 100 HP, Fire Weakness, Grass Resistance, retreat 2 (distinct from TEF 114). One Metal deals 30. Two Metal plus Colorless deal 70 and cut incoming attack damage to the attacker by 30 after Weakness and Resistance during the opponent's next turn. Equivalent printing: https://limitlesstcg.com/cards/CRI/94."),
        reprints [("CRI", "94")]
    => creature(Fire, 2).resist(Grass).evolves("Beldum").attacks(vec![
        plain_attack(EnergyCost::single(Metal, 1, 0), 30)?,
        attack(EnergyCost::single(Metal, 2, 1), 70, |b| {
            b.deal_active_damage(70)
                .apply_host_lock(HostLockKind::ReduceDamageTaken(30), DURING_OPP_NEXT_TURN);
        })?,
    ]);

    "61" stage2("Metagross", Metal, 180).cats(&[ActiveAttackDamage, SwitchActive, EnergyRemoval])
        .verified("One Metal deals 60, then the opponent switches their Active with a Bench choice. Three Metal plus one other unit deal 150. Choosing 300 instead discards as many as possible of the required three Metal units. The bonus still applies to a copied attack with too little Metal (Chaos Rising FAQ, https://professorprogram.pokemon.com/news/11518400).")
    => creature(Fire, 3)
        .resist(Grass)
        .evolves("Metang")
        .attacks(vec![
            attack(EnergyCost::single(Metal, 1, 0), 60, |b| {
                b.deal_active_damage(60).switch_active_filtered(
                    Opponent,
                    Opponent,
                    BoardFilter::BenchOnly,
                );
            })?,
            attack(EnergyCost::single(Metal, 3, 1), 150, |b| {
                let normal = b.declare_label();
                let boosted = b.declare_label();
                let end = b.declare_label();
                b.choose_mode_to(&[normal, boosted])
                    .bind_label(normal)
                    .deal_active_damage(150)
                    .jump_to(end)
                    .bind_label(boosted)
                    .deal_active_damage(300)
                    .discard_host_element_energy_by_units(3, Metal)
                    .bind_label(end);
            })?,
        ]);

    "62" basic("Ferroseed", Metal, 70).cats(&[ActiveAttackDamage])
        .verified("Basic Metal, 70 HP, Fire Weakness, Grass Resistance, retreat 2. Two Metal deal 40.")
    => creature(Fire, 2)
        .resist(Grass)
        .attacks(vec![plain_attack(EnergyCost::single(Metal, 2, 0), 40)?]);

    "64" basic("Cobalion ex", Metal, 210).ex()
        .cats(&[ReactiveTrigger, ActiveAttackDamage, PlayRestrictionLock])
        .verified("Basic Metal ex (2 Prizes), 210 HP, Fire Weakness, Grass Resistance, retreat 2. Once per turn per copy, when it shifts from Bench to Active during its owner's turn, it may pull any number of Energy cards providing Metal from other friendly creatures onto itself. Two Metal plus Colorless deal 200 and prevent this creature from attacking on its owner's next turn. Equivalent printing: https://limitlesstcg.com/cards/CRI/103."),
        reprints [("CRI", "103")]
    => creature(Fire, 2)
        .resist(Grass)
        .trigger(trigger(TriggerKind::OnMoveBenchToActive, true, None, |b| {
            let metal = CardFilter::EnergyProviding(Metal);
            b.precondition(Condition::CanMoveEnergy {
                src: BoardFilter::Any,
                dst: BoardFilter::HostOnly,
                energy: metal,
            })
            .move_energy_between(
                BoardFilter::Any,
                BoardFilter::HostOnly,
                metal,
                ANY_AMOUNT,
            );
        })?)
        .attacks(vec![attack(EnergyCost::single(Metal, 2, 1), 200, |b| {
            b.deal_active_damage(200)
                .apply_host_lock(HostLockKind::CantAttack, UNTIL_END_OF_NEXT_OWN_TURN);
        })?]);

    "65" stage1("Mega Dragalge ex", Dragon, 330).mega_ex()
        .cats(&[EnergyRemoval, ApplySpecialCondition, PlaceDamageCounters])
        .verified("Mega Evolution ex Stage 1 from Skrelp (3 Prizes), 330 HP, no Weakness, no Resistance, retreat 2. Two Colorless discard every Tool and every Special Energy attached to each opposing creature (creatures shielded from attack effects keep theirs). Water plus Darkness Poisons the opposing Active with a Poison that places 16 damage counters instead of 1 at each Pokemon Checkup; other Checkup bonuses still add, and a later ordinary Poison replaces it. Equivalent printings: https://limitlesstcg.com/cards/CRI/104, https://limitlesstcg.com/cards/CRI/118."),
        reprints [("CRI", "104"), ("CRI", "118")]
    => no_weakness(2).evolves("Skrelp").attacks(vec![
        attack(cost_c(2), 0, |b| {
            b.discard_all_attachments(Opponent, true, true);
        })?,
        attack(EnergyCost::dual(Water, 1, Darkness, 1, 0), 0, |b| {
            b.apply_condition(Opponent, COND_POISONED | COND_POISON_HEAVY);
        })?,
    ]);

    "66" basic("Goomy", Dragon, 60).cats(&[ActiveAttackDamage])
        .verified("Basic Dragon, 60 HP, no Weakness, no Resistance, retreat 2. Water plus Psychic deal 30 and heal 30 from the attacker.")
    => no_weakness(2).attacks(vec![attack(
        EnergyCost::dual(Water, 1, Element::Psychic, 1, 0),
        30,
        |b| {
            b.deal_active_damage(30).heal_active(30);
        },
    )?]);

    "67" stage1("Sliggoo", Dragon, 90).cats(&[ActiveAttackDamage])
        .verified("Stage 1 Dragon from Goomy, 90 HP, no Weakness, no Resistance, retreat 3. Water plus Psychic deal 70. Equivalent printing: https://limitlesstcg.com/cards/CRI/95."),
        reprints [("CRI", "95")]
    => no_weakness(3)
        .evolves("Goomy")
        .attacks(vec![plain_attack(
            EnergyCost::dual(Water, 1, Element::Psychic, 1, 0),
            70,
        )?]);

    "70" basic("Patrat", Colorless, 70).cats(&[MoveDamageCounters, ActiveAttackDamage])
        .draft("Prevent transfers of existing damage counters on either side.")
    => creature(Fighting, 1)
        .passive(PassiveEffect::BlockDamageCounterMovement)
        .attacks(vec![plain_attack(cost_c(1), 10)?]);

    "72" basic("Minccino", Colorless, 70).cats(&[ActiveAttackDamage])
        .verified("Basic Colorless 70 HP. One-Colorless attack for 30 that also deals 10 recoil to the attacker. Weak Fighting, no Resistance, retreat 1.")
    => creature(Fighting, 1).attacks(vec![attack(cost_c(1), 30, |b| {
        b.deal_active_damage(30).self_attack_damage(10);
    })?]);

    "73" stage1("Cinccino ex", Colorless, 240).ex().cats(&[ActiveAttackDamage, CoinFlipChance])
        .verified("Smooth Coat checks each incoming attack-damage event and cancels the damage on heads. Energized Slap counts units of every Energy type at 40 damage per unit. CRI 105 and 119 share this printing's mechanics."),
        reprints [("CRI", "105"), ("CRI", "119")]
    => creature(Fighting, 1)
        .evolves("Minccino")
        .passive(PassiveEffect::CoinFlipPreventAttackDamage)
        .attacks(vec![attack(cost_c(1), 0, |b| {
            b.deal_scaled_damage(0, 40, DamageScale::HostEnergyOfElement(None), false);
        })?]);

    "76" supporter("AZ's Tranquility").cats(&[SwitchActive])
        .verified("Needs a friendly Benched creature. Swap the user's Active with a Benched creature they pick; when the creature sent to the Bench is an ex, remove up to 80 damage from it."),
        reprints [("CRI", "106"), ("CRI", "120")]
    => trainer(|b| {
        b.precondition(Condition::HasBenchCreature(Actor))
            .switch_active(Actor)
            .slot_op(SlotTarget::Selected, SlotAction::HealIfRuleBox(80));
    })?;

    "78" item("Great Haul Net").cats(&[DiscardRecovery])
        .verified("Pick one or both modes: return up to three Water creatures and/or up to three Basic Water Energy from the discard into the deck (at least one card overall), then randomize the deck.")
    => trainer(|b| {
        let creatures = CardFilter::CreatureOfElement(Element::Water);
        let energy = CardFilter::BasicEnergyOfElement(Element::Water);
        b.any_preconditions([discarded(creatures), discarded(energy)]);
        // Every (creatures, energy) split with each side <= 3 and at least 1 card overall.
        b.if_else(
            discarded(energy),
            |b| {
                pick(b, Discard, creatures, 0, 3, ActorDeck, true);
                b.if_else(
                    Condition::LastCountPositive,
                    |b| pick(b, Discard, energy, 0, 3, ActorDeck, true),
                    |b| pick(b, Discard, energy, 1, 3, ActorDeck, true),
                );
            },
            |b| pick(b, Discard, creatures, 1, 3, ActorDeck, true),
        );
        b.shuffle_deck(Actor);
    })?;

    "79" supporter("Philippe").cats(&[DiscardRecovery])
        .verified("Supporter: select one own Metal creature, then move up to 2 basic Metal Energy from the discard pile onto it. Reprint https://limitlesstcg.com/cards/CRI/110 shares this text."),
        reprints [("CRI", "110")]
    => trainer(|b| {
        let metal = CardFilter::BasicEnergyOfElement(Metal);
        b.preconditions([
            Condition::HasBoardMatching {
                seat: Actor,
                filter: BoardFilter::HasElement(Metal),
            },
            Condition::HasZoneMatching {
                seat: Actor,
                zone: PickZone::Discard,
                filter: metal,
                min: 1,
            },
        ])
        .choose_board_slot(Actor, BoardFilter::HasElement(Metal));
        pick(
            b,
            PickZone::Discard,
            metal,
            1,
            2,
            PickDest::AttachToSelectedSlot,
            true,
        );
    })?;

    "80" stadium("Prism Tower").cats(&[DrawCards])
        .draft_src("https://limitlesstcg.com/cards/CRI/80", "Each seat can pay two hand cards for one draw during its turn. Both payment and draw must be possible (https://professorprogram.pokemon.com/news/11518400)."),
        reprints [("CRI", "111")]
    => stadium_draft(|b| {
        b.preconditions([
            Condition::HasHandDiscardable(2),
            Condition::DeckNonEmpty(Actor),
        ]);
        pick(b, Hand, CardFilter::Any, 2, 2, ActorDiscard, false);
        b.draw(Actor, 1);
    })?;

    "81" supporter("Roxie's Performance").cats(&[PlayRestrictionLock])
        .verified("Supporter. During the opponent's next turn, their Poisoned creatures cannot retreat, including creatures that become Poisoned during that turn (checked when retreating). Equivalent printings: https://limitlesstcg.com/cards/CRI/112, https://limitlesstcg.com/cards/CRI/121."),
        reprints [("CRI", "112"), ("CRI", "121")]
    => trainer(|b| {
        b.add_seat_lock(EffectKind::PoisonedCantRetreat, DURING_OPP_NEXT_TURN);
    })?;

    "82" item("Special Red Card").cats(&[HandShuffleDraw])
        .verified("With at most three opposing Prizes left, the opponent randomizes their hand and places it beneath their deck. They draw three if any cards moved."),
        reprints [("CRI", "113")]
    => trainer(|b| {
        b.preconditions([
            Condition::OppPrizesAtMost(3),
            Condition::HandNonEmpty(Opponent),
        ])
        .shuffle_hand_to_bottom_deck(Opponent)
        .when(Condition::LastCountPositive, |b| {
            b.draw(Opponent, 3);
        });
    })?;

    "83" item("Transformation Tome").cats(&[DiscardRecovery])
        .verified_src(
            "https://limitlesstcg.com/cards/CRI/83; https://www.pokemon-card.com/rules/faq/search.php?freeword=%E5%A4%89%E5%8C%96%E3%81%AE%E6%9B%B8&regulation_header_search_item1=all",
            "Play a pair to exchange a friendly Basic in play with one in discard. Attachments, damage, conditions, turns in play and lasting effects carry over. A used Ability stays spent for the turn while a different Ability remains eligible. Check for a knockout against the incoming HP.",
        )
    => trainer(|b| {
        b.preconditions([
            Condition::HasZoneMatching {
                seat: Actor,
                zone: Hand,
                filter: CardFilter::SameSpeciesAsSource,
                min: 1,
            },
            discarded(BASIC),
            Condition::HasBoardMatching { seat: Actor, filter: BoardFilter::Basic },
        ]);
        pick(b, Hand, CardFilter::SameSpeciesAsSource, 1, 1, ActorDiscard, false);
        b.choose_board_slot(Actor, BoardFilter::Basic);
        pick(b, Discard, BASIC, 1, 1, PickDest::SwapSelectedSlotRoot, false);
    })?;

    "84" special_energy("Bubbly Water Energy").typed(Water).cats(&[ContinuousStatModifier])
        .verified("Counts as one Water unit while attached. A Water host is cured of every Special Condition and is immune to new ones while it carries this card."),
        reprints [("DLR", "132")]
    => energy(EnergyProvision::ElementConditionShield(Water));

    "85" special_energy("Magnetic Metal Energy").typed(Metal).cats(&[ContinuousStatModifier])
        .verified("Counts as one Metal unit while attached. A Metal host retreats for nothing.")
    => energy(EnergyProvision::ElementFreeRetreat(Metal));
}
// The compiler assigns species IDs from each name's first printing. An absent
// species resolves to zero, which belongs to no creature in the Standard pool.
pub(super) fn beedrill_filter(
    lookup: impl Fn(&str) -> Option<prizeline_core::CardDefId>,
) -> BoardFilter {
    let species = |name| lookup(name).map_or(0, |id| id.0 + 1);
    BoardFilter::TwoSpecies(species("Beedrill"), species("Beedrill ex"))
}

const fn discarded(filter: CardFilter) -> Condition {
    Condition::HasZoneMatching {
        seat: Actor,
        zone: PickZone::Discard,
        filter,
        min: 1,
    }
}

fn cri_9_attacks(
    mut draft: crate::author::CardDraft,
    predicates: &mut prizeline_core::predicates::Predicates,
) -> Result<crate::author::CardDraft, prizeline_dsl::BuildError> {
    let damaged_bench = slot_pred(
        predicates,
        prizeline_core::predicates::SlotPred {
            position: prizeline_core::predicates::Position::Bench,
            damaged: Some(true),
            ..Default::default()
        },
    )?;
    draft.attacks = vec![
        attack(EnergyCost::single(Element::Fire, 1, 0), 0, |b| {
            b.when(
                Condition::HasBoardMatching {
                    seat: RelSeat::Actor,
                    filter: damaged_bench,
                },
                |b| {
                    b.choose_board_slot(RelSeat::Actor, damaged_bench)
                        .slot_op(SlotTarget::Selected, SlotAction::MoveAllCountersToOppActive);
                },
            );
        })?,
        plain_attack(EnergyCost::single(Element::Fire, 2, 0), 70)?,
    ];
    Ok(draft)
}

fn cri_41_gourgeist_ex_attacks(
    mut draft: CardDraft,
    predicates: &mut Predicates,
) -> Result<CardDraft, BuildError> {
    let damaged_bench = slot_pred(
        predicates,
        SlotPred {
            position: Position::Bench,
            damaged: Some(true),
            ..Default::default()
        },
    )?;
    draft.attacks = vec![
        attack(EnergyCost::single(Element::Psychic, 1, 0), 30, |b| {
            b.deal_scaled_damage(
                30,
                50,
                DamageScale::BoardCount(Actor, damaged_bench),
                false,
            );
        })?,
        attack(EnergyCost::single(Element::Psychic, 2, 0), 140, |b| {
            b.deal_active_damage(140).discard_random_hand(Opponent, 1);
        })?,
    ];
    Ok(draft)
}

fn cri_52_qwilfish_attacks(
    mut draft: CardDraft,
    predicates: &mut Predicates,
) -> Result<CardDraft, BuildError> {
    let not_poisoned = slot_pred(
        predicates,
        SlotPred {
            position: Position::Active,
            missing_condition_mask: COND_POISONED,
            ..Default::default()
        },
    )?;
    draft.attacks = vec![attack(
        EnergyCost::single(Element::Darkness, 1, 0),
        30,
        |b| {
            b.if_else(
                Condition::ActiveMatches {
                    seat: Opponent,
                    filter: not_poisoned,
                },
                |b| {
                    b.deal_active_damage(30);
                },
                |b| {
                    b.deal_active_damage(80);
                },
            );
        },
    )?];
    Ok(draft)
}
