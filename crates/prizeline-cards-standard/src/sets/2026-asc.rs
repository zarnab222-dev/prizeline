//! `ASC` — Ascended Heroes: canonical printings, reprint aliases, and card authoring.

use super::shared::*;
use crate::author::{
    AbilityDraft, CardDraft, ability, attack, cost_c, pick, plain_attack, prog, trigger,
};
use crate::traits::{TRAIT_HOP, TRAIT_TEAM_ROCKET};
use prizeline_core::RelSeat::{Actor, Opponent};
use prizeline_core::bytecode::{AttackerAction, DamageScale, HostLockKind, SlotTarget};
use prizeline_core::spec::{CostScope, EnergyProvision};
use prizeline_core::{
    BoardFilter, COND_ASLEEP, COND_BURNED, COND_PARALYZED, CardFilter, Condition, EffectKind,
    Element, EnergyCost, PassiveEffect, PickDest, PickZone, RelSeat, TriggerKind,
};
use prizeline_dsl::ProgramBuilder;

define_set! {
    "ASC";
    prelude {
        use Element::{Colorless, Darkness, Fighting, Fire, Grass, Lightning, Metal, Psychic, Water};
        use PickDest::{ActorDiscard, ActorHand};
        use PickZone::{Deck, Hand};
        use RelSeat::Actor;
        let water = EnergyCost::single(Water, 1, 0);
        let dragon_cost = EnergyCost::dual(Water, 1, Lightning, 1, 0);
    }

    "8" basic("Chikorita", Grass, 70).cats(&[ActiveAttackDamage])
        .verified("One Colorless reduces the defender's outgoing damage by 20 on its next turn. Two Grass deal 30.")
    => creature(Fire, 1).attacks(vec![
        attack(cost_c(1), 0, |b| {
            b.apply_host_lock(HostLockKind::OppOutgoingDamagePenalty(20), 2);
        })?,
        plain_attack(EnergyCost::single(Element::Grass, 2, 0), 30)?,
    ]);

    "9" stage1("Bayleef", Grass, 100).cats(&[ActiveAttackDamage])
        .verified("Two Grass units pay for a 60-damage attack.")
    => creature(Fire, 2)
        .evolves("Chikorita")
        .attacks(vec![plain_attack(EnergyCost::single(Grass, 2, 0), 60)?]);

    "10" stage2("Mega Meganium ex", Grass, 360).mega_ex().cats(&[ActiveAttackDamage])
        .verified("Three Colorless pay for 70 damage plus 50 per Grass unit on the attacker.")
    => creature(Fire, 2)
        .evolves("Bayleef")
        .attacks(vec![attack(cost_c(3), 70, |b| {
            b.deal_scaled_damage(70, 50, DamageScale::HostEnergyOfElement(Some(Grass)), false);
        })?]);

    "16" basic("Budew", Grass, 30).cats(&[ActiveAttackDamage, PlayRestrictionLock])
        .draft("Zero-energy attack applying next-turn opponent Item lock"),
        reprints [("PRE", "4")]
    => creature(Fire, 0).attacks(vec![attack(EnergyCost::FREE, 10, |b| {
        b.deal_active_damage(10)
            .add_seat_lock(EffectKind::ItemLock, 2);
    })?]);

    "20" basic("Charmander", Fire, 80).cats(&[ActiveAttackDamage])
        .verified("Fire Claws hits for 30 with one Fire and one additional Energy.")
    => creature(Element::Water, 1).attacks(vec![plain_attack(
        EnergyCost::single(Element::Fire, 1, 1),
        30,
    )?]);

    "22" stage2("Mega Charizard Y ex", Fire, 360).mega_ex()
        .cats(&[ActiveAttackDamage, BenchSnipeDamage, EnergyRemoval])
        .verified("Mega Evolution ex (three Prizes). Two Fire plus one more: pay three Energy units off the attacker, then hit any single opposing creature for 280; Weakness and Resistance only count against the Active.")
    => creature(Element::Water, 1)
        .evolves("Charmeleon")
        .attacks(vec![attack(EnergyCost::single(Fire, 2, 1), 280, |b| {
            b.bench_snipe_filtered(280, BoardFilter::Any, false, 1)
                .discard_host_energy_by_units(3);
        })?]);

    "27" basic("Numel", Fire, 80).cats(&[ReactiveTrigger, ApplySpecialCondition, ActiveAttackDamage])
        .verified("Basic Fire, 80 HP, weak Water, retreat 3. Ability: whenever this creature is in the Active Spot and is damaged by an attack from an opposing creature (even if Knocked Out), the attacking creature is now Burned (only while it is still Active). Fire plus Colorless deals 20. Equivalent printing: https://limitlesstcg.com/cards/ASC/223."),
        reprints [("ASC", "223")]
    => creature(Water, 3)
        .trigger(trigger(TriggerKind::OnActiveDamagedByOppAttack, false, None, |b| {
            b.act_on_attacker(AttackerAction::ApplyCondition(COND_BURNED));
        })?)
        .attacks(vec![plain_attack(EnergyCost::single(Fire, 1, 1), 20)?]);

    "39" basic("Psyduck", Water, 70).cats(&[PlayRestrictionLock, ActiveAttackDamage])
        .draft("Suppress self-knockout abilities on both sides of the field."),
        reprints [("ASC", "226"), ("MEP", "7")]
    => creature(Lightning, 1)
        .passive(PassiveEffect::LockSelfKoAbilities)
        .attacks(vec![plain_attack(cost_c(2), 20)?]);

    "46" basic("Snorunt", Water, 70).cats(&[ActiveAttackDamage])
        .verified("Deals 10 for one Water and has Metal weakness.")
    => creature(Metal, 1).attacks(vec![plain_attack(water, 10)?]);

    "47" stage1("Mega Froslass ex", Water, 310).mega_ex()
        .cats(&[ActiveAttackDamage, ApplySpecialCondition])
        .verified("Scales by 50 per opposing hand card. Its other attack deals 150 and inflicts Sleep.")
    => creature(Metal, 1).evolves("Snorunt").attacks(vec![
        attack(water, 0, |b| {
            b.deal_scaled_damage(0, 50, DamageScale::HandSize(Opponent), false);
        })?,
        attack(EnergyCost::single(Water, 1, 2), 150, |b| {
            b.deal_active_damage(150)
                .apply_condition(Opponent, COND_ASLEEP);
        })?,
    ]);

    "48" basic("Regice ex", Water, 230).ex()
        .cats(&[DiscardRecovery, ActiveAttackDamage, EnergyRemoval, ApplySpecialCondition])
        .verified("The first attack attaches up to two Basic Water Energy cards from discard onto itself. The second deals 140, discards two Energy units from itself, and leaves the opposing Active Paralyzed.")
    => creature(Element::Metal, 3).attacks(vec![
        attack(cost_c(1), 0, |b| {
            pick(
                b,
                PickZone::Discard,
                CardFilter::BasicEnergyOfElement(Water),
                0,
                2,
                PickDest::AttachToHost,
                true,
            );
        })?,
        attack(EnergyCost::single(Water, 1, 3), 140, |b| {
            b.deal_active_damage(140)
                .discard_host_energy_by_units(2)
                .apply_condition(Opponent, COND_PARALYZED);
        })?,
    ]);

    "59" basic("Tynamo", Lightning, 40)
        .verified("Hold Still removes one damage counter from the attacker."),
        reprints [("BLK", "30"), ("BLK", "113")]
    => creature(Fighting, 0).attacks(vec![attack(cost_c(1), 0, |b| {
        b.heal_active(10);
    })?]);

    "60" stage1("Eelektrik", Lightning, 90).cats(&[DiscardRecovery, ActiveAttackDamage])
        .verified("Dynamotor recovers one discarded Basic Lightning onto a friendly reserve. Each copy can activate once per turn. Electric Ball hits for 50."),
        reprints [("BLK", "31"), ("BLK", "114")]
    => creature(Fighting, 2)
        .evolves("Tynamo")
        .ability(ability(None, false, |b| {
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
        })?)
        .attacks(vec![plain_attack(EnergyCost::single(Lightning, 2, 1), 50)?]);

    "61" stage2("Mega Eelektross ex", Lightning, 350).mega_ex()
        .cats(&[BenchSnipeDamage, ActiveAttackDamage, EnergyRemoval, ApplySpecialCondition])
        .verified("Two Lightning hit two different opposing creatures for 60 each (Weakness and Resistance only on the Active). Three Lightning deal 190, then the attacker may discard two Lightning Energy units from itself to Paralyze the opposing Active."),
        reprints [("ASC", "266"), ("ASC", "278")]
    => creature(Fighting, 2).evolves("Eelektrik").attacks(vec![
        attack(EnergyCost::single(Lightning, 2, 0), 0, |b| {
            b.bench_snipe_filtered(60, BoardFilter::Any, false, 2);
        })?,
        attack(EnergyCost::single(Lightning, 3, 0), 190, |b| {
            // Mode 0 declines; mode 1 (offered only with two Lightning units
            // attached) pays the discard and Paralyzes the opposing Active.
            let decline = b.declare_label();
            let shock = b.declare_label();
            let done = b.declare_label();
            b.deal_active_damage(190)
                .choose_mode_to_when(&[
                    (None, decline),
                    (
                        Some(Condition::HostEnergyUnitsAtLeast {
                            element: Some(Lightning),
                            min: 2,
                        }),
                        shock,
                    ),
                ])
                .bind_label(decline)
                .jump_to(done)
                .bind_label(shock)
                .discard_host_element_energy_by_units(2, Lightning)
                .apply_condition(Opponent, COND_PARALYZED)
                .bind_label(done);
        })?,
    ]);

    "62" basic("Stunfisk", Lightning, 110)
        .cats(&[ActiveAttackDamage, PlayRestrictionLock, ContinuousStatModifier])
        .verified("One Lightning deals 30; the defender cannot retreat during the next opposing turn and takes 100 more attack damage, after Weakness and Resistance, during the attacker owner's next turn.")
    => creature(Fighting, 2).attacks(vec![attack(
        EnergyCost::single(Lightning, 1, 0),
        30,
        |b| {
            b.deal_active_damage(30)
                .apply_host_lock(HostLockKind::CantRetreatOppActive, DURING_OPP_NEXT_TURN)
                .apply_slot_lock(
                    SlotTarget::OppActive,
                    HostLockKind::IncreaseDamageTaken(100),
                    UNTIL_END_OF_NEXT_OWN_TURN,
                );
        },
    )?]);

    "67" basic("Tapu Koko", Lightning, 120).cats(&[DrawCards, ActiveAttackDamage, EnergyRemoval])
        .verified("One Lightning, usable on the first turn even when going first, discards the whole hand then draws five. Two Lightning plus Colorless deal 130 and discard two Energy units from the attacker.")
    => {
        let mut fast_flight = attack(EnergyCost::single(Lightning, 1, 0), 0, |b| {
            // Discarding the hand is mandatory: min == max == hand size.
            pick(
                b,
                PickZone::Hand,
                CardFilter::Any,
                ANY_AMOUNT,
                ANY_AMOUNT,
                PickDest::ActorDiscard,
                true,
            );
            b.draw(Actor, 5);
        })?;
        fast_flight.usable_turn_one_going_first = true;
        CardDraft {
            weakness: Some(Fighting),
            retreat: 1,
            attacks: vec![
                fast_flight,
                attack(EnergyCost::single(Lightning, 2, 1), 130, |b| {
                    b.deal_active_damage(130).discard_host_energy_by_units(2);
                })?,
            ],
            ..CardDraft::default()
        }
    };

    "83" basic("Marill", Psychic, 70).cats(&[CoinFlipChance, ActiveAttackDamage])
        .verified("Hide costs one Colorless and deals no damage; on heads the user is shielded from opposing attack damage and attack effects through the next opposing turn. Flop costs Psychic plus Colorless for 20. Metal weakness, retreat 1."),
        reprints [("ASC", "232")]
    => creature(Metal, 1).attacks(vec![
        attack(cost_c(1), 0, |b| {
            b.on_heads(|b| {
                b.apply_host_lock(HostLockKind::PreventDamageAndEffects, 2);
            });
        })?,
        plain_attack(EnergyCost::single(Psychic, 1, 1), 20)?,
    ]);

    "84" stage1("Azumarill ex", Psychic, 270).ex().cats(&[ActiveAttackDamage])
        .verified("Evolves from Marill. Bubble Gathering repeatedly moves one Energy card from another friendly creature to this host when a valid transfer exists. Three Colorless deal 60 plus 40 per Psychic Energy unit attached to this host.")
    => creature(Metal, 2)
        .evolves("Marill")
        .ability(AbilityDraft {
            named_group_bit: None,
            unlimited_per_turn: true,
            requires_opp_ko_last_turn: false,
            program: prog(|b| {
                let energy = CardFilter::AnyEnergy;
                b.precondition(Condition::CanMoveEnergy {
                    src: BoardFilter::Any,
                    dst: BoardFilter::HostOnly,
                    energy,
                })
                .move_energy_between(
                    BoardFilter::Any,
                    BoardFilter::HostOnly,
                    energy,
                    1,
                );
            })?,
        })
        .attacks(vec![attack(cost_c(3), 60, |b| {
            b.deal_scaled_damage(
                60,
                40,
                DamageScale::HostEnergyOfElement(Some(Psychic)),
                false,
            );
        })?]);

    "95" basic("Hop's Phantump", Psychic, 70).traits(TRAIT_HOP)
        .cats(&[ActiveAttackDamage, CoinFlipChance])
        .verified("Splashing Dodge hits for 10. Heads shields the attacker against opposing attack damage and effects through the next opposing turn.")
    => creature(Darkness, 2)
        .resist(Fighting)
        .attacks(vec![attack(cost_c(1), 10, |b| {
            b.deal_active_damage(10).on_heads(|b| {
                b.apply_host_lock(HostLockKind::PreventDamageAndEffects, 2);
            });
        })?]);

    "96" stage1("Hop's Trevenant", Psychic, 140).traits(TRAIT_HOP)
        .cats(&[ActiveAttackDamage, PlayRestrictionLock])
        .verified("Stage 1 from Hop's Phantump. The one-Colorless attack hits for 30, or 130 when attack damage knocked out one of the user's Hop's creatures during the previous opposing turn. Psychic plus two Colorless hits for 90 and pins the defender in place through the next opposing turn."),
        reprints [("ASC", "237")]
    => creature(Darkness, 2)
        .resist(Fighting)
        .evolves("Hop's Phantump")
        .attacks(vec![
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
                b.deal_active_damage(90)
                    .apply_host_lock(HostLockKind::CantRetreatOppActive, DURING_OPP_NEXT_TURN);
            })?,
        ]);

    "121" basic("Koraidon ex", Fighting, 230).ex().tera()
        .cats(&[PreventBenchAttackDamage, ActiveAttackDamage])
        .verified_src("https://limitlesstcg.com/cards/ASC/121; https://pkmncards.com/?s=koraidon+ex+ascended (tags: ex, Tera; no Ancient)", "Basic Fighting Tera ex, 230 HP, weak Psychic, retreat 2; the Tera rule shields it from all attack damage while Benched. [F][C] deals 50, or 170 when one of the attacker's creatures was Knocked Out by attack damage during the opponent's previous turn. [F][F][C] deals 200 and this creature cannot use that same attack during its owner's next turn. No other English printing.")
    => creature(Psychic, 2).attacks(vec![
        attack(
            EnergyCost::single(Fighting, 1, 1),
            ORICHALCUM_FANG_BASE,
            |b| {
                b.if_else(
                    Condition::OppAttackDamageKoLastTurn,
                    |b| {
                        b.deal_active_damage(ORICHALCUM_FANG_BASE + ORICHALCUM_FANG_BONUS);
                    },
                    |b| {
                        b.deal_active_damage(ORICHALCUM_FANG_BASE);
                    },
                );
            },
        )?,
        attack(EnergyCost::single(Fighting, 2, 1), 200, |b| {
            b.deal_active_damage(200)
                .apply_host_lock(HostLockKind::CantUseAttackSlot, UNTIL_END_OF_NEXT_OWN_TURN);
        })?,
    ]);

    "127" stage1("Team Rocket's Honchkrow", Darkness, 130).traits(TRAIT_TEAM_ROCKET)
        .cats(&[ActiveAttackDamage])
        .verified("Rocket Feathers throws away any number of Team Rocket Supporters from the hand and hits for 60 per card thrown away. Hammer In is a flat 100.")
    => creature(Lightning, 1)
        .resist(Fighting)
        .evolves(MURKROW)
        .attacks(vec![
            attack(EnergyCost::colorless(2), 0, |b| {
                pick(
                    b,
                    PickZone::Hand,
                    CardFilter::SupporterWithTrait(TRAIT_TEAM_ROCKET),
                    0,
                    ANY_NUMBER,
                    PickDest::ActorDiscard,
                    true,
                );
                b.deal_scaled_damage(0, 60, DamageScale::LastCount, false);
            })?,
            plain_attack(EnergyCost::single(Darkness, 1, 2), 100)?,
        ]);

    "142" basic("Fezandipiti ex", Darkness, 210).ex().cats(&[DrawCards, BenchSnipeDamage])
        .draft("Last-turn-KO gated named-group draw 3 + 100 snipe to any opp slot"),
        reprints [("SFA", "38")]
    => creature(Fighting, 1)
        .ability(ability(Some(0), true, |b| {
            b.precondition(Condition::DeckNonEmpty(Actor))
                .draw(Actor, 3);
        })?)
        .attacks(vec![attack(cost_c(3), 100, |b| {
            b.bench_snipe_damage(100);
        })?]);

    "150" basic("Dratini", Dragon, 80).cats(&[ActiveAttackDamage])
        .verified("Headbutt hits for 30 with one Water and one Lightning.")
    => no_weakness(2).attacks(vec![plain_attack(dragon_cost, 30)?]);

    "151" stage1("Dragonair", Dragon, 100).cats(&[DeckSearchAndShuffle, ActiveAttackDamage])
        .verified("Each energized copy can search once per turn, showing the Evolution it takes into hand before shuffling. Tail Snap hits for 60.")
    => no_weakness(2)
        .evolves("Dratini")
        .ability(ability(None, false, |b| {
            b.precondition(Condition::HostHasEnergy(Colorless))
                .precondition(Condition::DeckNonEmpty(Actor));
            pick(
                b,
                PickZone::Deck,
                CardFilter::EvolutionCreature,
                0,
                1,
                PickDest::ActorHand,
                true,
            );
            b.shuffle_deck(Actor);
        })?)
        .attacks(vec![plain_attack(dragon_cost, 60)?]);

    "152" stage2("Mega Dragonite ex", Dragon, 370).mega_ex()
        .cats(&[SwitchActive, ActiveAttackDamage, EnergyRemoval])
        .verified("Each copy can bring a friendly Bench member forward once per turn, including itself. Its attack hits for 330 before the attacker sheds two Energy units.")
    => no_weakness(2)
        .evolves("Dragonair")
        .ability(ability(None, false, |b| {
            b.precondition(Condition::HasBenchCreature(Actor))
                .switch_active(Actor);
        })?)
        .attacks(vec![attack(
            EnergyCost::dual(Water, 1, Lightning, 2, 0),
            330,
            |b| {
                b.deal_active_damage(330).discard_host_energy_by_units(2);
            },
        )?]);

    "155" basic("N's Zekrom", Dragon, 130).traits(TRAIT_N)
        .cats(&[ActiveAttackDamage, PlayRestrictionLock])
        .draft_src("https://limitlesstcg.com/cards/ASC/155", "The first attack bypasses effects on the defender. Using the second prevents either attack on the next friendly turn."),
        reprints [("MEP", "31")]
    => no_weakness(2).attacks(vec![
        attack(cost_c(3), 70, |b| {
            b.deal_scaled_damage(70, 0, DamageScale::None, true);
        })?,
        attack(EnergyCost::dual(Fire, 1, Lightning, 2, 1), 250, |b| {
            b.deal_active_damage(250)
                .apply_host_lock(HostLockKind::CantAttack, 3);
        })?,
    ]);

    "172" basic("Mega Audino ex", Colorless, 270).mega_ex()
        .cats(&[CoinFlipChance, DeckSearchAndShuffle, ActiveAttackDamage])
        .verified("First attack: all three coins resolve before one hidden deck search for at most two basic Energy per heads, each attached to any friendly creature; the deck is randomized afterwards on every coin outcome. Second attack: 20 base plus 80 per Energy unit on the opposing Active. Mega rule box gives up three Prizes. Equivalent printing: https://limitlesstcg.com/cards/ASC/253."),
        reprints [("ASC", "253")]
    => creature(Fighting, 1).attacks(vec![
        attack(cost_c(1), 0, kaleidowaltz)?,
        attack(cost_c(3), 20, |b| {
            b.deal_scaled_damage(20, 80, DamageScale::OppActiveAttachedEnergy, false);
        })?,
    ]);

    "181" tool("Air Balloon").cats(&[ContinuousStatModifier])
        .verified_src("https://limitlesstcg.com/cards/ASC/181; official-rulebook-2026-02", "Tool, not ACE SPEC: its host's Retreat Cost is two Colorless lower (floored at zero)."),
        reprints [("BLK", "79"), ("MEG", "166")]
    => passive(PassiveEffect::RetreatCostReduction { amount: 2 });

    "185" supporter("Canari").cats(&[DeckSearchAndShuffle])
        .verified("Playing it requires discarding one other hand card as a cost, paid first. Then publicly fetch zero to four Lightning creatures from the deck and randomize it. Equivalent printings: https://limitlesstcg.com/cards/ASC/257 and https://limitlesstcg.com/cards/ASC/291."),
        reprints [("ASC", "257"), ("ASC", "291")]
    => trainer(|b| {
        b.preconditions([
            Condition::HasHandDiscardable(1),
            Condition::DeckNonEmpty(Actor),
        ]);
        pick(b, Hand, CardFilter::Any, 1, 1, ActorDiscard, false);
        pick(
            b,
            Deck,
            CardFilter::CreatureOfElement(Lightning),
            0,
            4,
            ActorHand,
            true,
        );
        b.shuffle_deck(Actor);
    })?;

    "196" item("Night Stretcher").cats(&[DiscardRecovery])
        .verified_src("https://limitlesstcg.com/cards/ASC/196; official-rulebook-2026-02", "Item: one creature or one basic Energy card returns from the player's discard to hand; Special Energy and Trainers are never targets. Same text: https://limitlesstcg.com/cards/SFA/61."),
        reprints [("MEG", "173"), ("SFA", "61"), ("SSP", "251")]
    => trainer(|b| {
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
    })?;

    "197" stadium("Nighttime Mine").cats(&[ContinuousStatModifier])
        .verified("While this Stadium is in play, attacks of every Tera creature on both sides need one additional Colorless Energy.")
    => passive(PassiveEffect::AttackCostModifier {
        scope: CostScope::Stadium(BoardFilter::Tera),
        colorless_delta: 1,
        any_type_reduction: 0,
        ignore_colorless: false,
    });

    "212" item("Tool Scrapper")
        .verified("Discard one or two attached Tools across either player's board. The minimum of one is confirmed by the card-specific example in rule D-05 (https://trainers-asia.portal-pokemon.com/sg/wp-content/uploads/sites/6/2025/10/EN_advanced_manual-2025.pdf#page=41). Equivalent printings: https://limitlesstcg.com/cards/DRX/116, https://limitlesstcg.com/cards/RCL/168, https://limitlesstcg.com/cards/RCL/208, https://limitlesstcg.com/cards/WHT/85, and https://limitlesstcg.com/cards/CRI/115."),
        reprints [("CRI", "115"), ("DRX", "116"), ("RCL", "168"), ("RCL", "208"), ("WHT", "85")]
    => trainer(|b| {
        b.any_preconditions([Actor, Opponent].map(|seat| Condition::HasBoardMatching {
            seat,
            filter: BoardFilter::HasTool,
        }))
        .discard_tools_range(Opponent, true, 1, 2);
    })?;

    "216" special_energy("Prism Energy").typed(Colorless).cats(&[ContinuousStatModifier])
        .verified("One unit: Colorless in general, but on a Basic host that single unit may stand in for any type. Same mechanics: https://limitlesstcg.com/cards/BLK/86."),
        reprints [("BLK", "86")]
    => energy(EnergyProvision::BasicHostAnyElement);
}


/// Upper bound for "any number" of hand discards; the VM clamps it to the hand size.
const ANY_NUMBER: u8 = 60;

pub(super) const MURKROW: &str = "Team Rocket's Murkrow";

/// Orichalcum Fang base damage and its bonus after a Knock Out by attack damage.
const ORICHALCUM_FANG_BASE: u16 = 50;

const ORICHALCUM_FANG_BONUS: u16 = 120;

/// Three coins resolve first; a single search then takes up to two basic Energy per heads.
/// All tails performs neither search nor shuffle (official rulebook §E-19).
fn kaleidowaltz(b: &mut ProgramBuilder) {
    let [t, ht, tt, six, four, two, shuffle, done] = [(); 8].map(|()| b.declare_label());
    b.flip_coin_jump_to(t) // first coin
        .flip_coin_jump_to(ht)
        .flip_coin_jump_to(four) // H H T
        .jump_to(six) // H H H
        .bind_label(ht)
        .flip_coin_jump_to(two) // H T T
        .jump_to(four) // H T H
        .bind_label(t)
        .flip_coin_jump_to(tt)
        .flip_coin_jump_to(two) // T H T
        .jump_to(four) // T H H
        .bind_label(tt)
        .flip_coin_jump_to(done) // T T T: no search, no shuffle
        .jump_to(two); // T T H
    for (label, max) in [(six, 6), (four, 4), (two, 2)] {
        b.bind_label(label);
        pick(
            b,
            PickZone::Deck,
            CardFilter::BasicEnergy,
            0,
            max,
            PickDest::AttachToChosenActorSlots,
            false,
        );
        if max > 2 {
            b.jump_to(shuffle);
        }
    }
    b.bind_label(shuffle).shuffle_deck(Actor).bind_label(done);
}
