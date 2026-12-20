//! `PBL`: canonical printings, reprint aliases, and card authoring.
use super::shared::*;
use crate::author::{CardDraft, ability, attack, cost_c, cost_p, pick, plain_attack, trigger};
use crate::traits::*;
use prizeline_core::RelSeat::{Actor, Opponent};
use prizeline_core::bytecode::{
    Comparison, DamageScale, HitKind, HostLockKind, SlotAction, SlotTarget, TargetedHits,
    TopDeckRest,
};
use prizeline_core::predicates::{Position as SlotPosition, Predicates, SlotPred};
use prizeline_core::spec::EnergyProvision;
use prizeline_core::{
    BoardFilter, COND_ASLEEP, COND_CONFUSED, COND_PARALYZED, CardFilter, Condition, Element,
    EnergyCost, PassiveEffect, PickDest, PickZone, RelSeat, TriggerKind,
};
use prizeline_dsl::{BuildError, ProgramBuilder};

define_set! {
    "PBL";
    prelude {
        use Element::{Darkness, Fighting, Fire, Grass, Lightning, Metal, Psychic, Water};
        use RelSeat::Actor;
        let fire = EnergyCost::single(Element::Fire, 1, 0);
    }

    "1" basic("Tropius", Grass, 110).cats(&[TopDeckSplit, ActiveAttackDamage])
        .verified("Basic Grass, 110 HP, weak Fire, retreat 1. One Colorless looks at the top 6 cards of the deck, reveals any number of Pokémon found there to put into hand, and shuffles the remaining cards back into the deck (no-op on empty deck). Grass plus Colorless deals 60.")
    => creature(Fire, 1).attacks(vec![
        attack(cost_c(1), 0, |b| {
            b.when(Condition::DeckNonEmpty(Actor), |b| {
                b.top_deck_pick_revealed(
                    6,
                    0,
                    6,
                    CardFilter::AnyCreature,
                    TopDeckRest::ShuffleIntoDeck,
                );
            });
        })?,
        plain_attack(EnergyCost::single(Grass, 1, 1), 60)?,
    ]);

    "2" basic("Grubbin", Grass, 70).cats(&[ActiveAttackDamage, CoinFlipChance, ApplySpecialCondition])
        .verified("Basic Grass, 70 HP, weak Fire, retreat 2. One Colorless deals 10 and flips a coin; heads Paralyzes the opposing Active.")
    => creature(Fire, 2).attacks(vec![attack(cost_c(1), 10, |b| {
        b.deal_active_damage(10).on_heads(|b| {
            b.apply_condition(Opponent, COND_PARALYZED);
        });
    })?]);

    "3" basic("Fomantis", Grass, 70).cats(&[ActiveAttackDamage])
        .verified("Basic Grass, 70 HP, weak Fire, retreat 1. One Grass deals 30 to the opposing Active and 10 recoil damage to itself. Reprint PBL/85."),
        reprints [("PBL", "85")]
    => creature(Fire, 1).attacks(vec![attack(EnergyCost::single(Grass, 1, 0), 30, |b| {
        b.deal_active_damage(30).self_attack_damage(10);
    })?]);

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
        flip_damage(b, 40, 0);
    })?]);

    "13" basic("Goldeen", Water, 70).cats(&[ActiveAttackDamage])
        .verified("Two Colorless pay for a 30-damage attack."),
        reprints [("PBL", "87")]
    => creature(Lightning, 1).attacks(vec![plain_attack(cost_c(2), 30)?]);

    "14" stage1("Seaking", Water, 110).cats(&[BenchSnipeDamage])
        .verified("Distinct from PRE 21 Seaking. Stage 1 Water from Goldeen, 110 HP, weak Lightning, retreat 1. Three Colorless deal 30 damage per attached Water Energy unit to one chosen opposing creature (Weakness and Resistance apply only if Active).")
    => creature(Lightning, 1).evolves("Goldeen").attacks(vec![attack(cost_c(3), 0, |b| {
        b.targeted_hits(TargetedHits {
            seat: Opponent,
            filter: BoardFilter::Any,
            picks: 1,
            distinct: false,
            all_matching: false,
            per_slot_coin: false,
            base: 0,
            per_unit: 30,
            scale: DamageScale::HostEnergyOfElement(Some(Water)),
            kind: HitKind::Damage {
                apply_wr: true,
                ignore_effects: false,
            },
        });
    })?]);

    "15" basic("Wailmer", Water, 130).cats(&[ActiveAttackDamage])
        .verified("Basic Water, 130 HP, weak Lightning, retreat 4. Two Water deal 40. Three Water deal 80.")
    => creature(Lightning, 4).attacks(vec![
        plain_attack(EnergyCost::single(Water, 2, 0), 40)?,
        plain_attack(EnergyCost::single(Water, 3, 0), 80)?,
    ]);

    "16" stage1("Wailord ex", Water, 380).ex().cats(&[ActiveAttackDamage, ApplySpecialCondition])
        .verified("Stage 1 Water ex from Wailmer (2 Prizes), 380 HP, weak Lightning, retreat 4. Three Water deal 120. Five Water deal 270 and put the attacker to Sleep. Reprint PBL/97."),
        reprints [("PBL", "97")]
    => creature(Lightning, 4).evolves("Wailmer").attacks(vec![
        plain_attack(EnergyCost::single(Water, 3, 0), 120)?,
        attack(EnergyCost::single(Water, 5, 0), 270, |b| {
            b.deal_active_damage(270).apply_condition(Actor, COND_ASLEEP);
        })?,
    ]);

    "18" basic("Popplio", Water, 70).cats(&[ActiveAttackDamage])
        .verified("Basic Water, 70 HP, weak Lightning, retreat 1. One Water deals 20.")
    => creature(Lightning, 1).attacks(vec![plain_attack(EnergyCost::single(Water, 1, 0), 20)?]);

    "19" stage1("Brionne", Water, 90).cats(&[ActiveAttackDamage])
        .verified("Stage 1 Water from Popplio, 90 HP, weak Lightning, retreat 2. One Water deals 40.")
    => creature(Lightning, 2)
        .evolves("Popplio")
        .attacks(vec![plain_attack(EnergyCost::single(Water, 1, 0), 40)?]);

    "20" stage2("Primarina", Water, 150).cats(&[ReactiveTrigger, ActiveAttackDamage, SelfBounceOrShuffle])
        .verified("Stage 2 Water from Brionne, 150 HP, weak Lightning, retreat 2. Optional on-evolve-from-hand trigger heals all damage from one chosen damaged friendly creature. Water plus Colorless deal 120 and shuffle the attacker and all attached cards into its owner's deck. Reprint PBL/88."),
        reprints [("PBL", "88")]
    => creature(Lightning, 2)
        .evolves("Brionne")
        .trigger(trigger(TriggerKind::OnEvolveFromHand, true, None, |b| {
            b.precondition(Condition::HasBoardMatching {
                seat: Actor,
                filter: BoardFilter::Damaged,
            })
            .choose_board_slot(Actor, BoardFilter::Damaged)
            .slot_op(SlotTarget::Selected, SlotAction::Heal(u16::MAX));
        })?)
        .attacks(vec![attack(EnergyCost::single(Water, 1, 1), 120, |b| {
            b.deal_active_damage(120)
                .bounce_or_shuffle_host(true)
                .shuffle_deck(Actor);
        })?]);

    "21" basic("Finizen", Water, 80).cats(&[ActiveAttackDamage])
        .verified("Distinct from TWM 59 Finizen. Basic Water, 80 HP, weak Lightning, retreat 2. Two Water deal 20 to the opposing Active and heal 20 damage from the attacker.")
    => creature(Lightning, 2).attacks(vec![attack(EnergyCost::single(Water, 2, 0), 20, |b| {
        b.deal_active_damage(20)
            .slot_op(SlotTarget::Host, SlotAction::Heal(20));
    })?]);

    "22" stage1("Palafin", Water, 150).cats(&[ActiveAttackDamage])
        .verified("Distinct from TWM 60 Palafin. Stage 1 Water from Finizen, 150 HP, weak Lightning, retreat 2. Two Water deal 80, or 280 when the opponent has exactly 1 Prize card remaining.")
    => creature(Lightning, 2).evolves("Finizen").attacks(vec![attack(
        EnergyCost::single(Water, 2, 0),
        80,
        |b| {
            b.if_else(
                Condition::OppPrizesEqual(1),
                |b| {
                    b.deal_active_damage(280);
                },
                |b| {
                    b.deal_active_damage(80);
                },
            );
        },
    )?]);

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

    "25" stage1("Charjabug", Lightning, 100).cats(&[ActiveAttackDamage])
        .verified("Stage 1 Lightning from Grubbin, 100 HP, weak Fighting, retreat 2. One Lightning deals 30. Two Lightning deal 50.")
    => creature(Fighting, 2).evolves("Grubbin").attacks(vec![
        plain_attack(EnergyCost::single(Lightning, 1, 0), 30)?,
        plain_attack(EnergyCost::single(Lightning, 2, 0), 50)?,
    ]);

    "26" stage2("Vikavolt", Lightning, 160).cats(&[BenchSnipeDamage, ActiveAttackDamage])
        .verified("Stage 2 Lightning from Charjabug, 160 HP, weak Fighting, retreat 2. One Lightning deals 50 to one chosen opposing creature (Weakness and Resistance apply only if Active). Two Lightning deal 260 only while a Voltaic Lightning Energy card is attached to this creature.")
    => creature(Fighting, 2).evolves("Charjabug").attacks(vec![
        attack(EnergyCost::single(Lightning, 1, 0), 0, |b| {
            b.bench_snipe_damage(50);
        })?,
        attack(EnergyCost::single(Lightning, 2, 0), 260, |b| {
            b.when(
                Condition::HostAttachedEnergyCardsAtLeast {
                    filter: CardFilter::HasSpecies(registry_species("Voltaic Lightning Energy")),
                    min: 1,
                },
                |b| {
                    b.deal_active_damage(260);
                },
            );
        })?,
    ]);

    "27" basic("Mega Zeraora ex", Lightning, 270).mega_ex().cats(&[ActiveAttackDamage, SwitchActive])
        .verified("Basic Lightning Mega ex (3 Prizes), 270 HP, weak Fighting, retreat 1. One Lightning deals 60 per attached Lightning Energy unit. Three Lightning deal 150 and switch the attacker with a friendly Benched creature if one is present. Reprints PBL/98, PBL/114."),
        reprints [("PBL", "98"), ("PBL", "114")]
    => creature(Fighting, 1).attacks(vec![
        attack(EnergyCost::single(Lightning, 1, 0), 0, |b| {
            b.deal_scaled_damage(0, 60, DamageScale::HostEnergyOfElement(Some(Lightning)), false);
        })?,
        attack(EnergyCost::single(Lightning, 3, 0), 150, |b| {
            b.deal_active_damage(150)
                .when(Condition::HasBenchCreature(Actor), |b| {
                    b.switch_active(Actor);
                });
        })?,
    ]);

    "29" basic("Slowpoke", Psychic, 70).cats(&[ActiveAttackDamage])
        .verified("Distinct from SCR 57. Basic Psychic, 70 HP, weak Darkness, resists Fighting, retreat 2. One Psychic lets the player discard any number of cards from hand (zero allowed). Two Colorless deal 20.")
    => creature(Darkness, 2).resist(Fighting).attacks(vec![
        attack(cost_p(), 0, |b| {
            pick(
                b,
                PickZone::Hand,
                CardFilter::Any,
                0,
                ANY_AMOUNT,
                PickDest::ActorDiscard,
                false,
            );
        })?,
        plain_attack(cost_c(2), 20)?,
    ]);

    "30" stage1("Slowbro", Psychic, 130).cats(&[ActiveAttackDamage])
        .verified("Stage 1 Psychic from Slowpoke, 130 HP, weak Darkness, resists Fighting, retreat 3. One Psychic deals 50, or 210 while its owner holds no cards in hand. Three Colorless deal 110. Equivalent printing: https://limitlesstcg.com/cards/PBL/90."),
        reprints [("PBL", "90")]
    => creature(Darkness, 3).resist(Fighting).evolves("Slowpoke").attacks(vec![
        attack(cost_p(), 50, |b| {
            b.if_else(
                Condition::HandSize {
                    seat: Actor,
                    cmp: Comparison::Eq,
                    n: 0,
                },
                |b| {
                    b.deal_active_damage(210);
                },
                |b| {
                    b.deal_active_damage(50);
                },
            );
        })?,
        plain_attack(cost_c(3), 110)?,
    ]);

    "31" stage1("Mega Slowbro ex", Psychic, 330).mega_ex()
        .cats(&[ActiveAttackDamage, ReactiveTrigger])
        .verified("Stage 1 Mega ex from Slowpoke (3 Prizes), Psychic, 330 HP, weak Darkness, resists Fighting, retreat 3. Three Psychic deal 180 and place a lasting retaliation lock through the opponent's next turn: if damaged by an opposing attack (even if Knocked Out), put 12 damage counters on the attacker.")
    => creature(Darkness, 3).resist(Fighting).evolves("Slowpoke").attacks(vec![
        attack(EnergyCost::single(Psychic, 3, 0), 180, |b| {
            b.deal_active_damage(180)
                .apply_host_lock(HostLockKind::RetaliateCounters(12), DURING_OPP_NEXT_TURN);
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

    "40" basic("Marshadow", Psychic, 90).cats(&[ActiveAttackDamage])
        .verified("Basic Psychic, 90 HP, weak Darkness, resists Fighting, retreat 1. One Psychic deals 30 per Colorless in the opposing Active's effective Retreat Cost.")
    => creature(Darkness, 1).resist(Fighting).attacks(vec![
        attack(cost_p(), 0, |b| {
            b.deal_scaled_damage(0, 30, DamageScale::OppActiveRetreatCost, false);
        })?,
    ]);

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

    "47" basic("Koraidon", Fighting, 130).cats(&[ActiveAttackDamage, EnergyRemoval])
        .verified("Basic Fighting, 130 HP, weak Psychic, retreat 2. One Fighting deals 30, or 60 against an Evolution Active. Two Fighting plus Colorless deal 190 and discard every Energy attached to this attacker.")
    => creature(Psychic, 2).attacks(vec![
        attack(EnergyCost::single(Fighting, 1, 0), 30, |b| {
            b.if_else(
                Condition::ActiveMatches {
                    seat: Opponent,
                    filter: BoardFilter::Evolution,
                },
                |b| {
                    b.deal_active_damage(60);
                },
                |b| {
                    b.deal_active_damage(30);
                },
            );
        })?,
        attack(EnergyCost::single(Fighting, 2, 1), 190, |b| {
            b.deal_active_damage(190)
                .move_host_energy(0, ANY_AMOUNT, CardFilter::AnyEnergy, false, false);
        })?,
    ]);

    "48" basic("Mega Darkrai ex", Darkness, 280).mega_ex().cats(&[ActiveAttackDamage])
        .verified("A damaged friendly Bench member raises the first hit from 110 to 220. The second attack scores an effect KO against a defender with any Special Condition."),
        reprints [("PBL", "101"), ("PBL", "116"), ("PBL", "120")]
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

    "49" basic("Vullaby", Darkness, 70).cats(&[ActiveAttackDamage])
        .verified("Basic Darkness, 70 HP, weak Lightning, resists Fighting, retreat 1. One Darkness deals 10. Darkness plus Colorless deals 20.")
    => creature(Lightning, 1).resist(Fighting).attacks(vec![
        plain_attack(EnergyCost::single(Darkness, 1, 0), 10)?,
        plain_attack(EnergyCost::single(Darkness, 1, 1), 20)?,
    ]);

    "50" stage1("Mandibuzz", Darkness, 120).cats(&[BenchSnipeDamage, ActiveAttackDamage])
        .verified("Stage 1 Darkness from Vullaby, 120 HP, weak Lightning, resists Fighting, retreat 2. One Darkness deals 70 to one chosen opposing creature holding Special Energy (Weakness and Resistance only on the Active). Two Darkness plus Colorless deal 120.")
    => CardDraft {
        with_predicates: Some(pbl_50_mandibuzz_attacks),
        ..creature(Lightning, 2).resist(Fighting).evolves("Vullaby")
    };

    "51" basic("Inkay", Darkness, 60).cats(&[DeckSearchAndShuffle, ActiveAttackDamage])
        .verified("Basic Darkness, 60 HP, weak Grass, retreat 1. One Darkness searches the deck for up to one Item card, reveals it, puts it into hand, and shuffles (no-op if deck is empty). Two Darkness deal 30.")
    => creature(Grass, 1).attacks(vec![
        attack(EnergyCost::single(Darkness, 1, 0), 0, |b| {
            b.when(Condition::DeckNonEmpty(Actor), |b| {
                pick(b, PickZone::Deck, CardFilter::Item, 0, 1, PickDest::ActorHand, true);
                b.shuffle_deck(Actor);
            });
        })?,
        plain_attack(EnergyCost::single(Darkness, 2, 0), 30)?,
    ]);

    "52" stage1("Malamar", Darkness, 120).cats(&[ApplySpecialCondition, ActiveAttackDamage])
        .verified("Stage 1 Darkness from Inkay, 120 HP, weak Grass, retreat 2. One Darkness Confuses the opposing Active. One Darkness deals 130 only when the opposing Active is Confused, doing nothing otherwise.")
    => CardDraft {
        with_predicates: Some(pbl_52_malamar_attacks),
        ..creature(Grass, 2).evolves("Inkay")
    };

    "53" basic("Nickit", Darkness, 70).cats(&[ActiveAttackDamage])
        .verified("Basic Darkness, 70 HP, weak Grass, retreat 1. One Darkness deals 10. Darkness plus Colorless deals 30.")
    => creature(Grass, 1).attacks(vec![
        plain_attack(EnergyCost::single(Darkness, 1, 0), 10)?,
        plain_attack(EnergyCost::single(Darkness, 1, 1), 30)?,
    ]);

    "55" basic("Morpeko ex", Darkness, 180).ex().cats(&[HandShuffleDraw, ActiveAttackDamage])
        .verified("Basic Darkness ex (2 Prizes), 180 HP, weak Grass, retreat 1. One Darkness shuffles the owner's hand into deck and draws 6 cards. Two Darkness deal 40 plus 40 per damage counter on this attacker. Equivalent printings: https://limitlesstcg.com/cards/PBL/102, https://limitlesstcg.com/cards/PBL/117."),
        reprints [("PBL", "102"), ("PBL", "117")]
    => creature(Grass, 1).attacks(vec![
        attack(EnergyCost::single(Darkness, 1, 0), 0, |b| {
            b.shuffle_hand_into_deck(Actor).draw(Actor, 6);
        })?,
        attack(EnergyCost::single(Darkness, 2, 0), 40, |b| {
            b.deal_scaled_damage(40, 40, DamageScale::HostDamageCounters, false);
        })?,
    ]);

    "57" basic("Maschiff", Darkness, 70).cats(&[ActiveAttackDamage])
        .verified("Basic Darkness, 70 HP, weak Grass, retreat 2. Two Darkness deal 40.")
    => creature(Grass, 2).attacks(vec![
        plain_attack(EnergyCost::single(Darkness, 2, 0), 40)?,
    ]);

    "58" stage1("Mabosstiff", Darkness, 140).cats(&[ActiveAttackDamage])
        .verified("Stage 1 Darkness from Maschiff, 140 HP, weak Grass, retreat 3. Two Darkness deal 60. Three Darkness deal 210 and increase attack damage taken by this creature by 100 (after Weakness and Resistance) during the opponent's next turn.")
    => creature(Grass, 3).evolves("Maschiff").attacks(vec![
        plain_attack(EnergyCost::single(Darkness, 2, 0), 60)?,
        attack(EnergyCost::single(Darkness, 3, 0), 210, |b| {
            b.deal_active_damage(210)
                .apply_host_lock(HostLockKind::IncreaseDamageTaken(100), DURING_OPP_NEXT_TURN);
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

    "60" basic("Skarmory", Metal, 120).cats(&[ActiveAttackDamage])
        .verified("Basic Metal, 120 HP, weak Lightning, resists Fighting, retreat 1. One Metal discards 0 to 2 Basic Metal Energy cards from hand and deals 40 damage per discarded card.")
    => creature(Lightning, 1).resist(Fighting).attacks(vec![
        attack(EnergyCost::single(Metal, 1, 0), 0, |b| {
            pick(
                b,
                PickZone::Hand,
                CardFilter::BasicEnergyOfElement(Metal),
                0,
                2,
                PickDest::ActorDiscard,
                false,
            );
            b.deal_scaled_damage(0, 40, DamageScale::LastCount, false);
        })?,
    ]);

    "63" basic("Bronzor", Metal, 80).cats(&[ActiveAttackDamage])
        .verified("Distinct from TEF 68. Basic Metal, 80 HP, weak Fire, resists Grass, retreat 3. One Metal deals 10, or 40 if the opposing Active is a Metal creature.")
    => creature(Fire, 3).resist(Grass).attacks(vec![
        attack(EnergyCost::single(Metal, 1, 0), 10, |b| {
            b.if_else(
                Condition::ActiveMatches {
                    seat: Opponent,
                    filter: BoardFilter::HasElement(Metal),
                },
                |b| {
                    b.deal_active_damage(40);
                },
                |b| {
                    b.deal_active_damage(10);
                },
            );
        })?,
    ]);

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

    "66" basic("Pikipek", Colorless, 70).cats(&[CoinFlipChance, ActiveAttackDamage])
        .verified("Basic Colorless, 70 HP, weak Lightning, resists Fighting, retreat 1. One Colorless flips two coins and deals a single hit of 10 per heads (no hit on zero heads).")
    => creature(Lightning, 1).resist(Fighting).attacks(vec![attack(cost_c(1), 0, |b| {
        damage_per_heads(b, 2, 10);
    })?]);

    "67" stage1("Trumbeak", Colorless, 90).cats(&[CoinFlipChance, ActiveAttackDamage])
        .verified("Stage 1 Colorless from Pikipek, 90 HP, weak Lightning, resists Fighting, retreat 1. One Colorless flips a coin: tails has no effect; heads deals 30 and shields this creature from opposing attack damage and effects through the opponent's next turn.")
    => creature(Lightning, 1)
        .resist(Fighting)
        .evolves("Pikipek")
        .attacks(vec![attack(cost_c(1), 30, |b| {
            b.on_heads(|b| {
                b.deal_active_damage(30)
                    .apply_host_lock(HostLockKind::PreventDamageAndEffects, DURING_OPP_NEXT_TURN);
            });
        })?]);

    "68" stage2("Toucannon", Colorless, 150).cats(&[DrawCards, ActiveAttackDamage])
        .verified("Stage 2 Colorless from Trumbeak, 150 HP, weak Lightning, resists Fighting, retreat 2. Once per turn per copy, when the deck is non-empty, Aerial Draw draws 1 card. One Colorless deals 60 plus 20 per Benched creature across both players. Equivalent printing: https://limitlesstcg.com/cards/PBL/94."),
        reprints [("PBL", "94")]
    => creature(Lightning, 2)
        .resist(Fighting)
        .evolves("Trumbeak")
        .ability(ability(None, false, |b| {
            b.precondition(Condition::DeckNonEmpty(Actor)).draw(Actor, 1);
        })?)
        .attacks(vec![attack(cost_c(1), 60, |b| {
            b.deal_scaled_damage(60, 20, DamageScale::BothBenchCount, false);
        })?]);

    "69" basic("Type: Null", Colorless, 110).cats(&[ActiveAttackDamage])
        .verified("Basic Colorless, 110 HP, weak Fighting, no resistance, retreat 2. Two Colorless deal 40.")
    => creature(Fighting, 2).attacks(vec![plain_attack(cost_c(2), 40)?]);

    "70" stage1("Silvally", Colorless, 140)
        .cats(&[DeckSearchAndShuffle, ActiveAttackDamage, EnergyRemoval])
        .verified("Stage 1 Colorless from Type: Null, 140 HP, weak Fighting, no resistance, retreat 2. Once per turn per copy, only with an empty hand and non-empty deck, Call a Buddy searches the deck for up to 1 Supporter, reveals it, puts it into hand, and shuffles. Three Colorless deal 130 and discard 1 attached Energy from this creature. Equivalent printing: https://limitlesstcg.com/cards/PBL/95."),
        reprints [("PBL", "95")]
    => creature(Fighting, 2)
        .evolves("Type: Null")
        .ability(ability(None, false, |b| {
            b.preconditions([
                Condition::HandSize {
                    seat: Actor,
                    cmp: Comparison::Eq,
                    n: 0,
                },
                Condition::DeckNonEmpty(Actor),
            ]);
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
        })?)
        .attacks(vec![attack(cost_c(3), 130, |b| {
            b.deal_active_damage(130)
                .move_host_energy(1, 1, CardFilter::AnyEnergy, false, false);
        })?]);

    "71" basic("Bombirdier", Colorless, 100)
        .cats(&[CoinFlipChance, DeckSearchAndShuffle, ActiveAttackDamage])
        .verified("Basic Colorless, 100 HP, weak Lightning, resists Fighting, retreat 1. Two Colorless flip two coins; only on two heads, with a non-empty deck and open Bench space, search the deck for a creature of any stage, reveal it, place it on the Bench, and shuffle. Three Colorless deal 100.")
    => creature(Lightning, 1).resist(Fighting).attacks(vec![
        attack(cost_c(2), 0, pbl_71_challenging_delivery)?,
        plain_attack(cost_c(3), 100)?,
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

    "79" supporter("Jett").cats(&[DrawCards])
        .verified("Supporter. Playable only with a non-empty deck and at least 1 opposing Mega Evolution ex in play. Draws 1 card per opposing Mega Evolution ex in play.")
    => CardDraft {
        with_predicates: Some(pbl_79_jett),
        ..CardDraft::default()
    };

    "80" supporter("Misty's Vitality").cats(&[DeckSearchAndShuffle])
        .verified("Supporter. Playable only with a non-empty deck. Searches the deck for up to 4 Basic Water Energy cards, reveals them, attaches all chosen cards to 1 friendly creature, shuffles the deck, and ends the turn. Equivalent printing: https://limitlesstcg.com/cards/PBL/111."),
        reprints [("PBL", "111")]
    => trainer(|b| {
        b.precondition(Condition::DeckNonEmpty(Actor))
            .attach_all_to_one_chosen_slot(
                CardFilter::BasicEnergyOfElement(Water),
                4,
                BoardFilter::Any,
            )
            .end_turn_after_effect();
    })?;

    "81" supporter("Rust Syndicate Grunt").cats(&[EnergyRemoval])
        .verified("Supporter. Playable only if any friendly creature was Knocked Out during the opponent's last turn and an opposing creature has attached Energy. Discards 1 Energy from 1 opposing creature. Equivalent printing: https://limitlesstcg.com/cards/PBL/112."),
        reprints [("PBL", "112")]
    => trainer(|b| {
        b.preconditions([
            Condition::OppKoLastTurn,
            Condition::HasBoardMatching {
                seat: Opponent,
                filter: BoardFilter::HasAttachedEnergy {
                    special_only: false,
                },
            },
        ])
        .discard_opp_energy(false);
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

fn pbl_50_mandibuzz_attacks(
    mut draft: CardDraft,
    preds: &mut Predicates,
) -> Result<CardDraft, BuildError> {
    let has_special = slot_pred(
        preds,
        SlotPred {
            has_special_energy: Some(true),
            ..SlotPred::default()
        },
    )?;
    draft.attacks = vec![
        attack(EnergyCost::single(Element::Darkness, 1, 0), 0, |b| {
            b.bench_snipe_filtered(70, has_special, false, 1);
        })?,
        plain_attack(EnergyCost::single(Element::Darkness, 2, 1), 120)?,
    ];
    Ok(draft)
}

fn pbl_52_malamar_attacks(
    mut draft: CardDraft,
    preds: &mut Predicates,
) -> Result<CardDraft, BuildError> {
    let not_confused = slot_pred(
        preds,
        SlotPred {
            position: SlotPosition::Active,
            missing_condition_mask: COND_CONFUSED,
            ..SlotPred::default()
        },
    )?;
    draft.attacks = vec![
        attack(EnergyCost::single(Element::Darkness, 1, 0), 0, |b| {
            b.apply_condition(Opponent, COND_CONFUSED);
        })?,
        attack(EnergyCost::single(Element::Darkness, 1, 0), 130, |b| {
            b.unless(
                Condition::ActiveMatches {
                    seat: Opponent,
                    filter: not_confused,
                },
                |b| {
                    b.deal_active_damage(130);
                },
            );
        })?,
    ];
    Ok(draft)
}


/// Challenging Delivery: always flip 2 coins; on double heads, search for any creature to Bench.
fn pbl_71_challenging_delivery(b: &mut ProgramBuilder) {
    b.coin_flip(
        |b| {
            b.on_heads(|b| {
                b.when(Condition::DeckNonEmpty(Actor), |b| {
                    b.when(Condition::HasBenchSpace(Actor), |b| {
                        pick(
                            b,
                            PickZone::Deck,
                            CardFilter::AnyCreature,
                            0,
                            1,
                            PickDest::ActorBenchAnyStage,
                            true,
                        );
                        b.shuffle_deck(Actor);
                    });
                });
            });
        },
        |b| {
            b.on_heads(|_| {});
        },
    );
}

/// Maximum board slots a player can occupy (1 Active + up to 8 Bench).
const PBL_79_MAX_OPPONENT_SLOTS: u8 = 9;

fn pbl_79_jett(draft: CardDraft, preds: &mut Predicates) -> Result<CardDraft, BuildError> {
    let mega_ex = slot_pred(
        preds,
        SlotPred {
            trait_any: TRAIT_MEGA,
            rule_box: Some(true),
            ..SlotPred::default()
        },
    )?;
    predicated_trainer(draft, preds, |b| {
        b.preconditions([
            Condition::DeckNonEmpty(Actor),
            Condition::BoardCountAtLeast {
                seat: Opponent,
                filter: mega_ex,
                min: 1,
            },
        ]);
        let done = b.declare_label();
        for k in (1..=PBL_79_MAX_OPPONENT_SLOTS).rev() {
            let hit = b.declare_label();
            let next = b.declare_label();
            b.jump_if_to(
                Condition::BoardCountAtLeast {
                    seat: Opponent,
                    filter: mega_ex,
                    min: k,
                },
                hit,
            )
            .jump_to(next)
            .bind_label(hit)
            .draw(Actor, k)
            .jump_to(done)
            .bind_label(next);
        }
        b.bind_label(done);
    })
}
