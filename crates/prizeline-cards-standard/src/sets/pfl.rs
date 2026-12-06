//! `PFL` — Phantasmal Flames: canonical printings, reprint aliases, and card authoring.

use super::shared::*;
use crate::author::{
    AbilityDraft, CardDraft, ability, attack, cost_c, pick, plain_attack, prog, trigger,
};
use crate::traits::TRAIT_MEGA;
use prizeline_core::RelSeat::Opponent;
use prizeline_core::bytecode::{AttackerAction, DamageScale, HostLockKind};
use prizeline_core::{
    BoardFilter, CardFilter, Condition, Element, EnergyCost, PassiveEffect, PickDest, PickZone,
    RelSeat, Stage, TriggerKind,
};

define_set! {
    "PFL";
    prelude {
        use Element::{Darkness, Fighting, Fire, Grass, Lightning, Metal, Psychic, Water};
        use PickZone::Discard;
        use RelSeat::Actor;
        let fire = EnergyCost::single(Fire, 1, 0);
        let fire_mega = BoardFilter::HasTraitAndElement(TRAIT_MEGA, Fire);
        let one_dark = EnergyCost::single(Darkness, 1, 0);
        let dark2 = EnergyCost::single(Darkness, 2, 0);
    }

    "11" basic("Charmander", Fire, 80).cats(&[ActiveAttackDamage, ContinuousStatModifier])
        .verified("Retreats for free while no Energy is attached; one Fire pays for a 20-damage hit.")
    => creature(Element::Water, 2)
        .passive(PassiveEffect::ZeroRetreatIfNoEnergy)
        .attacks(vec![plain_attack(EnergyCost::single(Fire, 1, 0), 20)?]);

    "12" stage1("Charmeleon", Fire, 110).cats(&[ActiveAttackDamage])
        .verified("The evolution of Charmander needs one Fire for its 40-damage attack.")
    => creature(Element::Water, 2)
        .evolves("Charmander")
        .attacks(vec![plain_attack(fire, 40)?]);

    "13" stage2("Mega Charizard X ex", Fire, 360).mega_ex()
        .cats(&[ActiveAttackDamage, EnergyRemoval])
        .verified("Mega Evolution ex (three Prizes). Two Fire: the attacker may throw away any number of Fire-providing Energy cards from anywhere on its own board, scoring 90 per card thrown away.")
    => creature(Element::Water, 2)
        .evolves("Charmeleon")
        .attacks(vec![attack(EnergyCost::single(Fire, 2, 0), 0, |b| {
            b.discard_own_board_energy_filtered(
                CardFilter::EnergyProviding(Fire),
                BoardFilter::Any,
                0,
                ANY_AMOUNT,
            )
            .deal_scaled_damage(0, 90, DamageScale::LastCount, false);
        })?]);

    "14" basic("Moltres", Fire, 120).cats(&[ActiveAttackDamage])
        .draft("Attack gains 90 against an opposing Active ex.")
    => creature(Water, 1).attacks(vec![attack(fire, 20, |b| {
        b.if_else(
            Condition::OppActiveHasRuleBox,
            |b| {
                b.deal_active_damage(110);
            },
            |b| {
                b.deal_active_damage(20);
            },
        );
    })?]);

    "18" basic("Oricorio ex", Fire, 190).ex().cats(&[ActiveAttackDamage])
        .verified("ex (two Prizes). With a Fire Mega Evolution ex on its owner's board, its Ability may be used any number of times a turn to put one Basic Fire Energy from hand on a Benched Fire creature. Two Fire plus one more hit for 110.")
    => {
        let bench_fire = BoardFilter::BenchOfElement(Fire);
        let basic_fire = CardFilter::BasicEnergyOfElement(Fire);
        CardDraft {
            weakness: Some(Element::Water),
            retreat: 1,
            ability: Some(AbilityDraft {
                named_group_bit: None,
                unlimited_per_turn: true,
                requires_opp_ko_last_turn: false,
                program: prog(|b| {
                    b.preconditions([
                        Condition::HasBoardMatching {
                            seat: RelSeat::Actor,
                            filter: fire_mega,
                        },
                        Condition::HasBoardMatching {
                            seat: RelSeat::Actor,
                            filter: bench_fire,
                        },
                        Condition::HasZoneMatching {
                            seat: RelSeat::Actor,
                            zone: PickZone::Hand,
                            filter: basic_fire,
                            min: 1,
                        },
                    ]);
                    pick(
                        b,
                        PickZone::Hand,
                        basic_fire,
                        1,
                        1,
                        PickDest::AttachToMatchingActorSlots(bench_fire),
                        false,
                    );
                })?,
            }),
            attacks: vec![plain_attack(EnergyCost::single(Fire, 2, 1), 110)?],
            ..CardDraft::default()
        }
    };

    "25" stage2("Mamoswine", Water, 180).cats(&[ActiveAttackDamage, EnergyRemoval])
        .verified("The first attack hits for 120, doubled if it removes a Stadium. The second hits for 200 and sheds attachments covering two Energy units.")
    => creature(Metal, 4).evolves("Piloswine").attacks(vec![
        attack(cost_c(3), 120, |b| {
            b.if_else(
                Condition::StadiumInPlay,
                |b| {
                    b.deal_active_damage(240).discard_stadium();
                },
                |b| {
                    b.deal_active_damage(120);
                },
            );
        })?,
        attack(EnergyCost::single(Water, 1, 3), 200, |b| {
            b.deal_active_damage(200).discard_host_energy_by_units(2);
        })?,
    ]);

    "27" basic("Piplup", Water, 70).cats(&[DeckSearchAndShuffle, ActiveAttackDamage])
        .draft("Basic Water 70 HP; [C] search a Supporter, reveal, to hand, shuffle; [C][C] 20; weak Lightning, retreat 1"),
        reprints [("PFL", "98")]
    => creature(Lightning, 1).attacks(vec![
        attack(cost_c(1), 0, |b| {
            pick(
                b,
                PickZone::Deck,
                CardFilter::Supporter,
                0,
                1,
                PickDest::ActorHand,
                true,
            );
            b.shuffle_deck(Actor);
        })?,
        plain_attack(cost_c(2), 20)?,
    ]);

    "28" stage1("Prinplup", Water, 100).cats(&[ActiveAttackDamage, BenchSnipeDamage])
        .verified("Stage 1 from Piplup, Water 100 HP. One-Colorless attack for a flat 20. Three-Colorless attack with no base damage that instead hits one opposing Benched creature for 70 (Weakness/Resistance never apply on the Bench). Weak Lightning, retreat 2.")
    => creature(Lightning, 2).evolves("Piplup").attacks(vec![
        plain_attack(cost_c(1), 20)?,
        attack(cost_c(3), 0, |b| {
            b.bench_snipe_filtered(70, BoardFilter::BenchOnly, false, 1);
        })?,
    ]);

    "55" stage1("Haunter", Darkness, 100).cats(&[ActiveAttackDamage])
        .verified("One Darkness deals 40 damage to the defending Active with the usual type modifiers.")
    => creature(Fighting, 1)
        .evolves("Gastly")
        .attacks(vec![plain_attack(one_dark, 40)?]);

    "56" stage2("Mega Gengar ex", Darkness, 350).mega_ex()
        .cats(&[ContinuousStatModifier, ActiveAttackDamage])
        .verified("Mega ex (three Prizes), evolving from Haunter. While in play, an opposing ex that knocks out one of its owner's Darkness creatures with attack damage takes one Prize fewer; several copies still subtract only one. Two Darkness hit for 230, then one attached Energy must shift from the attacker to a Benched ally. Equivalent printings: https://limitlesstcg.com/cards/MEP/73, https://limitlesstcg.com/cards/ASC/125, https://limitlesstcg.com/cards/ASC/269, https://limitlesstcg.com/cards/ASC/284."),
        reprints [("ASC", "125"), ("ASC", "269"), ("ASC", "284"), ("MEP", "73")]
    => creature(Fighting, 2)
        .evolves("Haunter")
        .passive(PassiveEffect::ReducePrizeTakenForFilter {
            victim: BoardFilter::HasElement(Darkness),
            attacker: BoardFilter::RuleBox,
            non_stacking: true,
        })
        .attacks(vec![attack(dark2, 230, |b| {
            b.deal_active_damage(230).move_host_energy_to_bench(false);
        })?]);

    "60" basic("Carvanha", Darkness, 70).cats(&[ActiveAttackDamage])
        .verified("The attack deals 30 damage to the defending Active and 10 recoil damage to the attacker.")
    => creature(Grass, 1).attacks(vec![attack(EnergyCost::single(Darkness, 1, 0), 30, |b| {
        b.deal_active_damage(30).self_attack_damage(10);
    })?]);

    "61" stage1("Mega Sharpedo ex", Darkness, 330).mega_ex().cats(&[ActiveAttackDamage, DrawCards])
        .verified("Evolves from Carvanha and gives up three Prizes. The first attack hits for 70 and draws two cards. The second hits for 120, with a flat 150 bonus when the attacker has damage counters. Equivalent printings: https://limitlesstcg.com/cards/PFL/113 and https://limitlesstcg.com/cards/PFL/127."),
        reprints [("PFL", "113"), ("PFL", "127")]
    => creature(Grass, 0).evolves("Carvanha").attacks(vec![
        attack(EnergyCost::single(Darkness, 1, 0), 70, |b| {
            b.deal_active_damage(70).draw(Actor, 2);
        })?,
        attack(EnergyCost::single(Darkness, 2, 0), 120, |b| {
            b.if_else(
                Condition::HostDamaged,
                |b| {
                    b.deal_active_damage(270);
                },
                |b| {
                    b.deal_active_damage(120);
                },
            );
        })?,
    ]);

    "67" basic("Toxel", Darkness, 70).cats(&[DeckSearchAndShuffle, ActiveAttackDamage])
        .verified("Recruit zero to two Basics from the deck to available Bench slots and randomize the deck after the search. A full Bench ends the attack before the search (https://asia.pokemon-card.com/my/wp-content/uploads/sites/6/2025/10/EN_advanced_manual-2025.pdf#page=31). The other attack hits for 20.")
    => creature(Fighting, 1).attacks(vec![
        attack(EnergyCost::single(Darkness, 1, 0), 0, |b| {
            b.when(Condition::HasBenchSpace(Actor), |b| {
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
            });
        })?,
        plain_attack(EnergyCost::single(Darkness, 1, 1), 20)?,
    ]);

    "68" stage1("Toxtricity", Darkness, 140)
        .cats(&[DeckSearchAndShuffle, PlaceDamageCounters, ActiveAttackDamage])
        .verified("Once per turn per copy, search for a Basic Darkness Energy for a friendly Darkness bench occupant. Shuffle, then give the recipient two counters if an attachment succeeded. Its attack hits for 100.")
    => creature(Fighting, 2)
        .evolves("Toxel")
        .ability(ability(None, false, |b| {
            let bench = BoardFilter::BenchOfElement(Darkness);
            b.preconditions([
                Condition::DeckNonEmpty(Actor),
                Condition::HasBoardMatching {
                    seat: Actor,
                    filter: bench,
                },
            ]);
            pick(
                b,
                PickZone::Deck,
                CardFilter::BasicEnergyOfElement(Darkness),
                0,
                1,
                PickDest::AttachToMatchingActorSlots(bench),
                true,
            );
            b.shuffle_deck(Actor).place_counters_on_selected_slot(2);
        })?)
        .attacks(vec![plain_attack(EnergyCost::single(Darkness, 2, 1), 100)?]);

    "70" stage2("Empoleon ex", Metal, 320).ex().cats(&[ContinuousStatModifier, ActiveAttackDamage])
        .verified("Stage 2 ex from Prinplup, Metal 320 HP (2 prizes). Passive ability: every non-damage effect of the opponent's attacks on this creature is prevented. Two Metal plus one Colorless attack for 210; through the opponent's next turn the attacker takes 60 less attack damage after Weakness/Resistance. Weak Fire, resists Grass, retreat 2. Reprint https://limitlesstcg.com/cards/PFL/114 shares this text."),
        reprints [("PFL", "114")]
    => creature(Fire, 2)
        .resist(Grass)
        .evolves("Prinplup")
        .passive(PassiveEffect::PreventOppAttackEffects)
        .attacks(vec![attack(EnergyCost::single(Metal, 2, 1), 210, |b| {
            b.deal_active_damage(210)
                .apply_host_lock(HostLockKind::ReduceDamageTaken(60), 2);
        })?]);

    "83" basic("Buneary", Colorless, 70).cats(&[SwitchActive, ActiveAttackDamage])
        .verified("One Colorless switches the attacker with a friendly Bench choice when available. Two Colorless deal 20.")
    => creature(Fighting, 1).attacks(vec![
        attack(cost_c(1), 0, |b| {
            b.switch_active(Actor);
        })?,
        plain_attack(cost_c(2), 20)?,
    ]);

    "84" stage1("Mega Lopunny ex", Colorless, 330).mega_ex().cats(&[ActiveAttackDamage])
        .verified("Stage 1 Colorless Mega ex from Buneary, 330 HP, Fighting weakness, retreat 1. One Colorless deals 60, or 230 if it moved from the Bench to the Active Spot this turn. Two Colorless deal 160 ignoring effects on the opposing Active."),
        reprints [("PFL", "115"), ("PFL", "128")]
    => creature(Fighting, 1).evolves("Buneary").attacks(vec![
        attack(cost_c(1), 60, |b| {
            let boosted = b.declare_label();
            let done = b.declare_label();
            b.jump_if_to(Condition::HostMovedToActiveThisTurn, boosted)
                .deal_active_damage(60)
                .jump_to(done)
                .bind_label(boosted)
                .deal_active_damage(230)
                .bind_label(done);
        })?,
        attack(cost_c(2), 160, |b| {
            b.deal_active_damage_opts(160, true, true, true);
        })?,
    ]);

    "85" stadium("Battle Cage").cats(&[PreventBenchCounters])
        .draft("Stadium: prevents opp attack/ability damage counters on either bench")
    => passive(PassiveEffect::PreventBenchCountersStadium);

    "86" item("Blowtorch").cats(&[EnergyRemoval])
        .verified("Pay one Basic Fire Energy from hand. Remove one opposing attached Tool or Special Energy, or the current Stadium. Same mechanics: https://limitlesstcg.com/cards/PFL/117."),
        reprints [("PFL", "117")]
    => trainer(|b| {
        let fire = CardFilter::BasicEnergyOfElement(Fire);
        let tool = Condition::HasBoardMatching {
            seat: Opponent,
            filter: BoardFilter::HasTool,
        };
        let special = Condition::HasBoardMatching {
            seat: Opponent,
            filter: BoardFilter::HasAttachedEnergy { special_only: true },
        };
        let stadium = Condition::StadiumInPlay;
        b.precondition(Condition::HasZoneMatching {
            seat: Actor,
            zone: PickZone::Hand,
            filter: fire,
            min: 1,
        })
        .any_preconditions([tool, special, stadium]);
        pick(b, PickZone::Hand, fire, 1, 1, PickDest::ActorDiscard, false);
        let remove_tool = b.declare_label();
        let remove_energy = b.declare_label();
        let remove_stadium = b.declare_label();
        b.choose_mode_to_when(&[
            (Some(tool), remove_tool),
            (Some(special), remove_energy),
            (Some(stadium), remove_stadium),
        ])
        .bind_label(remove_tool)
        .discard_tools_range(Opponent, false, 1, 1)
        .halt()
        .bind_label(remove_energy)
        .discard_opp_energy(true)
        .halt()
        .bind_label(remove_stadium)
        .discard_stadium();
    })?;

    "87" supporter("Dawn").cats(&[DeckSearchAndShuffle])
        .draft("Search deck for up to 1 Basic, 1 Stage 1, and 1 Stage 2 Pokemon to hand")
    => trainer(|b| {
        b.precondition(Condition::DeckNonEmpty(Actor));
        for stage in [Stage::Basic, Stage::Stage1, Stage::Stage2] {
            pick(
                b,
                PickZone::Deck,
                CardFilter::StageCreature { stage },
                0,
                1,
                PickDest::ActorHand,
                true,
            );
        }
        b.shuffle_deck(Actor);
    })?;

    "89" supporter("Firebreather").cats(&[DeckSearchAndShuffle])
        .verified("Choose zero to seven Basic Fire Energy from the deck for the hand. Show each selection and shuffle after the search.")
    => trainer(|b| {
        b.precondition(Condition::DeckNonEmpty(RelSeat::Actor));
        pick(
            b,
            PickZone::Deck,
            CardFilter::BasicEnergyOfElement(Element::Fire),
            0,
            7,
            PickDest::ActorHand,
            true,
        );
        b.shuffle_deck(RelSeat::Actor);
    })?;

    "91" item("Jumbo Ice Cream").cats(&[ContinuousStatModifier])
        .verified("Item: remove up to 80 damage from the player's own Active, only when that Active carries 3 or more Energy units (playable only if it is damaged). Reprint https://limitlesstcg.com/cards/CRI/109 shares this text."),
        reprints [("CRI", "109")]
    => trainer(|b| {
        b.precondition(Condition::HasBoardMatching {
            seat: Actor,
            filter: BoardFilter::DamagedActiveWithMinEnergy(3),
        })
        .heal_active(80);
    })?;

    // The Tool rides along with its host, so the element test at dispatch reads the
    // damaged creature even after a knockout or an intervening switch.
    "92" tool("Punk Helmet").cats(&[ReactiveTrigger, PlaceDamageCounters])
        .verified("While a Darkness host sits in the Active spot and takes damage from an opposing attack, even a knockout, the attacker gets four damage counters."),
        reprints [("PFL", "121")]
    => CardDraft::default().trigger(trigger(
        TriggerKind::OnActiveDamagedByOppAttack,
        false,
        None,
        |b| {
            b.when(Condition::HostHasElement(Element::Darkness), |b| {
                b.act_on_attacker(AttackerAction::PlaceCounters(4));
            });
        },
    )?);

    "94" item("Wondrous Patch").cats(&[DiscardRecovery])
        .draft_src("https://limitlesstcg.com/cards/PFL/94", "A discarded basic Psychic Energy goes to a friendly Psychic creature on the Bench."),
        reprints [("POR", "117")]
    => trainer(|b| {
        let energy = CardFilter::BasicEnergyOfElement(Psychic);
        let host = BoardFilter::BenchOfElement(Psychic);
        b.preconditions([
            discarded(energy, 1),
            Condition::HasBoardMatching {
                seat: Actor,
                filter: host,
            },
        ]);
        pick(
            b,
            Discard,
            energy,
            1,
            1,
            PickDest::AttachToMatchingActorSlots(host),
            false,
        );
    })?;
}

