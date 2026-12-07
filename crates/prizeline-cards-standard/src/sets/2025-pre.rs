//! `PRE` — Prismatic Evolutions: canonical printings, reprint aliases, and card authoring.

use super::shared::*;
use crate::author::{
    CardDraft, ability, attack, cost_c, cost_p, pick, plain_attack, trigger,
};
use crate::traits::TRAIT_TERA;
use prizeline_core::RelSeat::{Actor, Opponent};
use prizeline_core::bytecode::{DamageScale, HostLockKind, TopDeckRest};
use prizeline_core::{
    BoardFilter, COND_POISONED, CardFilter, Condition, Element, EnergyCost, MAX_BOARD_SLOTS,
    PassiveEffect, PickDest, PickZone, TriggerKind,
};
use prizeline_dsl::ProgramBuilder;

define_set! {
    "PRE";
    prelude {
        use Element::{Darkness, Fighting, Fire, Grass, Lightning, Psychic, Water};
        let rwl = EnergyCost::triple(Fire, 1, Water, 1, Lightning, 1, 0);
    }

    "6" stage1("Leafeon ex", Grass, 270).ex().tera()
        .cats(&[PreventBenchAttackDamage, ActiveAttackDamage])
        .verified("Stage 1 Grass Tera ex from Eevee, 270 HP, Fire weakness, retreat 2. Grass plus one Colorless deal 60 per Energy attached across the opponent's whole board. Grass, Fire and Water deal 230 and heal 100 from each friendly Benched creature."),
        reprints [("PRE", "144")]
    => creature(Fire, 2).evolves("Eevee").attacks(vec![
        attack(EnergyCost::single(Grass, 1, 1), 0, |b| {
            b.deal_scaled_damage(
                0,
                60,
                DamageScale::BoardEnergy {
                    seat: Opponent,
                    filter: BoardFilter::Any,
                    element: None,
                },
                false,
            );
        })?,
        attack(
            EnergyCost::triple(Grass, 1, Fire, 1, Water, 1, 0),
            230,
            |b| {
                b.deal_active_damage(230)
                    .heal_board_filtered(BoardFilter::BenchOnly, 100);
            },
        )?,
    ]);

    "14" stage1("Flareon ex", Fire, 270).ex().tera()
        .cats(&[PreventBenchAttackDamage, DeckSearchAndShuffle, ActiveAttackDamage])
        .verified("Stage 1 Fire Tera ex from Eevee, 270 HP, Water weakness, retreat 2. Fire plus one Colorless deal 130, then up to two Basic Energy found in the deck go onto one friendly creature and the deck is shuffled. Fire, Water and Lightning deal 280 and the attacker cannot attack during its owner's next turn."),
        reprints [("PRE", "146")]
    => creature(Water, 2).evolves("Eevee").attacks(vec![
        attack(EnergyCost::single(Fire, 1, 1), 130, |b| {
            b.deal_active_damage(130).attach_all_to_one_chosen_slot(
                CardFilter::BasicEnergy,
                2,
                BoardFilter::Any,
            );
        })?,
        attack(rwl, 280, |b| {
            b.deal_active_damage(280)
                .apply_host_lock(HostLockKind::CantAttack, UNTIL_END_OF_NEXT_OWN_TURN);
        })?,
    ]);

    "21" stage1("Seaking", Water, 110).traits(TRAIT_FESTIVAL)
        .cats(&[ActiveAttackDamage, DrawCards, ContinuousStatModifier])
        .verified("Deals 60 and draws two. Festival Grounds permits a second attack, including after a defending replacement.")
    => creature(Lightning, 1)
        .evolves("Goldeen")
        .passive(PassiveEffect::AllowSecondAttackWhileConditionShieldStadium)
        .attacks(vec![attack(cost_c(1), 60, |b| {
            b.deal_active_damage(60).draw(Actor, 2);
        })?]);

    "35" basic("Duskull", Psychic, 60).cats(&[DiscardRecovery, ActiveAttackDamage])
        .verified("The first attack benches up to three copies of this species from the controller's discard. The second attack deals 30."),
        reprints [("SFA", "18"), ("SFA", "68")]
    => creature(Darkness, 1).resist(Fighting).attacks(vec![
        attack(cost_p(), 0, |b| {
            pick(
                b,
                PickZone::Discard,
                CardFilter::SameSpeciesAsSource,
                0,
                3,
                PickDest::ActorBench,
                false,
            );
        })?,
        plain_attack(EnergyCost::single(Psychic, 2, 0), 30)?,
    ]);

    "36" stage1("Dusclops", Psychic, 90).cats(&[PlaceDamageCounters, ActiveAttackDamage])
        .verified("Its once-per-turn ability places five counters on a single opposing creature and then KOs its host. Its attack deals 50."),
        reprints [("SFA", "19"), ("SFA", "69")]
    => creature(Darkness, 2)
        .resist(Fighting)
        .evolves("Duskull")
        .ability(ability(None, false, |b| {
            b.place_counters_on_chosen_opp_slot(5).self_ko_host();
        })?)
        .attacks(vec![plain_attack(EnergyCost::single(Psychic, 2, 0), 50)?]);

    "37" stage2("Dusknoir", Psychic, 160)
        .cats(&[PlaceDamageCounters, ActiveAttackDamage, PlayRestrictionLock])
        .verified("Its once-per-turn ability places thirteen counters on a single opposing creature and then KOs its host. Its attack deals 150 and locks the defender's retreat for the next turn."),
        reprints [("SFA", "20"), ("SFA", "70")]
    => creature(Darkness, 3)
        .resist(Fighting)
        .evolves("Dusclops")
        .ability(ability(None, false, |b| {
            b.place_counters_on_chosen_opp_slot(13).self_ko_host();
        })?)
        .attacks(vec![attack(EnergyCost::single(Psychic, 2, 1), 150, |b| {
            b.deal_active_damage(150)
                .apply_host_lock(HostLockKind::CantRetreatOppActive, 2);
        })?]);

    "50" basic("Riolu", Fighting, 70).cats(&[ActiveAttackDamage, CoinFlipChance])
        .verified_src("https://limitlesstcg.com/cards/PRE/50; official-rulebook-2026-02", "Basic Fighting 70 HP (distinct printing sharing species with MEG/76); [F] 10 + 20 on heads coin flip; weak Psychic, retreat 1")
    => creature(Psychic, 1).attacks(vec![attack(cost_f(1), 10, |b| {
        b.coin_flip(
            |b| {
                b.deal_active_damage(30);
            },
            |b| {
                b.deal_active_damage(10);
            },
        );
    })?]);

    "54" basic("Bloodmoon Ursaluna", Fighting, 150).cats(&[ReactiveTrigger, ActiveAttackDamage])
        .verified("Benching it from hand during its owner's turn optionally lets up to two Basic Fighting Energy cards attach from hand onto it without disclosing hidden hand contents before the choice. Its attack deals 100 plus 30 per damage counter on the opposing Active.")
    => creature(Grass, 4)
        .trigger(trigger(TriggerKind::OnBenchFromHand, true, None, |b| {
            b.precondition(Condition::HandNonEmpty(Actor));
            pick(
                b,
                PickZone::Hand,
                CardFilter::BasicEnergyOfElement(Fighting),
                0,
                2,
                PickDest::AttachToHost,
                true,
            );
        })?)
        .attacks(vec![attack(
            EnergyCost::single(Fighting, 2, 1),
            100,
            |b| {
                b.deal_scaled_damage(100, 30, DamageScale::OppActiveDamageCounters, false);
            },
        )?]);

    "75" basic("Eevee ex", Colorless, 200).ex().tera()
        .cats(&[PreventBenchAttackDamage, ActiveAttackDamage])
        .verified("Basic Colorless Tera ex, 200 HP, Fighting weakness, retreat 1. Any ex that evolves from Eevee may evolve from it when played from hand, with normal timing. Fire, Water and Lightning deal 200."),
        reprints [("PRE", "167"), ("SVP", "174")]
    => CardDraft {
        evolution_alias: Some((registry_species("Eevee"), CardFilter::RuleBoxCreature)),
        ..creature(Fighting, 1).attacks(vec![plain_attack(rwl, 200)?])
    };

    "86" basic("Regigigas", Colorless, 160).cats(&[ActiveAttackDamage])
        .verified("Four Colorless pay for a 100-damage hit, increased to 330 against a Tera defender.")
    => creature(Fighting, 4).attacks(vec![attack(cost_c(4), 100, jewel_breaker)?]);

    "95" tool("Binding Mochi").cats(&[ContinuousStatModifier])
        .verified("Poison on the holder adds 40 to its attack damage against the defending Active before type modifiers. The SFA/55 printing has the same effect (https://limitlesstcg.com/cards/SFA/55)."),
        reprints [("SFA", "55")]
    => passive(PassiveEffect::ActiveDamageBoostWhileCondition {
        cond: Condition::HostHasCondition(COND_POISONED),
        amount: 40,
    });

    "112" supporter("Janine's Secret Art").cats(&[DeckSearchAndShuffle, ApplySpecialCondition])
        .verified("Supporter: pick up to 2 own Darkness creatures; each picked creature receives one basic Darkness Energy pulled from the deck, then shuffle; when the Active received Energy this way it becomes Poisoned. Reprints https://limitlesstcg.com/cards/SFA/59, https://limitlesstcg.com/cards/SFA/88 and https://limitlesstcg.com/cards/PRE/173 share this text."),
        reprints [("PRE", "173"), ("SFA", "59"), ("SFA", "88")]
    => trainer(|b| {
        let dark = BoardFilter::HasElement(Darkness);
        b.preconditions([
            Condition::DeckNonEmpty(Actor),
            Condition::HasBoardMatching {
                seat: Actor,
                filter: dark,
            },
        ])
        .search_attach_to_chosen_board(dark, Darkness, 2, COND_POISONED);
    })?;

    // Same gate as the other discard-your-hand Supporters: playable while either the
    // discard or the search can do something.
    "115" supporter("Larry's Skill").cats(&[DeckSearchAndShuffle])
        .verified("Discard the whole hand, then search the deck for up to one creature, one Supporter, and one Basic Energy, reveal them into the hand, and shuffle."),
        reprints [("PRE", "139")]
    => trainer(|b| {
        b.any_preconditions([
            Condition::DeckNonEmpty(Actor),
            Condition::HasHandDiscardable(1),
        ])
        .discard_hand_down_to(Actor, 0)
        .search_deck_triple_to_hand([
            CardFilter::AnyCreature,
            CardFilter::Supporter,
            CardFilter::BasicEnergy,
        ]);
    })?;

    "116" item("Max Rod").ace_spec().cats(&[DiscardRecovery])
        .verified("ACE SPEC Item (rarity line on the official database entry https://www.pokemon.com/us/pokemon-tcg/pokemon-cards/series/sv8pt5/116/). Return one to five cards from your discard pile to hand, each a Pokémon or a Basic Energy in any mix; unplayable without at least one such card.")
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
            5,
            PickDest::ActorHand,
            true,
        );
    })?;

    "127" item("Roto-Stick").cats(&[DeckSearchAndShuffle])
        .verified("Inspect the first four privately. Any Supporters the player keeps become public as they enter hand. Randomize the remaining deck.")
    => trainer(|b| {
        // A nonempty deck still gets shuffled when all four inspected cards are kept.
        b.precondition(Condition::DeckNonEmpty(Actor))
            .top_deck_pick_revealed(4, 0, 4, CardFilter::Supporter, TopDeckRest::Bottom)
            .when(Condition::DeckNonEmpty(Actor), |b| {
                b.shuffle_deck(Actor);
            });
    })?;
}


fn jewel_breaker(b: &mut ProgramBuilder) {
    let base = b.declare_label();
    let bonus = b.declare_label();
    let count = |filter, min| Condition::BoardCountAtLeast {
        seat: Opponent,
        filter,
        min,
    };
    // Only the Active can contribute to the board count without contributing to
    // the Bench count. At the highest occupied threshold, a tie means base damage.
    for n in (1..=(MAX_BOARD_SLOTS / 2) as u8).rev() {
        b.jump_if_to(count(BoardFilter::BenchWithTrait(TRAIT_TERA), n), base)
            .jump_if_to(count(BoardFilter::HasTrait(TRAIT_TERA), n), bonus);
    }
    b.bind_label(base).deal_active_damage(100).halt();
    b.bind_label(bonus).deal_active_damage(330);
}

