//! Wave 6h Standard printings: Lightning, Water, and Dragon attackers and evolution lines.

use crate::author::{CardDraft, attack, cost_c, pick, plain_attack, trigger};
use crate::traits::{TRAIT_ANCIENT, TRAIT_FESTIVAL, TRAIT_IONO, TRAIT_MEGA};
use crate::{PrintingAlias, StandardCardEntry, alias, verified};
use prizeline_core::bytecode::{
    DamageScale, HitKind, HostLockKind, SlotAction, SlotTarget, TargetedHits,
};
use prizeline_core::{
    BoardFilter, COND_PARALYZED, CardFilter, Condition, Element, EnergyCost, PassiveEffect,
    PickDest, PickZone,
    RelSeat::{Actor, Opponent},
    TriggerKind,
};
use prizeline_dsl::{BuildError, CardSupertype, CreatureStage, EffectCategory, ElementType};

/// Host-lock horizon that ends after the effect owner's next turn.
const UNTIL_END_OF_NEXT_OWN_TURN: u8 = 3;
/// Host-lock horizon that ends after the next opposing turn.
const THROUGH_NEXT_OPPOSING_TURN: u8 = 2;
const ANY_AMOUNT: u8 = u8::MAX;

const BASIC: StandardCardEntry = StandardCardEntry {
    canonical_name: "",
    canonical_set: "",
    canonical_number: "",
    supertype: CardSupertype::Creature,
    stage: Some(CreatureStage::Basic),
    trainer_kind: None,
    energy_kind: None,
    element: None,
    hp: 0,
    prize_value: 1,
    trait_mask: 0,
    has_rule_box: false,
    is_ace_spec: false,
    is_tera: false,
    categories: &[],
    provenance: verified("", ""),
};

pub const ENTRIES: &[StandardCardEntry] = &[
    StandardCardEntry {
        canonical_name: "Goldeen",
        canonical_set: "TWM",
        canonical_number: "44",
        element: Some(ElementType::Water),
        hp: 50,
        trait_mask: TRAIT_FESTIVAL,
        categories: &[
            EffectCategory::CoinFlipChance,
            EffectCategory::EnergyRemoval,
            EffectCategory::ContinuousStatModifier,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/TWM/44",
            "Festival Lead lets it attack twice while Festival Grounds is in play, including after a knockout and promotion. Two Colorless deal 10, then flip once; heads discards one Energy from the opposing Active.",
        ),
        ..BASIC
    },
    StandardCardEntry {
        canonical_name: "Iono's Voltorb",
        canonical_set: "JTG",
        canonical_number: "47",
        element: Some(ElementType::Lightning),
        hp: 70,
        trait_mask: TRAIT_IONO,
        categories: &[EffectCategory::ActiveAttackDamage],
        provenance: verified(
            "https://limitlesstcg.com/cards/JTG/47",
            "Two Colorless deal 20 plus 20 per Lightning Energy unit attached across the attacker owner's Iono's creatures.",
        ),
        ..BASIC
    },
    StandardCardEntry {
        canonical_name: "Palafin",
        canonical_set: "TWM",
        canonical_number: "60",
        stage: Some(CreatureStage::Stage1),
        element: Some(ElementType::Water),
        hp: 100,
        categories: &[
            EffectCategory::ReactiveTrigger,
            EffectCategory::DeckSearchAndShuffle,
            EffectCategory::ActiveAttackDamage,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/TWM/60",
            "Once during its owner's turn, moving from Active to Bench may swap in a Palafin ex searched from deck; attachments, damage, and time in play stay on the slot, the old card goes to the deck, and the deck is shuffled. Water plus Colorless deals 30.",
        ),
        ..BASIC
    },
    StandardCardEntry {
        canonical_name: "Palafin ex",
        canonical_set: "TWM",
        canonical_number: "61",
        stage: Some(CreatureStage::Stage1),
        element: Some(ElementType::Water),
        hp: 340,
        prize_value: 2,
        has_rule_box: true,
        categories: &[
            EffectCategory::ActiveAttackDamage,
            EffectCategory::PlayRestrictionLock,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/TWM/61",
            "Enters play only through Palafin's swap Ability. One Water deals 250 and the attacker cannot attack during its owner's next turn.",
        ),
        ..BASIC
    },
    StandardCardEntry {
        canonical_name: "Mega Eelektross ex",
        canonical_set: "ASC",
        canonical_number: "61",
        stage: Some(CreatureStage::Stage2),
        element: Some(ElementType::Lightning),
        hp: 350,
        prize_value: 3,
        trait_mask: TRAIT_MEGA,
        has_rule_box: true,
        categories: &[
            EffectCategory::BenchSnipeDamage,
            EffectCategory::ActiveAttackDamage,
            EffectCategory::EnergyRemoval,
            EffectCategory::ApplySpecialCondition,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/ASC/61",
            "Two Lightning hit two different opposing creatures for 60 each (Weakness and Resistance only on the Active). Three Lightning deal 190, then the attacker may discard two Lightning Energy units from itself to Paralyze the opposing Active.",
        ),
        ..BASIC
    },
    StandardCardEntry {
        canonical_name: "Stunfisk",
        canonical_set: "ASC",
        canonical_number: "62",
        element: Some(ElementType::Lightning),
        hp: 110,
        categories: &[
            EffectCategory::ActiveAttackDamage,
            EffectCategory::PlayRestrictionLock,
            EffectCategory::ContinuousStatModifier,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/ASC/62",
            "One Lightning deals 30; the defender cannot retreat during the next opposing turn and takes 100 more attack damage, after Weakness and Resistance, during the attacker owner's next turn.",
        ),
        ..BASIC
    },
    StandardCardEntry {
        canonical_name: "Ampharos",
        canonical_set: "CRI",
        canonical_number: "29",
        stage: Some(CreatureStage::Stage2),
        element: Some(ElementType::Lightning),
        hp: 160,
        categories: &[
            EffectCategory::ContinuousStatModifier,
            EffectCategory::ActiveAttackDamage,
            EffectCategory::PlayRestrictionLock,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/CRI/29",
            "While both hands hold the same number of cards, its attacks deal 80 more to the opposing Active before Weakness and Resistance. Lightning plus Colorless deals 140 and that attack is unusable during its owner's next turn.",
        ),
        ..BASIC
    },
    StandardCardEntry {
        canonical_name: "Raging Bolt",
        canonical_set: "SCR",
        canonical_number: "111",
        element: Some(ElementType::Dragon),
        hp: 130,
        trait_mask: TRAIT_ANCIENT,
        categories: &[
            EffectCategory::BenchSnipeDamage,
            EffectCategory::ActiveAttackDamage,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/SCR/111",
            "Lightning plus Fighting deals 30 per Energy unit attached to the attacker to one chosen opposing creature (Weakness and Resistance only on the Active). Lightning, Fighting, and Colorless deal 130.",
        ),
        ..BASIC
    },
    StandardCardEntry {
        canonical_name: "Tapu Koko",
        canonical_set: "ASC",
        canonical_number: "67",
        element: Some(ElementType::Lightning),
        hp: 120,
        categories: &[
            EffectCategory::DrawCards,
            EffectCategory::ActiveAttackDamage,
            EffectCategory::EnergyRemoval,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/ASC/67",
            "One Lightning, usable on the first turn even when going first, discards the whole hand then draws five. Two Lightning plus Colorless deal 130 and discard two Energy units from the attacker.",
        ),
        ..BASIC
    },
];

pub const PRINTING_ALIASES: &[PrintingAlias] = &[
    alias("PRE", "20", "TWM", "44"),
    alias("SVP", "126", "TWM", "61"),
    alias("TWM", "193", "TWM", "61"),
    alias("PRE", "151", "TWM", "61"),
    alias("ASC", "266", "ASC", "61"),
    alias("ASC", "278", "ASC", "61"),
    alias("MEP", "75", "CRI", "29"),
    alias("CRI", "90", "CRI", "29"),
];

/// Species id `compile_standard_card_pool` assigns to `name` (first registry index + 1).
fn registry_species(name: &str) -> Result<u16, BuildError> {
    crate::all_standard_cards()
        .iter()
        .position(|e| e.canonical_name == name)
        .map(|i| i as u16 + 1)
        .ok_or(BuildError::Verify(
            prizeline_dsl::VerifyError::InvalidPredicate("missing registered species"),
        ))
}

pub fn author_card(entry: &StandardCardEntry) -> Option<Result<CardDraft, BuildError>> {
    build(entry).transpose()
}

fn build(entry: &StandardCardEntry) -> Result<Option<CardDraft>, BuildError> {
    use Element::{Fighting, Lightning, Water};
    let draft = match (entry.canonical_set, entry.canonical_number) {
        ("TWM", "44") => CardDraft {
            weakness: Some(Lightning),
            retreat: 1,
            passive: PassiveEffect::AllowSecondAttackWhileConditionShieldStadium,
            attacks: vec![attack(cost_c(2), 10, |b| {
                b.deal_active_damage(10).on_heads(|b| {
                    b.slot_op(
                        SlotTarget::OppActive,
                        SlotAction::DiscardEnergy {
                            special_only: false,
                        },
                    );
                });
            })?],
            ..CardDraft::default()
        },
        ("JTG", "47") => CardDraft {
            weakness: Some(Fighting),
            retreat: 1,
            attacks: vec![attack(cost_c(2), 20, |b| {
                b.deal_scaled_damage(
                    20,
                    20,
                    DamageScale::BoardEnergy {
                        seat: Actor,
                        filter: BoardFilter::HasTrait(TRAIT_IONO),
                        element: Some(Lightning),
                    },
                    false,
                );
            })?],
            ..CardDraft::default()
        },
        ("TWM", "60") => {
            let palafin_ex = registry_species("Palafin ex")?;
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
        }
        ("TWM", "61") => CardDraft {
            evolves_from: Some("Finizen"),
            weakness: Some(Lightning),
            retreat: 2,
            enter_only_via_effect: true,
            attacks: vec![attack(EnergyCost::single(Water, 1, 0), 250, |b| {
                b.deal_active_damage(250)
                    .apply_host_lock(HostLockKind::CantAttack, UNTIL_END_OF_NEXT_OWN_TURN);
            })?],
            ..CardDraft::default()
        },
        ("ASC", "61") => CardDraft {
            evolves_from: Some("Eelektrik"),
            weakness: Some(Fighting),
            retreat: 2,
            attacks: vec![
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
            ],
            ..CardDraft::default()
        },
        ("ASC", "62") => CardDraft {
            weakness: Some(Fighting),
            retreat: 2,
            attacks: vec![attack(EnergyCost::single(Lightning, 1, 0), 30, |b| {
                b.deal_active_damage(30)
                    .apply_host_lock(
                        HostLockKind::CantRetreatOppActive,
                        THROUGH_NEXT_OPPOSING_TURN,
                    )
                    .apply_slot_lock(
                        SlotTarget::OppActive,
                        HostLockKind::IncreaseDamageTaken(100),
                        UNTIL_END_OF_NEXT_OWN_TURN,
                    );
            })?],
            ..CardDraft::default()
        },
        ("CRI", "29") => CardDraft {
            evolves_from: Some("Flaaffy"),
            weakness: Some(Fighting),
            retreat: 2,
            passive: PassiveEffect::ActiveDamageBoostWhileCondition {
                cond: Condition::HandSizesEqual,
                amount: 80,
            },
            attacks: vec![attack(EnergyCost::single(Lightning, 1, 1), 140, |b| {
                b.deal_active_damage(140)
                    .apply_host_lock(HostLockKind::CantUseAttackSlot, UNTIL_END_OF_NEXT_OWN_TURN);
            })?],
            ..CardDraft::default()
        },
        ("SCR", "111") => CardDraft {
            retreat: 3,
            attacks: vec![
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
            ],
            ..CardDraft::default()
        },
        ("ASC", "67") => {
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
        }
        _ => return Ok(None),
    };
    Ok(Some(draft))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_harness::*;
    use crate::{PrintingId, compile_standard_card_pool, resolve_printing};
    use prizeline_core::{Action, Seat, SettledBoardSlot, Stage};

    const TANK: &str = "Mega Kangaskhan ex";
    const LIGHTNING: &str = "Lightning Energy";
    const WATER: &str = "Water Energy";
    const FIGHTING: &str = "Fighting Energy";
    const DECLINE: Action = Action::ChooseCount { count: 0 };
    const ACCEPT: Action = Action::ChooseCount { count: 1 };

    fn goldeen() -> Card {
        by_printing("TWM", "44")
    }

    /// A creature that entered on turn 1 with `under` evolution cards and `energy` attached.
    fn evolved<'a>(root: Card, under: &'a [Card], energy: &'a [Card]) -> SettledBoardSlot<'a> {
        SettledBoardSlot {
            under_evolutions: under,
            ..slot_card(root, energy)
        }
    }

    fn game(board: Board<'_>, hands: [&[&str]; 2], deck: &[&str]) -> Game {
        let mut pos = Position::on(board);
        pos.run_seed = 7;
        pos.hand = hands.map(cards);
        pos.deck[0] = cards(deck);
        pos.game()
    }

    #[test]
    fn verified_printings_compile_with_their_stats_lineages_and_attack_costs() {
        use Element::{Dragon, Fighting, Lightning, Water};
        assert_shard_verified(ENTRIES, PRINTING_ALIASES);
        let pool = compile_standard_card_pool().unwrap();
        let w = |n, c| EnergyCost::single(Water, n, c);
        let l = |n, c| EnergyCost::single(Lightning, n, c);
        let lf = |c| EnergyCost::dual(Lightning, 1, Fighting, 1, c);
        #[rustfmt::skip]
        let cases = [
            ("TWM", "44", "Goldeen", 50, Water, Some(Lightning), 1, Stage::Basic, None, vec![cost_c(2)], (1, false, TRAIT_FESTIVAL), false),
            ("JTG", "47", "Iono's Voltorb", 70, Lightning, Some(Fighting), 1, Stage::Basic, None, vec![cost_c(2)], (1, false, TRAIT_IONO), false),
            ("TWM", "60", "Palafin", 100, Water, Some(Lightning), 1, Stage::Stage1, Some("Finizen"), vec![w(1, 1)], (1, false, 0), true),
            ("TWM", "61", "Palafin ex", 340, Water, Some(Lightning), 2, Stage::Stage1, Some("Finizen"), vec![w(1, 0)], (2, true, 0), false),
            ("ASC", "61", "Mega Eelektross ex", 350, Lightning, Some(Fighting), 2, Stage::Stage2, Some("Eelektrik"), vec![l(2, 0), l(3, 0)], (3, true, TRAIT_MEGA), false),
            ("ASC", "62", "Stunfisk", 110, Lightning, Some(Fighting), 2, Stage::Basic, None, vec![l(1, 0)], (1, false, 0), false),
            ("CRI", "29", "Ampharos", 160, Lightning, Some(Fighting), 2, Stage::Stage2, Some("Flaaffy"), vec![l(1, 1)], (1, false, 0), false),
            ("SCR", "111", "Raging Bolt", 130, Dragon, None, 3, Stage::Basic, None, vec![lf(0), lf(1)], (1, false, TRAIT_ANCIENT), false),
            ("ASC", "67", "Tapu Koko", 120, Lightning, Some(Fighting), 1, Stage::Basic, None, vec![l(1, 0), l(2, 1)], (1, false, 0), false),
        ];
        assert_eq!(ENTRIES.len(), cases.len());
        for (set, number, name, hp, element, weakness, retreat, stage, base, costs, rules, trig) in
            cases
        {
            let index = resolve_printing(&PrintingId::new(set, number)).unwrap();
            let entry = &crate::all_standard_cards()[index];
            assert_eq!(entry.canonical_name, name);
            assert_eq!(
                entry.provenance.ruling.source,
                format!("https://limitlesstcg.com/cards/{set}/{number}")
            );
            let def = &pool.card_defs[index];
            assert_eq!(
                (
                    def.hp,
                    def.element,
                    def.weakness,
                    def.resistance,
                    def.retreat_cost
                ),
                (hp, element, weakness, None, retreat),
                "{name}"
            );
            assert_eq!(
                (def.stage, def.evolves_from_species),
                (
                    Some(stage),
                    base.map(|n| pool.card_defs[id(n).0 as usize].species_id)
                ),
                "{name}"
            );
            assert_eq!((def.prize_value, def.has_rule_box, def.trait_mask), rules);
            assert!(!def.is_tera && def.ability.is_none());
            assert_eq!(def.trigger.is_some(), trig, "{name}");
            assert_eq!(def.enter_only_via_effect, name == "Palafin ex");
            assert_eq!(
                def.attacks
                    .iter()
                    .flatten()
                    .map(|a| a.cost)
                    .collect::<Vec<_>>(),
                costs,
                "{name}"
            );
        }
        // Both Goldeen printings share one species, so Seaking evolves from either.
        let old = &pool.card_defs[pid("PBL", "13").0 as usize];
        let new = &pool.card_defs[goldeen().0.0 as usize];
        assert_ne!(old.id, new.id);
        assert_eq!(old.species_id, new.species_id);
        assert_eq!(
            pool.card_defs[id("Seaking").0 as usize].evolves_from_species,
            Some(new.species_id)
        );
        for (set, number, canonical) in [
            ("PRE", "20", ("TWM", "44")),
            ("SVP", "126", ("TWM", "61")),
            ("TWM", "193", ("TWM", "61")),
            ("PRE", "151", ("TWM", "61")),
            ("ASC", "266", ("ASC", "61")),
            ("ASC", "278", ("ASC", "61")),
            ("MEP", "75", ("CRI", "29")),
            ("CRI", "90", ("CRI", "29")),
        ] {
            assert_eq!(
                pid(set, number),
                pid(canonical.0, canonical.1),
                "{set}-{number}"
            );
        }
    }

    #[test]
    fn whirlpool_hits_for_ten_then_heads_discards_one_energy_from_the_defender() {
        let water = cards(&[WATER, WATER]);
        let opp = cards(&[LIGHTNING, WATER]);
        for heads in [false, true] {
            let mut board = empty_board();
            board[0] = slot_card(goldeen(), &water);
            board[OPP] = slot(TANK, &opp);
            board[OPP_BENCH] = slot(TANK, &opp);
            let mut g = game(board, [&[]; 2], &[]);
            g.act(ATTACK_0);
            assert_eq!(g.damage(OPP), 10);
            g.flip(heads);
            if heads {
                assert!(g.legal(choose(LIGHTNING)) && g.legal(choose(WATER)));
                g.act(choose(LIGHTNING));
            }
            let left = g.energy(OPP);
            assert_eq!(
                left,
                if heads {
                    vec![id(WATER)]
                } else {
                    sorted(vec![id(LIGHTNING), id(WATER)])
                }
            );
            assert_eq!(g.energy(OPP_BENCH).len(), 2, "bench untouched");
        }
    }

    #[test]
    fn festival_lead_lets_goldeen_attack_twice_only_with_festival_grounds() {
        let water = cards(&[WATER, WATER]);
        for stadium in [false, true] {
            let mut board = empty_board();
            board[0] = slot_card(goldeen(), &water);
            board[OPP] = basic(TANK);
            let mut g = game(board, [&["Festival Grounds"], &[]], &[]);
            if stadium {
                g.act(play("Festival Grounds"));
            }
            g.act(ATTACK_0);
            g.flip(false);
            if stadium {
                assert!(g.view().second_attack_only);
                g.act(ATTACK_0);
                g.flip(false);
                assert_eq!(g.damage(OPP), 20);
            } else {
                assert_eq!(g.damage(OPP), 10);
            }
            assert_eq!(g.view().active_seat, Seat::P1);
        }
    }

    #[test]
    fn voltaic_chain_counts_lightning_units_on_every_ionos_creature_only() {
        let one = cards(&[LIGHTNING]);
        let two = cards(&[LIGHTNING, LIGHTNING]);
        let mixed = cards(&[LIGHTNING, WATER]);
        let mut board = empty_board();
        board[0] = slot("Iono's Voltorb", &mixed);
        board[OWN_BENCH] = slot("Iono's Wattrel", &two);
        board[OWN_BENCH + 1] = slot("Stunfisk", &one);
        board[OPP] = basic(TANK);
        board[OPP_BENCH] = slot("Iono's Wattrel", &two);
        let mut g = game(board, [&[]; 2], &[]);
        g.act(ATTACK_0);
        assert_eq!(g.damage(OPP), 20 + 20 * 3);
    }

    fn palafin_board<'a>(under: &'a [Card], energy: &'a [Card]) -> Board<'a> {
        let mut board = empty_board();
        board[0] = SettledBoardSlot {
            damage: 30,
            ..evolved(card("Palafin"), under, energy)
        };
        board[OWN_BENCH] = basic("Stunfisk");
        board[OPP] = basic(TANK);
        board
    }

    #[test]
    fn zero_to_hero_swaps_in_palafin_ex_keeping_the_slot_on_switch_and_retreat() {
        let under = cards(&["Finizen"]);
        let energy = cards(&[WATER, WATER]);
        for retreat in [false, true] {
            let hand: &[&str] = if retreat { &[] } else { &["Switch"] };
            let mut g = game(palafin_board(&under, &energy), [hand, &[]], &["Palafin ex"]);
            let deck_len = g.view().own_deck_len;
            if retreat {
                g.act(Action::Retreat {
                    bench_slot: OWN_BENCH as u8,
                });
                // A one-Energy retreat cost with a single Energy name pays itself.
            } else {
                g.act(play("Switch"));
                g.act(target(OWN_BENCH));
            }
            assert_eq!(g.slot_def(0), Some(id("Stunfisk")));
            assert_eq!(g.slot_def(OWN_BENCH), Some(id("Palafin")));
            assert_eq!(g.legal_actions(), [DECLINE, ACCEPT]);
            g.act(ACCEPT);
            g.act(choose("Palafin ex"));
            g.settle();
            let bench = g.slot(OWN_BENCH);
            assert_eq!(bench.root_def, Some(id("Palafin ex")));
            assert_eq!(bench.damage, 30);
            assert_eq!(bench.under_evolutions, vec![id("Finizen")]);
            let kept = if retreat { 1 } else { 2 };
            assert_eq!(bench.attached_energy.len(), kept);
            // The Palafin card replaced the searched Palafin ex in the deck.
            let view = g.view();
            assert_eq!(view.own_deck_len, deck_len);
            assert!(!view.own_discard.contains(&id("Palafin")));
        }
    }

    #[test]
    fn zero_to_hero_is_optional_and_palafin_ex_never_enters_from_hand() {
        let under = cards(&["Finizen"]);
        let energy = cards(&[WATER]);
        let mut g = game(
            palafin_board(&under, &energy),
            [&["Switch"], &[]],
            &["Palafin ex"],
        );
        g.act(play("Switch"));
        g.act(target(OWN_BENCH));
        assert_eq!(g.legal_actions(), [DECLINE, ACCEPT]);
        g.act(DECLINE);
        assert_eq!(g.slot_def(OWN_BENCH), Some(id("Palafin")));
        assert_eq!(g.view().phase, prizeline_core::Phase::Main);

        let mut board = empty_board();
        board[0] = basic("Finizen");
        board[OPP] = basic(TANK);
        let g = game(board, [&["Palafin ex", "Palafin"], &[]], &[]);
        let ex = id("Palafin ex");
        assert!(g.legal(Action::Evolve {
            def_id: id("Palafin"),
            slot: 0
        }));
        assert!(!g.legal_actions().iter().any(|a| matches!(
            a,
            Action::Evolve { def_id, .. } | Action::PlayBasicToBench { def_id } if *def_id == ex
        )));
    }

    #[test]
    fn giga_impact_hits_for_250_and_skips_the_next_own_attack() {
        let under = cards(&["Finizen"]);
        let water = cards(&[WATER]);
        let mut board = empty_board();
        board[0] = evolved(card("Palafin ex"), &under, &water);
        board[OPP] = basic(TANK);
        let mut g = game(board, [&[]; 2], &[]);
        g.act(ATTACK_0);
        assert_eq!(g.damage(OPP), 250);
        g.act(Action::EndTurn);
        assert!(!g.legal(ATTACK_0));
        g.act(Action::EndTurn);
        g.act(Action::EndTurn);
        assert!(g.legal(ATTACK_0));
    }

    fn eelektross_board(energy: &[Card]) -> Board<'_> {
        static UNDER: std::sync::OnceLock<Vec<Card>> = std::sync::OnceLock::new();
        let under = UNDER.get_or_init(|| cards(&["Eelektrik", "Tynamo"]));
        let mut board = empty_board();
        board[0] = evolved(card("Mega Eelektross ex"), under, energy);
        board[OPP] = basic(TANK);
        board[OPP_BENCH] = basic("Stunfisk");
        board[OPP_BENCH + 1] = basic("Stunfisk");
        board
    }

    #[test]
    fn split_bomb_hits_two_distinct_opposing_creatures_for_sixty() {
        let energy = cards(&[LIGHTNING, LIGHTNING]);
        let mut g = game(eelektross_board(&energy), [&[]; 2], &[]);
        g.act(ATTACK_0);
        g.act(target(OPP));
        assert!(!g.legal(target(OPP)), "targets are distinct");
        g.act(target(OPP_BENCH + 1));
        assert_eq!(
            [OPP, OPP_BENCH, OPP_BENCH + 1].map(|s| g.damage(s)),
            [60, 0, 60]
        );

        // A lone opposing creature takes a single hit.
        let mut board = eelektross_board(&energy);
        board[OPP_BENCH] = SettledBoardSlot::default();
        board[OPP_BENCH + 1] = SettledBoardSlot::default();
        let mut g = game(board, [&[]; 2], &[]);
        g.act(ATTACK_0);
        g.act(target(OPP));
        assert_eq!(g.damage(OPP), 60);
        assert_eq!(g.view().active_seat, Seat::P1);
    }

    #[test]
    fn disaster_shock_paralyzes_only_when_two_lightning_units_are_discarded() {
        let energy = cards(&[LIGHTNING, LIGHTNING, LIGHTNING, WATER]);
        for shock in [false, true] {
            let mut g = game(eelektross_board(&energy), [&[]; 2], &[]);
            g.act(ATTACK_1);
            assert_eq!(g.damage(OPP), 190);
            let modes = [
                Action::ChooseCount { count: 0 },
                Action::ChooseCount { count: 1 },
            ];
            assert_eq!(g.legal_actions(), modes);
            g.act(modes[usize::from(shock)]);
            while g.legal(choose(LIGHTNING)) {
                assert!(!g.legal(choose(WATER)), "only Lightning may pay");
                g.act(choose(LIGHTNING));
            }
            let view = g.view();
            let paralyzed = view.board[OPP].as_ref().unwrap().special_conditions & COND_PARALYZED;
            assert_eq!(paralyzed != 0, shock);
            let left = if shock {
                vec![LIGHTNING, WATER]
            } else {
                vec![LIGHTNING, LIGHTNING, LIGHTNING, WATER]
            };
            assert_eq!(g.energy(0), sorted(left.iter().map(|n| id(n)).collect()));
            assert_eq!(view.own_discard.len(), if shock { 2 } else { 0 });
        }
    }

    #[test]
    fn pouncing_trap_blocks_retreat_then_adds_100_on_the_next_own_turn() {
        let one = cards(&[LIGHTNING]);
        let water = cards(&[WATER, WATER, WATER, WATER]);
        let mut board = empty_board();
        board[0] = slot("Stunfisk", &one);
        board[OPP] = slot(TANK, &water);
        board[OPP_BENCH] = basic("Stunfisk");
        let mut g = game(board, [&[]; 2], &[]);
        g.act(ATTACK_0);
        assert_eq!(g.damage(OPP), 30);
        assert!(!g.legal(Action::Retreat {
            bench_slot: OPP_BENCH as u8
        }));
        g.act(Action::EndTurn);
        g.act(ATTACK_0);
        assert_eq!(g.damage(OPP), 30 + 30 + 100);
        // The bonus expires after that turn, while the second trap renews the retreat lock.
        assert!(!g.legal(Action::Retreat {
            bench_slot: OPP_BENCH as u8
        }));
    }

    #[test]
    fn pouncing_trap_bonus_ends_when_the_defender_leaves_the_active_spot() {
        let one = cards(&[LIGHTNING]);
        let mut board = empty_board();
        board[0] = slot("Stunfisk", &one);
        board[OPP] = basic(TANK);
        board[OPP_BENCH] = basic(TANK);
        let mut g = game(board, [&[], &["Switch"]], &[]);
        g.act(ATTACK_0);
        g.act(play("Switch"));
        g.act(target(OPP_BENCH));
        g.act(Action::EndTurn);
        assert_eq!(g.slot_def(OPP_BENCH), Some(id(TANK)));
        assert_eq!(g.damage(OPP_BENCH), 30);
        g.act(ATTACK_0);
        assert_eq!(g.damage(OPP), 30, "fresh Active takes no bonus");
    }

    fn ampharos_board(energy: &[Card]) -> Board<'_> {
        static UNDER: std::sync::OnceLock<Vec<Card>> = std::sync::OnceLock::new();
        let under = UNDER.get_or_init(|| cards(&["Flaaffy", "Mareep"]));
        let mut board = empty_board();
        board[0] = evolved(card("Ampharos"), under, energy);
        board[OPP] = basic(TANK);
        board
    }

    #[test]
    fn synchro_pulse_adds_80_only_while_hand_sizes_match() {
        let energy = cards(&[LIGHTNING, WATER]);
        for (hands, damage) in [
            ([&[][..], &[][..]], 220),
            ([&[WATER][..], &[][..]], 140),
            ([&[WATER][..], &[LIGHTNING][..]], 220),
        ] {
            let mut g = game(ampharos_board(&energy), hands, &[]);
            g.act(ATTACK_0);
            assert_eq!(g.damage(OPP), damage, "{hands:?}");
        }
    }

    #[test]
    fn flashing_bolt_is_unusable_during_the_next_own_turn() {
        let energy = cards(&[LIGHTNING, WATER]);
        let mut g = game(ampharos_board(&energy), [&[]; 2], &[]);
        g.act(ATTACK_0);
        g.act(Action::EndTurn);
        assert!(!g.legal(ATTACK_0));
        g.act(Action::EndTurn);
        g.act(Action::EndTurn);
        assert!(g.legal(ATTACK_0));
    }

    #[test]
    fn thunderburst_storm_scales_with_attached_units_onto_one_chosen_target() {
        let energy = cards(&[LIGHTNING, FIGHTING, WATER]);
        for (choice, expected) in [(OPP, [90, 0]), (OPP_BENCH, [0, 90])] {
            let mut board = empty_board();
            board[0] = slot("Raging Bolt", &energy);
            board[OPP] = basic(TANK);
            board[OPP_BENCH] = basic("Stunfisk");
            let mut g = game(board, [&[]; 2], &[]);
            g.act(ATTACK_0);
            g.act(target(choice));
            assert_eq!([g.damage(OPP), g.damage(OPP_BENCH)], expected);
            assert_eq!(g.energy(0).len(), 3);
        }
        let mut board = empty_board();
        board[0] = slot("Raging Bolt", &energy);
        board[OPP] = basic(TANK);
        let mut g = game(board, [&[]; 2], &[]);
        g.act(ATTACK_1);
        assert_eq!(g.damage(OPP), 130);
    }

    #[test]
    fn fast_flight_works_on_the_first_turn_going_first_and_replaces_the_hand() {
        let one = cards(&[LIGHTNING]);
        let mut board = empty_board();
        board[0] = slot("Tapu Koko", &one);
        board[OPP] = basic(TANK);
        let mut pos = Position::on(board);
        pos.turn = 1;
        pos.hand = [cards(&["Switch", WATER]), vec![]];
        let mut g = pos.game();
        assert!(g.legal(ATTACK_0));
        g.act(ATTACK_0);
        g.act(choose("Switch"));
        g.act(choose(WATER));
        g.settle();
        let view = g.view();
        assert_eq!(
            sorted(view.own_discard.clone()),
            sorted(vec![id("Switch"), id(WATER)])
        );
        assert_eq!(view.own_hand.len(), 5);
        assert_eq!(g.damage(OPP), 0);

        // Thunder Blast keeps the normal first-turn restriction.
        let three = cards(&[LIGHTNING, LIGHTNING, LIGHTNING]);
        let mut board = empty_board();
        board[0] = slot("Tapu Koko", &three);
        board[OPP] = basic(TANK);
        let mut pos = Position::on(board);
        pos.turn = 1;
        let g = pos.game();
        assert!(g.legal(ATTACK_0) && !g.legal(ATTACK_1));
    }

    #[test]
    fn thunder_blast_hits_for_130_and_discards_two_energy_units() {
        let three = cards(&[LIGHTNING, LIGHTNING, WATER]);
        let mut board = empty_board();
        board[0] = slot("Tapu Koko", &three);
        board[OPP] = basic(TANK);
        let mut g = game(board, [&[]; 2], &[]);
        g.act(ATTACK_1);
        assert_eq!(g.damage(OPP), 130);
        while g.view().own_discard.len() < 2 {
            g.act(g.legal_actions()[0]);
        }
        assert_eq!(g.energy(0).len(), 1);
        assert_eq!(g.view().active_seat, Seat::P1);
    }
}
