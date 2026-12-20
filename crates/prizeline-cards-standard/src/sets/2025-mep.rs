//! `MEP`: canonical printings, reprint aliases, and card authoring.

use super::shared::*;
use crate::author::{
    AbilityDraft, ability, attack, cost_c, cost_p,
    pick, plain_attack,
};
use crate::traits::*;
use prizeline_core::RelSeat::Opponent;
use prizeline_core::bytecode::{
    DamageScale, HitKind, SlotAction, SlotTarget,
    TargetedHits,
};
use prizeline_core::{
    BoardFilter, COND_BURNED, COND_CONFUSED, COND_PARALYZED,
    COND_POISONED, CardFilter, Condition, Element, EnergyCost, PassiveEffect,
    PickDest, PickZone, RelSeat,
};
use prizeline_dsl::BuildError;

define_set! {
    "MEP";
    prelude {
        use Element::{
            Darkness, Fighting, Fire, Grass, Lightning, Metal, Psychic, Water,
        };
        use PickZone::{Deck, Discard, Hand};
        use RelSeat::Actor;
    }

    "5" basic("Drifloon", Psychic, 70).cats(&[CoinFlipChance, SwitchActive])
        .verified("Basic Psychic, 70 HP, weak Darkness, resists Fighting, retreat 1. One Psychic flips a coin and on heads lets the attacker switch one opposing Benched creature into the Active Spot.")
    => creature(Darkness, 1).resist(Fighting).attacks(vec![attack(cost_p(), 0, |b| {
        b.on_heads(|b| {
            b.when(Condition::HasBenchCreature(Opponent), |b| {
                b.switch_active(Opponent);
            });
        });
    })?]);

    "6" stage1("Drifblim", Psychic, 110)
        .cats(&[ApplySpecialCondition, ActiveAttackDamage, SelfBounceOrShuffle])
        .verified("Stage 1 Psychic from Drifloon, 110 HP, weak Darkness, resists Fighting, retreat 1. One Psychic Confuses the defending Active. Two Psychic deal 110 and return the attacker and all cards attached to it to its owner's hand.")
    => creature(Darkness, 1).resist(Fighting).evolves("Drifloon").attacks(vec![
        attack(cost_p(), 0, |b| {
            b.apply_condition(Opponent, COND_CONFUSED);
        })?,
        attack(EnergyCost::single(Psychic, 2, 0), 110, |b| {
            b.deal_active_damage(110).bounce_or_shuffle_host(false);
        })?,
    ]);

    "8" stage1("Golduck", Water, 120).cats(&[PlayRestrictionLock, ActiveAttackDamage])
        .verified("Stage 1 Water from Psyduck, 120 HP, weak Lightning, retreat 1. Passive Ability shuts down self-KO Abilities on every creature in play for both players. Three Colorless deal 60 plus 20 for each Water Energy unit attached to the attacker.")
    => creature(Lightning, 1)
        .evolves("Psyduck")
        .passive(PassiveEffect::LockSelfKoAbilities)
        .attacks(vec![attack(cost_c(3), 60, |b| {
            b.deal_scaled_damage(60, 20, DamageScale::HostEnergyOfElement(Some(Water)), false);
        })?]);

    "11" basic("Mega Latias ex", Dragon, 280).mega_ex()
        .cats(&[ActiveAttackDamage, SwitchActive, EnergyRemoval])
        .verified("Basic Dragon Mega Evolution ex (three Prizes), 280 HP, no Weakness or Resistance, retreat 1. One Colorless deals 40 and optionally swaps the attacker with a Benched ally. Fire, Psychic, and Colorless deal 300 and discard every Energy attached to the attacker.")
    => no_weakness(1).attacks(vec![
        attack(cost_c(1), 40, |b| {
            b.deal_active_damage(40);
            b.when(Condition::HasBenchCreature(Actor), |b| {
                let stay = b.declare_label();
                let swap = b.declare_label();
                let done = b.declare_label();
                b.choose_mode_to(&[stay, swap])
                    .bind_label(stay)
                    .jump_to(done)
                    .bind_label(swap)
                    .switch_active(Actor)
                    .bind_label(done);
            });
        })?,
        attack(EnergyCost::dual(Fire, 1, Psychic, 1, 1), 300, |b| {
            b.deal_active_damage(300).move_host_energy(
                0,
                ANY_AMOUNT,
                CardFilter::AnyEnergy,
                false,
                false,
            );
        })?,
    ]);

    "14" stage1("Ceruledge", Fire, 140).cats(&[ActiveAttackDamage])
        .verified("Stage 1 Fire from Charcadet, 140 HP, weak Water, retreat 2. One Fire requires discarding 4 Basic Fire Energy cards from hand to deal 220; with fewer than 4 available, the attack does nothing.")
    => creature(Water, 2).evolves("Charcadet").attacks(vec![attack(
        EnergyCost::single(Fire, 1, 0),
        220,
        |b| {
            let fire_basic = CardFilter::BasicEnergyOfElement(Fire);
            b.when(
                Condition::HasZoneMatching {
                    seat: Actor,
                    zone: PickZone::Hand,
                    filter: fire_basic,
                    min: 4,
                },
                |b| {
                    pick(b, PickZone::Hand, fire_basic, 4, 4, PickDest::ActorDiscard, false);
                    b.deal_active_damage(220);
                },
            );
        },
    )?]);

    "15" basic("Zacian", Psychic, 130).cats(&[ActiveAttackDamage])
        .verified("Basic Psychic, 130 HP, weak Metal, retreat 2. Psychic plus Colorless deals 50, or 140 when the opponent has 3 or fewer Prize cards remaining.")
    => creature(Metal, 2).attacks(vec![attack(
        EnergyCost::single(Psychic, 1, 1),
        50,
        |b| {
            b.if_else(
                Condition::OppPrizesAtMost(3),
                |b| {
                    b.deal_active_damage(140);
                },
                |b| {
                    b.deal_active_damage(50);
                },
            );
        },
    )?]);

    "18" basic("Cottonee", Psychic, 60).cats(&[DrawCards])
        .verified("Basic Psychic, 60 HP, weak Metal, retreat 1. One Colorless draws 1 card.")
    => creature(Metal, 1).attacks(vec![attack(cost_c(1), 0, |b| {
        b.draw(Actor, 1);
    })?]);

    "19" stage1("Whimsicott", Psychic, 90).cats(&[ActiveAttackDamage, SwitchActive])
        .verified("Stage 1 Psychic from Cottonee, 90 HP, weak Metal, retreat 1. One Colorless clears all damage from one friendly Benched creature. One Psychic deals 50 and switches the attacker with a Benched ally.")
    => creature(Metal, 1).evolves("Cottonee").attacks(vec![
        attack(cost_c(1), 0, |b| {
            b.choose_board_slot(Actor, BoardFilter::BenchOnly)
                .slot_op(SlotTarget::Selected, SlotAction::Heal(u16::MAX));
        })?,
        attack(cost_p(), 50, |b| {
            b.deal_active_damage(50)
                .when(Condition::HasBenchCreature(Actor), |b| {
                    b.switch_active(Actor);
                });
        })?,
    ]);

    "20" basic("Sneasel", Darkness, 70).cats(&[ActiveAttackDamage])
        .verified("Basic Darkness, 70 HP, weak Grass, retreat 1. One Darkness deals 10; two Darkness deal 30.")
    => creature(Grass, 1).attacks(vec![
        plain_attack(EnergyCost::single(Darkness, 1, 0), 10)?,
        plain_attack(EnergyCost::single(Darkness, 2, 0), 30)?,
    ]);

    "21" stage1("Weavile", Darkness, 90).cats(&[ActiveAttackDamage])
        .verified("Stage 1 Darkness from Sneasel, 90 HP, weak Grass, retreat 1. Two Darkness deal 20, plus 170 more when the attacker has 50 or less HP remaining. A second two-Darkness attack deals 60.")
    => creature(Grass, 1).evolves("Sneasel").attacks(vec![
        attack(EnergyCost::single(Darkness, 2, 0), 20, |b| {
            b.if_else(
                Condition::HostRemainingHpAtMost(50),
                |b| {
                    b.deal_active_damage(190);
                },
                |b| {
                    b.deal_active_damage(20);
                },
            );
        })?,
        plain_attack(EnergyCost::single(Darkness, 2, 0), 60)?,
    ]);

    "22" basic("Charcadet", Fire, 70).cats(&[DeckSearchAndShuffle, ActiveAttackDamage])
        .verified("Basic Fire, 70 HP, weak Water, retreat 2. One Fire searches the deck for up to 2 Basic Energy cards, reveals them, puts them into hand, and shuffles (no-op with an empty deck). A second one-Fire attack deals 10.")
    => creature(Water, 2).attacks(vec![
        attack(EnergyCost::single(Fire, 1, 0), 0, |b| {
            b.when(Condition::DeckNonEmpty(Actor), |b| {
                pick(b, PickZone::Deck, CardFilter::BasicEnergy, 0, 2, PickDest::ActorHand, true);
                b.shuffle_deck(Actor);
            });
        })?,
        plain_attack(EnergyCost::single(Fire, 1, 0), 10)?,
    ]);

    "26" basic("Meloetta", Psychic, 90).cats(&[ActiveAttackDamage])
        .verified("Basic Psychic, 90 HP, weak Darkness, resists Fighting, retreat 1. One Psychic heals 120 damage from one friendly Benched Psychic creature. Psychic plus Colorless deals 50.")
    => creature(Darkness, 1).resist(Fighting).attacks(vec![
        attack(cost_p(), 0, |b| {
            b.choose_board_slot(Actor, BoardFilter::BenchOfElement(Psychic))
                .slot_op(SlotTarget::Selected, SlotAction::Heal(120));
        })?,
        plain_attack(EnergyCost::single(Psychic, 1, 1), 50)?,
    ]);

    "28" stadium("Celebratory Fanfare").cats(&[ContinuousStatModifier])
        .verified("Stadium: once during each player's turn, if at least one of their creatures is damaged, they may heal 10 damage from each of their creatures, immediately ending their turn. Equivalent printing: https://limitlesstcg.com/cards/MEP/120."),
        reprints [("MEP", "120")]
    => stadium_draft(|b| {
        b.precondition(Condition::HasBoardMatching {
            seat: Actor,
            filter: BoardFilter::Damaged,
        })
        .heal_board(Actor, 10)
        .end_turn_after_effect();
    })?;

    "32" stage2("Mega Gardevoir ex", Psychic, 360).mega_ex()
        .cats(&[DeckSearchAndShuffle, ActiveAttackDamage])
        .verified("Stage 2 Psychic Mega Evolution ex (three Prizes) from Kirlia, 360 HP, weak Darkness, resists Fighting, retreat 2. One Psychic searches the deck for up to one Basic Psychic Energy card per Benched ally, attaches each to a distinct Benched ally, and shuffles. A second one-Psychic attack deals 50 per Psychic Energy unit attached across the attacker's board.")
    => creature(Darkness, 2)
        .resist(Fighting)
        .evolves("Kirlia")
        .attacks(vec![
            attack(cost_p(), 0, |b| {
                b.attach_to_distinct_targets(
                    PickZone::Deck,
                    CardFilter::BasicEnergyOfElement(Psychic),
                    BoardFilter::BenchOnly,
                    0,
                    8,
                    0,
                    false,
                    0,
                );
            })?,
            attack(cost_p(), 0, |b| {
                b.deal_scaled_damage(
                    0,
                    50,
                    DamageScale::OwnBoardEnergyOfElement(Some(Psychic)),
                    false,
                );
            })?,
        ]);

    "35" stage2("Mega Emboar ex", Fire, 380).mega_ex().cats(&[ActiveAttackDamage])
        .verified("Stage 2 Fire Mega ex from Pignite (3 Prizes), 380 HP, weak Water, retreat 4. Two Fire plus Colorless deal 320 to the opposing Active and 60 self-damage to the attacker (no Weakness or Resistance on self-damage).")
    => creature(Water, 4)
        .evolves("Pignite")
        .attacks(vec![attack(EnergyCost::single(Fire, 2, 1), 320, |b| {
            b.deal_active_damage(320).self_attack_damage(60);
        })?]);

    "36" stage2("Mega Feraligatr ex", Water, 370).mega_ex().cats(&[ActiveAttackDamage])
        .verified("Stage 2 Water Mega ex from Croconaw (3 Prizes), 370 HP, weak Lightning, retreat 3. Two Water plus Colorless deal 200 to the opposing Active, or 400 in a single hit if that defending Active already has any damage on it.")
    => creature(Lightning, 3)
        .evolves("Croconaw")
        .attacks(vec![attack(EnergyCost::single(Water, 2, 1), 200, |b| {
            b.if_else(
                Condition::ActiveMatches {
                    seat: Opponent,
                    filter: BoardFilter::Damaged,
                },
                |b| {
                    b.deal_active_damage(400);
                },
                |b| {
                    b.deal_active_damage(200);
                },
            );
        })?]);

    "37" basic("Bulbasaur", Grass, 80).cats(&[ActiveAttackDamage])
        .verified("Basic Grass, 80 HP, weak Fire, retreat 2. One Grass deals 10 to the opposing Active and heals 10 damage from the attacker.")
    => creature(Fire, 2).attacks(vec![attack(EnergyCost::single(Grass, 1, 0), 10, |b| {
        b.deal_active_damage(10).heal_active(10);
    })?]);

    "38" basic("Charmander", Fire, 80).cats(&[ActiveAttackDamage, EnergyRemoval])
        .verified("Ember hits for 30 before its user discards one attached Energy of its choice.")
    => creature(Water, 2).attacks(vec![energy_discard_attack(EnergyCost::single(Fire, 1, 0), 30, 1, None)?]);

    "39" basic("Squirtle", Water, 80).cats(&[ActiveAttackDamage, CoinFlipChance, ApplySpecialCondition])
        .verified("Basic Water, 80 HP, weak Lightning, retreat 2. One Water deals 10 and flips a coin; heads Paralyzes the opposing Active.")
    => creature(Lightning, 2).attacks(vec![attack(EnergyCost::single(Water, 1, 0), 10, |b| {
        b.deal_active_damage(10).on_heads(|b| {
            b.apply_condition(Opponent, COND_PARALYZED);
        });
    })?]);

    "40" basic("Turtwig", Grass, 90).cats(&[ActiveAttackDamage])
        .verified("Basic Grass, 90 HP, weak Fire, retreat 3. Two Grass plus Colorless deal a plain 60.")
    => creature(Fire, 3).attacks(vec![plain_attack(EnergyCost::single(Grass, 2, 1), 60)?]);

    "41" basic("Chimchar", Fire, 60).cats(&[CoinFlipChance, ActiveAttackDamage])
        .verified("Basic Fire, 60 HP, weak Water, retreat 1. Two Colorless flip three coins and deal a single hit of 20 per heads (0 on all tails).")
    => creature(Water, 1).attacks(vec![attack(cost_c(2), 0, |b| damage_per_heads(b, 3, 20))?]);

    "42" basic("Piplup", Water, 70).cats(&[ActiveAttackDamage])
        .verified("Basic Water, 70 HP, weak Lightning, retreat 1. One Water deals a plain 20.")
    => creature(Lightning, 1).attacks(vec![plain_attack(EnergyCost::single(Water, 1, 0), 20)?]);

    "43" basic("Rowlet", Grass, 70).cats(&[ActiveAttackDamage])
        .verified("Basic Grass, 70 HP, weak Fire, retreat 1. Two Colorless deal a plain 20.")
    => creature(Fire, 1).attacks(vec![plain_attack(cost_c(2), 20)?]);

    "44" basic("Litten", Fire, 70).cats(&[ActiveAttackDamage, ApplySpecialCondition])
        .verified("Basic Fire, 70 HP, weak Water, retreat 1. Two Fire deal 20 and Burn the opposing Active.")
    => creature(Water, 1).attacks(vec![attack(EnergyCost::single(Fire, 2, 0), 20, |b| {
        b.deal_active_damage(20)
            .apply_condition(Opponent, COND_BURNED);
    })?]);

    "45" basic("Popplio", Water, 70).cats(&[ActiveAttackDamage, ApplySpecialCondition])
        .verified("Basic Water, 70 HP, weak Lightning, retreat 1. Two Water deal 20 and Confuse the opposing Active.")
    => creature(Lightning, 1).attacks(vec![attack(EnergyCost::single(Water, 2, 0), 20, |b| {
        b.deal_active_damage(20)
            .apply_condition(Opponent, COND_CONFUSED);
    })?]);

    "46" basic("Chikorita", Grass, 70).cats(&[ActiveAttackDamage])
        .verified("Basic Grass, 70 HP, weak Fire, retreat 1. Grass plus Colorless deals a plain 30.")
    => creature(Fire, 1).attacks(vec![plain_attack(EnergyCost::single(Grass, 1, 1), 30)?]);

    "47" basic("Cyndaquil", Fire, 70).cats(&[ActiveAttackDamage])
        .verified("Basic Fire, 70 HP, weak Water, retreat 1. Fire plus two Colorless deals a plain 40.")
    => creature(Water, 1).attacks(vec![plain_attack(EnergyCost::single(Fire, 1, 2), 40)?]);

    "48" basic("Totodile", Water, 80).cats(&[ActiveAttackDamage])
        .verified("Basic Water, 80 HP, weak Lightning, retreat 2. Two Water plus Colorless deal a plain 50.")
    => creature(Lightning, 2).attacks(vec![plain_attack(EnergyCost::single(Water, 2, 1), 50)?]);

    "49" basic("Snivy", Grass, 60).cats(&[ActiveAttackDamage])
        .verified("Basic Grass, 60 HP, weak Fire, retreat 1. One Colorless deals a plain 20.")
    => creature(Fire, 1).attacks(vec![plain_attack(cost_c(1), 20)?]);

    "50" basic("Tepig", Fire, 80).cats(&[ActiveAttackDamage, EnergyRemoval])
        .verified("Basic Fire, 80 HP, weak Water, retreat 2. Two Fire deal 40, then the attacker discards one attached Energy card of its choice.")
    => creature(Water, 2).attacks(vec![energy_discard_attack(EnergyCost::single(Fire, 2, 0), 40, 1, None)?]);

    "51" basic("Oshawott", Water, 70).cats(&[CoinFlipChance, ActiveAttackDamage])
        .verified("Basic Water, 70 HP, weak Lightning, retreat 1. Water plus Colorless flips a coin and deals a single hit of 40 on heads or 10 on tails.")
    => creature(Lightning, 1).attacks(vec![attack(EnergyCost::single(Water, 1, 1), 10, |b| {
        flip_damage(b, 40, 10);
    })?]);

    "52" basic("Grookey", Grass, 70).cats(&[ActiveAttackDamage])
        .verified("Basic Grass, 70 HP, weak Fire, retreat 1. Two Grass deal a plain 40.")
    => creature(Fire, 1).attacks(vec![plain_attack(EnergyCost::single(Grass, 2, 0), 40)?]);

    "53" basic("Scorbunny", Fire, 70).cats(&[CoinFlipChance, ActiveAttackDamage])
        .verified("Basic Fire, 70 HP, weak Water, retreat 1. Fire plus Colorless flips two coins and deals a single hit of 20 per heads (0 on double tails).")
    => creature(Water, 1).attacks(vec![attack(EnergyCost::single(Fire, 1, 1), 0, |b| {
        b.coin_flip(
            |b| {
                flip_damage(b, 40, 20);
            },
            |b| {
                flip_damage(b, 20, 0);
            },
        );
    })?]);

    "54" basic("Sobble", Water, 70).cats(&[ActiveAttackDamage])
        .verified("Basic Water, 70 HP, weak Lightning, retreat 1. Water plus two Colorless deals a plain 40.")
    => creature(Lightning, 1).attacks(vec![plain_attack(EnergyCost::single(Water, 1, 2), 40)?]);

    "55" basic("Treecko", Grass, 70).cats(&[ActiveAttackDamage])
        .verified("Basic Grass, 70 HP, weak Fire, retreat 1. One Grass deals a plain 20.")
    => creature(Fire, 1).attacks(vec![plain_attack(EnergyCost::single(Grass, 1, 0), 20)?]);

    "56" basic("Torchic", Fire, 60).cats(&[ActiveAttackDamage])
        .verified("Basic Fire, 60 HP, weak Water, retreat 1. One Colorless deals a plain 20.")
    => creature(Water, 1).attacks(vec![plain_attack(cost_c(1), 20)?]);

    "57" basic("Mudkip", Water, 70).cats(&[ActiveAttackDamage])
        .verified("Basic Water, 70 HP, weak Lightning, retreat 1. Two Water deal 40 damage.")
    => creature(Lightning, 1).attacks(vec![plain_attack(EnergyCost::single(Water, 2, 0), 40)?]);

    "58" basic("Chespin", Grass, 70).cats(&[CoinFlipChance, ActiveAttackDamage])
        .verified("Basic Grass, 70 HP, weak Fire, retreat 2. Grass plus Colorless flips four coins and deals a single hit of 10 per heads (zero heads deals nothing).")
    => creature(Fire, 2).attacks(vec![attack(
        EnergyCost::single(Grass, 1, 1),
        0,
        |b| damage_per_heads(b, 4, 10),
    )?]);

    "59" basic("Fennekin", Fire, 70).cats(&[ActiveAttackDamage])
        .verified("Basic Fire, 70 HP, weak Water, retreat 1. Fire plus Colorless deals 30 damage.")
    => creature(Water, 1).attacks(vec![plain_attack(EnergyCost::single(Fire, 1, 1), 30)?]);

    "60" basic("Froakie", Water, 70).cats(&[ActiveAttackDamage])
        .verified("Basic Water, 70 HP, weak Lightning, retreat 1 (distinct from TWM 56 and CRI 20). Two Colorless deal 20 damage.")
    => creature(Lightning, 1).attacks(vec![plain_attack(cost_c(2), 20)?]);

    "61" basic("Sprigatito", Grass, 70).cats(&[ActiveAttackDamage])
        .verified("Basic Grass, 70 HP, weak Fire, retreat 1. Grass plus two Colorless deal 40 damage.")
    => creature(Fire, 1).attacks(vec![plain_attack(EnergyCost::single(Grass, 1, 2), 40)?]);

    "62" basic("Fuecoco", Fire, 90).cats(&[ActiveAttackDamage, EnergyRemoval])
        .verified("Basic Fire, 90 HP, weak Water, retreat 3. Two Fire plus Colorless deal 70 and discard one attached Energy chosen by the attacker.")
    => creature(Water, 3).attacks(vec![energy_discard_attack(EnergyCost::single(Fire, 2, 1), 70, 1, None)?]);

    "63" basic("Quaxly", Water, 70).cats(&[ActiveAttackDamage])
        .verified("Basic Water, 70 HP, weak Lightning, retreat 1. Water plus Colorless deals 30 damage.")
    => creature(Lightning, 1).attacks(vec![plain_attack(EnergyCost::single(Water, 1, 1), 30)?]);

    "64" stage2("Serperior", Grass, 160).cats(&[ActiveAttackDamage])
        .verified("Stage 2 Grass from Servine, 160 HP, weak Fire, retreat 2. One Grass deals 20 per friendly creature in play. Three Grass deal 100, or 250 when Rosa's Encouragement is in the owner's discard pile.")
    => creature(Fire, 2).evolves("Servine").attacks(vec![
        attack(EnergyCost::single(Grass, 1, 0), 0, |b| {
            b.deal_scaled_damage(0, 20, DamageScale::BoardCount(Actor, BoardFilter::Any), false);
        })?,
        attack(EnergyCost::single(Grass, 3, 0), 100, |b| {
            b.if_else(
                discarded(CardFilter::HasSpecies(registry_species("Rosa's Encouragement")), 1),
                |b| {
                    b.deal_active_damage(250);
                },
                |b| {
                    b.deal_active_damage(100);
                },
            );
        })?,
    ]);

    "76" stage2("Crobat", Darkness, 130)
        .cats(&[DeckSearchAndShuffle, ActiveAttackDamage, ApplySpecialCondition])
        .verified("Stage 2 Darkness from Golbat, 130 HP, weak Lightning, resists Fighting, retreat 1. Once per turn per copy while Active, privately choose one card from the deck, shuffle the deck, and place that card on top. One Darkness deals 80 and leaves the opposing Active both Confused and Poisoned.")
    => creature(Lightning, 1)
        .resist(Fighting)
        .evolves("Golbat")
        .ability(ability(None, false, |b| {
            b.preconditions([Condition::HostIsActive, Condition::DeckNonEmpty(Actor)]);
            // `ActorTopDeckOrdered` with `PickZone::Deck` shuffles before placing on top.
            pick(
                b,
                PickZone::Deck,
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

    "80" basic("Fennekin", Fire, 70).cats(&[DeckSearchAndShuffle, ActiveAttackDamage])
        .verified("Basic Fire, 70 HP, weak Water, retreat 1 (distinct from MEP 59). One Colorless searches the deck for zero to two Basic creatures for the Bench and shuffles (does nothing if the deck is empty or Bench is full). One Fire deals 10 damage.")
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

    "83" stage1("Slowbro", Psychic, 130).cats(&[ActiveAttackDamage])
        .verified("Stage 1 Psychic from Slowpoke, 130 HP, weak Darkness, resists Fighting, retreat 3. One Psychic deals 50, or 210 when its owner holds zero cards in hand. Three Colorless deal 110 damage.")
    => creature(Darkness, 3)
        .resist(Fighting)
        .evolves("Slowpoke")
        .attacks(vec![
            attack(cost_p(), 50, |b| {
                b.if_else(
                    Condition::HandNonEmpty(Actor),
                    |b| {
                        b.deal_active_damage(50);
                    },
                    |b| {
                        b.deal_active_damage(210);
                    },
                );
            })?,
            plain_attack(cost_c(3), 110)?,
        ]);

    "89" basic("Mega Zeraora ex", Lightning, 270).mega_ex()
        .cats(&[ActiveAttackDamage, SwitchActive])
        .verified("Basic Lightning Mega ex (3 Prizes), 270 HP, weak Fighting, retreat 1. Single Lightning scales at 60 per attached Lightning Energy unit on the attacker. Triple Lightning deals 150 and swaps the attacker with a friendly Benched creature when one exists.")
    => creature(Fighting, 1).attacks(vec![
        attack(EnergyCost::single(Lightning, 1, 0), 0, |b| {
            b.deal_scaled_damage(
                0,
                60,
                DamageScale::HostEnergyOfElement(Some(Lightning)),
                false,
            );
        })?,
        attack(EnergyCost::single(Lightning, 3, 0), 150, |b| {
            b.deal_active_damage(150)
                .when(Condition::HasBenchCreature(Actor), |b| {
                    b.switch_active(Actor);
                });
        })?,
    ]);

    "94" stage1("Alolan Exeggutor", Grass, 150)
        .cats(&[ContinuousStatModifier, ActiveAttackDamage])
        .verified("Stage 1 Grass from Exeggcute, 150 HP, weak Fire, retreat 4. Ability adds 250 max HP while this creature carries six or more Grass Energy units (inactive if Abilities are locked). Grass plus three Colorless deal 150 and recover 50 damage from the Active.")
    => creature(Fire, 4)
        .evolves("Exeggcute")
        .gated_passive(
            Some(Condition::HostEnergyUnitsAtLeast {
                element: Some(Grass),
                min: 6,
            }),
            PassiveEffect::MaxHpBonus { amount: 250 },
        )
        .attacks(vec![attack(EnergyCost::single(Grass, 1, 3), 150, |b| {
            b.deal_active_damage(150).heal_active(50);
        })?]);

    "95" stage1("Lucario", Fighting, 120).cats(&[ActiveAttackDamage, BenchSnipeDamage])
        .verified("Stage 1 Fighting from Riolu, 120 HP, weak Psychic, retreat 2. Two Fighting plus Colorless deal 100 to the opposing Active and 60 to one opposing Benched creature (no Weakness or Resistance on the Bench). Equivalent printing: https://limitlesstcg.com/cards/30C/83."),
        reprints [("30C", "83")]
    => creature(Psychic, 2).evolves("Riolu").attacks(vec![attack(
        EnergyCost::single(Fighting, 2, 1),
        100,
        |b| {
            b.deal_active_damage(100)
                .bench_snipe_filtered(60, BoardFilter::BenchOnly, false, 1);
        },
    )?]);

    "96" basic("Moltres", Fire, 120)
        .cats(&[ActiveAttackDamage, EnergyRemoval])
        .verified("Basic Fire, 120 HP, weak Water, retreat 1; distinct from PFL/14. Once per turn per copy, while friendly Articuno and Zapdos are both in play, attach one basic Fire Energy from hand to this creature. Two Fire plus Colorless deal 130 and discard two Energy units from the attacker.")
    => creature(Water, 1)
        .ability(mep_96_trio_energy_ability("Articuno", "Zapdos", Fire)?)
        .attacks(vec![attack(EnergyCost::single(Fire, 2, 1), 130, |b| {
            b.deal_active_damage(130).discard_host_energy_by_units(2);
        })?]);

    "97" basic("Articuno", Water, 120)
        .cats(&[ActiveAttackDamage, BenchSnipeDamage])
        .verified("Basic Water, 120 HP, weak Metal, retreat 1. Once per turn per copy, while friendly Moltres and Zapdos are both in play, attach one basic Water Energy from hand to this creature. Two Water plus Colorless deal 30 to the opposing Active (with W/R) and 30 to each opposing Benched creature (without W/R; Bench shields apply).")
    => creature(Metal, 1)
        .ability(mep_96_trio_energy_ability("Moltres", "Zapdos", Water)?)
        .attacks(vec![attack(EnergyCost::single(Water, 2, 1), 0, |b| {
            b.deal_active_damage(30).targeted_hits(TargetedHits {
                seat: Opponent,
                filter: BoardFilter::BenchOnly,
                picks: 0,
                distinct: false,
                all_matching: true,
                per_slot_coin: false,
                base: 30,
                per_unit: 0,
                scale: DamageScale::None,
                kind: HitKind::Damage {
                    apply_wr: false,
                    ignore_effects: false,
                },
            });
        })?]);

    "98" basic("Zapdos", Lightning, 120)
        .cats(&[ActiveAttackDamage])
        .verified("Basic Lightning, 120 HP, weak Fighting, retreat 1. Once per turn per copy, while friendly Moltres and Articuno are both in play, attach one basic Lightning Energy from hand to this creature. Three Lightning plus Colorless deal 210 to the opposing Active and 60 recoil damage to the attacker.")
    => creature(Fighting, 1)
        .ability(mep_96_trio_energy_ability("Moltres", "Articuno", Lightning)?)
        .attacks(vec![attack(EnergyCost::single(Lightning, 3, 1), 210, |b| {
            b.deal_active_damage(210).self_attack_damage(60);
        })?]);

    "101" stage1("Nidorina", Darkness, 90)
        .cats(&[ActiveAttackDamage])
        .verified("Stage 1 Darkness from Nidoran♀, 90 HP, weak Fighting, retreat 2; distinct from DLR/56. Once per turn per copy, remove 30 damage from one damaged friendly creature. Two Colorless deal 30.")
    => creature(Fighting, 2)
        .evolves("Nidoran♀")
        .ability(ability(None, false, |b| {
            b.precondition(Condition::HasBoardMatching {
                seat: Actor,
                filter: BoardFilter::Damaged,
            })
            .choose_board_slot(Actor, BoardFilter::Damaged)
            .slot_op(SlotTarget::Selected, SlotAction::Heal(30));
        })?)
        .attacks(vec![plain_attack(cost_c(2), 30)?]);

    "102" basic("Victini", Fire, 80)
        .cats(&[DeckSearchAndShuffle, ActiveAttackDamage])
        .verified("Basic Fire, 80 HP, weak Water, retreat 1; distinct from SSP/21. One Colorless privately benches up to two Basic creatures from deck and shuffles (no-op on empty deck or full Bench). Fire plus Colorless deals 50.")
    => creature(Water, 1).attacks(vec![
        attack(cost_c(1), 0, |b| {
            b.when(Condition::DeckNonEmpty(Actor), |b| {
                b.when(Condition::HasBenchSpace(Actor), |b| {
                    pick(b, Deck, BASIC, 0, 2, PickDest::ActorBench, false);
                    b.shuffle_deck(Actor);
                });
            });
        })?,
        plain_attack(EnergyCost::single(Fire, 1, 1), 50)?,
    ]);

    "103" basic("Zeraora", Lightning, 110)
        .cats(&[ActiveAttackDamage, DrawCards, BenchSnipeDamage])
        .verified("Basic Lightning, 110 HP, weak Fighting, retreat 1; distinct from DRI/78. One Colorless deals 20 and draws a card. Lightning plus Colorless deals 50 to the Active and 20 to one opposing Benched creature (without W/R; Bench shields apply).")
    => creature(Fighting, 1).attacks(vec![
        attack(cost_c(1), 20, |b| {
            b.deal_active_damage(20).draw(Actor, 1);
        })?,
        attack(EnergyCost::single(Lightning, 1, 1), 50, |b| {
            b.deal_active_damage(50)
                .bench_snipe_filtered(20, BoardFilter::BenchOnly, false, 1);
        })?,
    ]);

    "104" basic("Mewtwo", Psychic, 130)
        .cats(&[DiscardRecovery, ActiveAttackDamage, EnergyRemoval])
        .verified("Basic Psychic, 130 HP, weak Darkness, resist Fighting, retreat 2. One Psychic picks one friendly creature and attaches up to two basic Energy cards from the public discard pile to it. Two Psychic plus Colorless deal 120 and discard one attached Energy card from the attacker.")
    => creature(Darkness, 2).resist(Fighting).attacks(vec![
        attack(cost_p(), 0, |b| {
            b.when(
                Condition::HasZoneMatching {
                    seat: Actor,
                    zone: Discard,
                    filter: CardFilter::BasicEnergy,
                    min: 1,
                },
                |b| {
                    b.choose_board_slot(Actor, BoardFilter::Any);
                    pick(
                        b,
                        Discard,
                        CardFilter::BasicEnergy,
                        0,
                        2,
                        PickDest::AttachToSelectedSlot,
                        true,
                    );
                },
            );
        })?,
        energy_discard_attack(EnergyCost::single(Psychic, 2, 1), 120, 1, None)?,
    ]);

    "105" basic("Mew", Psychic, 60)
        .cats(&[ActiveAttackDamage])
        .verified("Basic Psychic, 60 HP, weak Darkness, resist Fighting, retreat 1. Two Psychic deal 10 plus 40 per Energy unit attached to the opposing Active.")
    => creature(Darkness, 1).resist(Fighting).attacks(vec![attack(
        EnergyCost::single(Psychic, 2, 0),
        10,
        |b| {
            b.deal_scaled_damage(10, 40, DamageScale::OppActiveAttachedEnergy, false);
        },
    )?]);

    "107" basic("Pikachu ex", Lightning, 190).ex()
        .cats(&[DeckSearchAndShuffle, ActiveAttackDamage, EnergyRemoval])
        .verified("Basic Lightning ex (2 Prizes), 190 HP, weak Fighting, retreat 1. One Colorless privately benches any number of Basic creatures from deck (capped by open Bench space) and shuffles. Two Lightning plus Colorless deal 200 and discard every Energy attached to the attacker.")
    => creature(Fighting, 1).attacks(vec![
        attack(cost_c(1), 0, |b| {
            b.when(Condition::DeckNonEmpty(Actor), |b| {
                b.when(Condition::HasBenchSpace(Actor), |b| {
                    pick(b, Deck, BASIC, 0, ANY_AMOUNT, PickDest::ActorBench, false);
                    b.shuffle_deck(Actor);
                });
            });
        })?,
        attack(EnergyCost::single(Lightning, 2, 1), 200, |b| {
            b.deal_active_damage(200)
                .move_host_energy(0, ANY_AMOUNT, CardFilter::AnyEnergy, false, false);
        })?,
    ]);

    "108" stage1("Espeon ex", Psychic, 260).ex()
        .cats(&[ActiveAttackDamage])
        .verified("Stage 1 Psychic ex from Eevee (2 Prizes), 260 HP, weak Darkness, resist Fighting, retreat 1. Psychic plus Colorless deals 30 for each friendly creature currently in play.")
    => creature(Darkness, 1)
        .resist(Fighting)
        .evolves("Eevee")
        .attacks(vec![attack(EnergyCost::single(Psychic, 1, 1), 0, |b| {
            b.deal_scaled_damage(0, 30, DamageScale::BoardCount(Actor, BoardFilter::Any), false);
        })?]);

    "109" basic("Pikachu ex", Lightning, 190).ex()
        .cats(&[ActiveAttackDamage])
        .verified("Basic Lightning ex (2 Prizes), 190 HP, weak Fighting, retreat 1; distinct from MEP/107. One Lightning lets the owner attach any number of basic Energy cards from hand across friendly creatures freely. Two Lightning plus Colorless deal 200 to the opposing Active and 30 recoil damage to the attacker.")
    => creature(Fighting, 1).attacks(vec![
        attack(EnergyCost::single(Lightning, 1, 0), 0, |b| {
            pick(
                b,
                Hand,
                CardFilter::BasicEnergy,
                0,
                ANY_AMOUNT,
                PickDest::AttachToMatchingActorSlots(BoardFilter::Any),
                false,
            );
        })?,
        attack(EnergyCost::single(Lightning, 2, 1), 200, |b| {
            b.deal_active_damage(200).self_attack_damage(30);
        })?,
    ]);

    "110" stage1("Umbreon ex", Darkness, 270).ex().cats(&[ActiveAttackDamage])
        .verified("Stage 1 Darkness ex from Eevee, 270 HP, Grass weakness, retreat 2. Darkness plus Colorless deals 100, or 240 when the opposing Active already has damage on it.")
    => creature(Grass, 2).evolves("Eevee").attacks(vec![attack(
        EnergyCost::single(Darkness, 1, 1),
        100,
        |b| {
            b.if_else(
                Condition::ActiveMatches {
                    seat: Opponent,
                    filter: BoardFilter::Damaged,
                },
                |b| {
                    b.deal_active_damage(240);
                },
                |b| {
                    b.deal_active_damage(100);
                },
            );
        },
    )?]);

    "115" basic("Spritzee", Psychic, 70).cats(&[ActiveAttackDamage])
        .verified("Basic Psychic, 70 HP, Metal weakness, retreat 1. One Colorless heals up to 30 damage from one chosen friendly creature. One Psychic deals 10.")
    => creature(Metal, 1).attacks(vec![
        attack(cost_c(1), 0, |b| {
            b.choose_board_slot(Actor, BoardFilter::Any)
                .slot_op(SlotTarget::Selected, SlotAction::Heal(30));
        })?,
        plain_attack(cost_p(), 10)?,
    ]);

    "117" basic("Kyogre", Water, 150).cats(&[ActiveAttackDamage, BenchSnipeDamage])
        .verified("Basic Water, 150 HP, Lightning weakness, retreat 3. Water plus Colorless deals 40. Two Water plus Colorless deal 100, and when a Legendary Stadium is in play also deal 50 damage to each opposing Benched creature without Weakness or Resistance.")
    => creature(Lightning, 3).attacks(vec![
        plain_attack(EnergyCost::single(Water, 1, 1), 40)?,
        attack(EnergyCost::single(Water, 2, 1), 100, |b| {
            b.deal_active_damage(100);
            b.when(
                Condition::StadiumMatches(CardFilter::HasTrait(TRAIT_LEGENDARY)),
                |b| {
                    b.targeted_hits(TargetedHits {
                        seat: Opponent,
                        filter: BoardFilter::BenchOnly,
                        picks: 0,
                        distinct: false,
                        all_matching: true,
                        per_slot_coin: false,
                        base: 50,
                        per_unit: 0,
                        scale: DamageScale::None,
                        kind: HitKind::Damage {
                            apply_wr: false,
                            ignore_effects: false,
                        },
                    });
                },
            );
        })?,
    ]);
}

fn mep_96_trio_energy_ability(
    partner_a: &'static str,
    partner_b: &'static str,
    element: Element,
) -> Result<AbilityDraft, BuildError> {
    ability(None, false, |b| {
        let energy = CardFilter::BasicEnergyOfElement(element);
        b.precondition(Condition::HasBoardMatching {
            seat: RelSeat::Actor,
            filter: BoardFilter::HasSpecies(registry_species(partner_a)),
        })
        .precondition(Condition::HasBoardMatching {
            seat: RelSeat::Actor,
            filter: BoardFilter::HasSpecies(registry_species(partner_b)),
        })
        .precondition(Condition::HasZoneMatching {
            seat: RelSeat::Actor,
            zone: PickZone::Hand,
            filter: energy,
            min: 1,
        });
        pick(
            b,
            PickZone::Hand,
            energy,
            1,
            1,
            PickDest::AttachToHost,
            false,
        );
    })
}
