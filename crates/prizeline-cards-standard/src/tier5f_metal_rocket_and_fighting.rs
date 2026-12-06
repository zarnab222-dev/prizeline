//! Wave 6 Metal, Team Rocket and Fighting evolution lines.

use crate::{
    PrintingAlias, StandardCardEntry, alias,
    author::{CardDraft, attack, cost_c, pick, plain_attack, trigger},
    traits::TRAIT_TEAM_ROCKET,
    verified,
};
use prizeline_core::{
    BoardFilter, CardFilter, Condition, Element, EnergyCost, PassiveEffect, PickDest, PickZone,
    RelSeat::{Actor, Opponent},
    TriggerKind,
    bytecode::{DamageScale, HostLockKind, SlotAction, SlotTarget},
    predicates::{CardPred, Predicates},
};
use prizeline_dsl::{
    BuildError, CardSupertype, CreatureStage, EffectCategory as Effect, ElementType, VerifyError,
};

const CREATURE: StandardCardEntry = StandardCardEntry {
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

pub(super) const ENTRIES: &[StandardCardEntry] = &[
    StandardCardEntry {
        canonical_name: "Metagross",
        canonical_set: "CRI",
        canonical_number: "61",
        stage: Some(CreatureStage::Stage2),
        element: Some(ElementType::Metal),
        hp: 180,
        categories: &[
            Effect::ActiveAttackDamage,
            Effect::SwitchActive,
            Effect::EnergyRemoval,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/CRI/61",
            "One Metal deals 60, then the opponent switches their Active with a Bench choice. Three Metal plus one other unit deal 150. Choosing 300 instead discards as many as possible of the required three Metal units. The bonus still applies to a copied attack with too little Metal (Chaos Rising FAQ, https://professorprogram.pokemon.com/news/11518400).",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Team Rocket's Porygon",
        canonical_set: "DRI",
        canonical_number: "153",
        element: Some(ElementType::Colorless),
        hp: 60,
        trait_mask: TRAIT_TEAM_ROCKET,
        categories: &[Effect::OpponentHandRevealDiscard],
        provenance: verified(
            "https://limitlesstcg.com/cards/DRI/153",
            "One unit pays for an attack with no damage. The attacker discards one hand card if possible. Only after that discard does the defender's controller choose a discard from their own hand.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Team Rocket's Porygon2",
        canonical_set: "DRI",
        canonical_number: "154",
        stage: Some(CreatureStage::Stage1),
        element: Some(ElementType::Colorless),
        hp: 90,
        trait_mask: TRAIT_TEAM_ROCKET,
        categories: &[Effect::ActiveAttackDamage],
        provenance: verified(
            "https://limitlesstcg.com/cards/DRI/154",
            "For three units, count the attacking player's discarded Team Rocket Supporters, including duplicates. Each contributes 20 damage.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Okidogi",
        canonical_set: "TWM",
        canonical_number: "111",
        element: Some(ElementType::Fighting),
        hp: 130,
        categories: &[Effect::ContinuousStatModifier, Effect::ActiveAttackDamage],
        provenance: verified(
            "https://limitlesstcg.com/cards/TWM/111",
            "Two Fighting units pay for a 70-damage attack. Providing Darkness on this host raises its HP ceiling by 100 and adds 100 to its attacks against the opposing Active before type modifiers.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Magearna",
        canonical_set: "JTG",
        canonical_number: "107",
        element: Some(ElementType::Metal),
        hp: 90,
        categories: &[
            Effect::ReactiveTrigger,
            Effect::ActiveAttackDamage,
            Effect::DrawCards,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/JTG/107",
            "While this host is Active, each Energy card attached from its controller's hand heals the recipient by 90. One unit pays for 20 damage followed by a two-card draw.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Doublade",
        canonical_set: "POR",
        canonical_number: "57",
        stage: Some(CreatureStage::Stage1),
        element: Some(ElementType::Metal),
        hp: 100,
        categories: &[Effect::ActiveAttackDamage],
        provenance: verified(
            "https://limitlesstcg.com/cards/POR/57",
            "Two units pay for a voluntary simultaneous hand reveal. Each shown copy of Honedge, Doublade or Aegislash adds 60 damage and stays in hand.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Aegislash",
        canonical_set: "POR",
        canonical_number: "58",
        stage: Some(CreatureStage::Stage2),
        element: Some(ElementType::Metal),
        hp: 150,
        categories: &[Effect::ActiveAttackDamage, Effect::PlayRestrictionLock],
        provenance: verified(
            "https://limitlesstcg.com/cards/POR/58",
            "Three units pay for 80. One Metal plus three other units pay for 230 and prevent this attacker from attacking on its next turn.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Archaludon ex",
        canonical_set: "SSP",
        canonical_number: "130",
        stage: Some(CreatureStage::Stage1),
        element: Some(ElementType::Metal),
        hp: 300,
        has_rule_box: true,
        prize_value: 2,
        categories: &[
            Effect::ReactiveTrigger,
            Effect::DiscardRecovery,
            Effect::ActiveAttackDamage,
            Effect::ContinuousStatModifier,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/SSP/130",
            "Evolution from hand permits attaching zero to two discarded basic Metal Energy, with a friendly Metal recipient chosen for each. Three Metal units pay for 220 and suppress the attacker's Weakness through the opponent's next turn.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Annihilape",
        canonical_set: "PBL",
        canonical_number: "41",
        stage: Some(CreatureStage::Stage2),
        element: Some(ElementType::Psychic),
        hp: 150,
        categories: &[
            Effect::ActiveAttackDamage,
            Effect::PlaceDamageCounters,
            Effect::CoinFlipChance,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/PBL/41",
            "When attack damage would knock out this host, heads leaves it at 10 HP. Two Psychic units pay for 100 Active damage and five counters on one opposing Benched creature.",
        ),
        ..CREATURE
    },
];

pub(super) const PRINTING_ALIASES: &[PrintingAlias] = &[
    alias("SFA", "74", "TWM", "111"),
    alias("PRE", "57", "TWM", "111"),
    alias("MEP", "67", "POR", "57"),
    alias("POR", "98", "POR", "57"),
    alias("SSP", "224", "SSP", "130"),
    alias("SSP", "241", "SSP", "130"),
];

fn add_weaponized_swords(
    mut draft: CardDraft,
    predicates: &mut Predicates,
) -> Result<CardDraft, BuildError> {
    let species_any = ["Honedge", "Doublade", "Aegislash"].map(|name| {
        Some(
            crate::worlds_2026::card_def_id(name)
                .expect("registered sword evolution line")
                .0
                + 1,
        )
    });
    let filter = predicates
        .card(CardPred {
            species_any,
            ..Default::default()
        })
        .map_err(VerifyError::InvalidPredicate)?;
    draft.attacks.push(attack(cost_c(2), 0, |b| {
        b.reveal_in_hand(filter, 0, u8::MAX).deal_scaled_damage(
            0,
            60,
            DamageScale::LastCount,
            false,
        );
    })?);
    Ok(draft)
}

pub(super) fn author_card(entry: &StandardCardEntry) -> Option<Result<CardDraft, BuildError>> {
    use Element::{Darkness, Fighting, Fire, Grass, Metal, Psychic};
    let build = || -> Result<Option<CardDraft>, BuildError> {
        let draft = match (entry.canonical_set, entry.canonical_number) {
            ("CRI", "61") => CardDraft {
                evolves_from: Some("Metang"),
                weakness: Some(Fire),
                resistance: Some(Grass),
                retreat: 3,
                attacks: vec![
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
                ],
                ..Default::default()
            },
            ("DRI", "153") => CardDraft {
                weakness: Some(Fighting),
                retreat: 1,
                attacks: vec![attack(cost_c(1), 0, |b| {
                    b.discard_hand_exactly(Actor, 1)
                        .when(Condition::LastCountPositive, |b| {
                            b.discard_hand_exactly(Opponent, 1);
                        });
                })?],
                ..Default::default()
            },
            ("DRI", "154") => CardDraft {
                evolves_from: Some("Team Rocket's Porygon"),
                weakness: Some(Fighting),
                retreat: 1,
                attacks: vec![attack(cost_c(3), 0, |b| {
                    b.deal_scaled_damage(
                        0,
                        20,
                        DamageScale::ZoneCount(
                            Actor,
                            PickZone::Discard,
                            CardFilter::SupporterWithTrait(TRAIT_TEAM_ROCKET),
                        ),
                        false,
                    );
                })?],
                ..Default::default()
            },
            ("TWM", "111") => {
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
            }
            ("JTG", "107") => CardDraft {
                weakness: Some(Fire),
                resistance: Some(Grass),
                retreat: 1,
                trigger: Some(trigger(
                    TriggerKind::OnOwnerAttachEnergyFromHand,
                    false,
                    None,
                    |b| {
                        b.precondition(Condition::HostIsActive)
                            .slot_op(SlotTarget::TriggerSubject, SlotAction::Heal(90));
                    },
                )?),
                attacks: vec![attack(cost_c(1), 20, |b| {
                    b.deal_active_damage(20).draw(Actor, 2);
                })?],
                ..Default::default()
            },
            ("POR", "57") => CardDraft {
                evolves_from: Some("Honedge"),
                weakness: Some(Fire),
                resistance: Some(Grass),
                retreat: 2,
                with_predicates: Some(add_weaponized_swords),
                ..Default::default()
            },
            ("POR", "58") => CardDraft {
                evolves_from: Some("Doublade"),
                weakness: Some(Fire),
                resistance: Some(Grass),
                retreat: 3,
                attacks: vec![
                    plain_attack(cost_c(3), 80)?,
                    attack(EnergyCost::single(Metal, 1, 3), 230, |b| {
                        b.deal_active_damage(230)
                            .apply_host_lock(HostLockKind::CantAttack, 3);
                    })?,
                ],
                ..Default::default()
            },
            ("SSP", "130") => CardDraft {
                evolves_from: Some("Duraludon"),
                weakness: Some(Fire),
                resistance: Some(Grass),
                retreat: 2,
                trigger: Some(trigger(TriggerKind::OnEvolveFromHand, true, None, |b| {
                    let metal = CardFilter::BasicEnergyOfElement(Metal);
                    b.precondition(Condition::HasZoneMatching {
                        seat: Actor,
                        zone: PickZone::Discard,
                        filter: metal,
                        min: 1,
                    });
                    pick(
                        b,
                        PickZone::Discard,
                        metal,
                        0,
                        2,
                        PickDest::AttachToMatchingActorSlots(BoardFilter::HasElement(Metal)),
                        true,
                    );
                })?),
                attacks: vec![attack(EnergyCost::single(Metal, 3, 0), 220, |b| {
                    b.deal_active_damage(220)
                        .apply_host_lock(HostLockKind::NoWeakness, 2);
                })?],
                ..Default::default()
            },
            ("PBL", "41") => CardDraft {
                evolves_from: Some("Primeape"),
                weakness: Some(Darkness),
                resistance: Some(Fighting),
                retreat: 2,
                passive: PassiveEffect::CoinFlipSurviveKo { hp_left: 10 },
                attacks: vec![attack(EnergyCost::single(Psychic, 2, 0), 100, |b| {
                    b.deal_active_damage(100)
                        .when(Condition::HasBenchCreature(Opponent), |b| {
                            b.choose_board_slot(Opponent, BoardFilter::BenchOnly)
                                .place_counters_on_selected_slot(5);
                        });
                })?],
                ..Default::default()
            },
            _ => return Ok(None),
        };
        Ok(Some(draft))
    };
    build().transpose()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{compile_standard_card_pool, test_harness::*};
    use prizeline_core::{Action, CardDef};

    fn board(attacker: Card, energies: &[Card]) -> Board<'_> {
        let mut board = empty_board();
        board[0] = slot_card(attacker, energies);
        board[OPP] = basic("Mega Excadrill ex");
        board
    }

    fn position(board: Board<'_>) -> Position<'_> {
        let mut pos = Position::on(board);
        for prizes in &mut pos.prizes {
            prizes[0] = card("Abra");
        }
        pos
    }

    fn mode(count: u8) -> Action {
        Action::ChooseCount { count }
    }

    #[test]
    fn printings_aliases_and_evolution_lineages_resolve() {
        let pool = compile_standard_card_pool().unwrap();
        assert_eq!(ENTRIES.len(), 9);
        assert_eq!(PRINTING_ALIASES.len(), 6);
        assert_shard_verified(ENTRIES, PRINTING_ALIASES);
        for (set, number, base, weakness, resistance, retreat) in [
            (
                "CRI",
                "61",
                Some("Metang"),
                Element::Fire,
                Some(Element::Grass),
                3,
            ),
            ("DRI", "153", None, Element::Fighting, None, 1),
            (
                "DRI",
                "154",
                Some("Team Rocket's Porygon"),
                Element::Fighting,
                None,
                1,
            ),
            ("TWM", "111", None, Element::Psychic, None, 2),
            ("JTG", "107", None, Element::Fire, Some(Element::Grass), 1),
            (
                "POR",
                "57",
                Some("Honedge"),
                Element::Fire,
                Some(Element::Grass),
                2,
            ),
            (
                "POR",
                "58",
                Some("Doublade"),
                Element::Fire,
                Some(Element::Grass),
                3,
            ),
            (
                "SSP",
                "130",
                Some("Duraludon"),
                Element::Fire,
                Some(Element::Grass),
                2,
            ),
            (
                "PBL",
                "41",
                Some("Primeape"),
                Element::Darkness,
                Some(Element::Fighting),
                2,
            ),
        ] {
            let def = &pool.card_defs[pid(set, number).0 as usize];
            assert_eq!(
                def.evolves_from_species,
                base.map(|n| pool.card_defs[id(n).0 as usize].species_id)
            );
            assert_eq!(
                (def.weakness, def.resistance, def.retreat_cost),
                (Some(weakness), resistance, retreat)
            );
            if let Some(base) = base {
                let mut pos = position(board(card(base), &[]));
                pos.board[1] = basic("Abra");
                pos.hand[0].push(by_printing(set, number));
                let mut g = pos.game();
                let evolve = |slot| Action::Evolve {
                    def_id: def.id,
                    slot,
                };
                assert!(!g.legal(evolve(1)));
                g.act(evolve(0));
                assert_eq!(g.slot_def(0), Some(def.id));
            }
        }
    }

    #[test]
    fn metagross_gust_is_chosen_by_defender_after_damage() {
        let metal = [card("Metal Energy")];
        let mut b = board(by_printing("CRI", "61"), &metal);
        let mut alone = position(b).game();
        alone.act(ATTACK_0);
        assert_eq!(alone.damage(OPP), 60);
        b[OPP_BENCH] = basic("Abra");
        b[OPP_BENCH + 1] = basic("Duraludon");
        let mut g = position(b).game();
        g.act(ATTACK_0);
        assert_eq!(g.damage(OPP), 60);
        g.act_p1(target(OPP_BENCH + 1));
        assert_eq!(g.slot_def(OPP), Some(id("Duraludon")));
        assert_eq!(g.damage(OPP_BENCH + 1), 60);
    }

    #[test]
    fn metallic_hammer_counts_metal_units_including_double_wildcard() {
        let metal = card("Metal Energy");
        let double = by_printing("TEF", "162");
        let water = card("Water Energy");
        let energy = [metal, double, water];
        let mut g = position(board(by_printing("CRI", "61"), &energy)).game();
        g.act(ATTACK_1);
        let mut keep = g.fork();
        keep.act(mode(0));
        assert_eq!(keep.damage(OPP), 150);
        assert_eq!(keep.energy(0), sorted(vec![metal.0, double.0, water.0]));
        g.act(mode(1));
        assert!(!g.legal(choose_card(water)));
        g.act(choose_card(double));
        assert!(!g.legal(Action::Done));
        g.act(choose_card(metal));
        assert_eq!(g.energy(0), [water.0]);
        assert_eq!(g.damage(OPP), 300);
    }

    #[test]
    fn copied_metallic_hammer_discards_as_much_as_available_including_zero() {
        for available in 0..=2 {
            let dark = card("Darkness Energy");
            let metal = card("Metal Energy");
            let mut energy = vec![dark; 2];
            energy.extend(vec![metal; available]);
            let mut b = board(card("N's Zoroark ex"), &energy);
            b[1] = basic("Metagross");
            let mut pos = position(b);
            // Synthetic eligibility lets the registry's actual copy attack exercise the FAQ
            // without requiring a second shard's implementation of Slowking.
            pos.patch_defs = Some(|defs: &mut [CardDef]| {
                defs[pid("CRI", "61").0 as usize].trait_mask |= crate::traits::TRAIT_N;
            });
            let mut g = pos.game();
            g.act(ATTACK_0);
            g.act(target(1));
            g.act(mode(1));
            g.act(mode(1));
            for _ in 0..available {
                g.act(choose_card(metal));
            }
            assert_eq!(g.damage(OPP), 300);
            assert_eq!(g.energy(0), [dark.0; 2]);
        }
    }

    #[test]
    fn porygon_discard_is_mandatory_private_and_conditional_on_first_discard() {
        let energy = [card("Water Energy")];
        let mut pos = position(board(by_printing("DRI", "153"), &energy));
        pos.hand[1] = cards(&["Abra", "Fire Energy"]);
        let mut empty = pos.game();
        empty.act(ATTACK_0);
        assert!(empty.opp_view().own_discard.is_empty());
        pos.hand[0] = cards(&["Grass Energy", "Metal Energy"]);
        let mut g = pos.game();
        g.act(ATTACK_0);
        assert!(!g.legal(Action::Done));
        g.act(choose("Grass Energy"));
        assert!(g.view().opp_revealed_hand.is_empty());
        assert!(!g.legal(Action::Done));
        g.act_p1(choose("Fire Energy"));
        assert_eq!(g.view().own_discard, [id("Grass Energy")]);
        assert_eq!(g.opp_view().own_discard, [id("Fire Energy")]);
        assert_eq!(g.damage(OPP), 0);
        pos.hand[1].clear();
        let mut no_opponent_cards = pos.game();
        no_opponent_cards.act(ATTACK_0);
        no_opponent_cards.act(choose("Metal Energy"));
        assert_eq!(no_opponent_cards.view().own_discard, [id("Metal Energy")]);
    }

    #[test]
    fn porygon2_counts_only_friendly_discarded_rocket_supporters() {
        let energy = [card("Team Rocket's Energy"), card("Water Energy")];
        let mut pos = position(board(by_printing("DRI", "154"), &energy));
        pos.hand[0] = cards(&["Team Rocket's Proton"]);
        pos.discard[1] = cards(&["Team Rocket's Giovanni"]);
        pos.discard[0] = cards(&[
            "Team Rocket's Porygon",
            "Team Rocket's Energy",
            "Boss's Orders",
        ]);
        let mut zero = pos.game();
        zero.act(ATTACK_0);
        assert_eq!(zero.damage(OPP), 0);
        pos.discard[0].extend(cards(&[
            "Team Rocket's Archer",
            "Team Rocket's Archer",
            "Team Rocket's Ariana",
        ]));
        let mut three = pos.game();
        three.act(ATTACK_0);
        assert_eq!(three.damage(OPP), 60);
    }

    #[test]
    fn okidogi_gains_both_bonuses_from_darkness_or_a_wildcard() {
        for (extra, hp, hit) in [
            (card("Water Energy"), 130, 70),
            (card("Darkness Energy"), 230, 170),
            (by_printing("ASC", "216"), 230, 170),
        ] {
            let energy = [card("Fighting Energy"); 2];
            let mut pos = position(board(by_printing("TWM", "111"), &energy));
            pos.board[1] = slot_card(by_printing("SFA", "74"), &[]);
            pos.hand[0] = vec![extra];
            let mut g = pos.game();
            assert_eq!(g.state.effective_hp(&g.spec, 0), 130);
            g.act(Action::AttachEnergy {
                def_id: extra.0,
                slot: 0,
            });
            assert_eq!(g.state.effective_hp(&g.spec, 0), hp);
            assert_eq!(g.state.effective_hp(&g.spec, 1), 130);
            g.act(ATTACK_0);
            assert_eq!(g.damage(OPP), hit);
        }
    }

    #[test]
    fn magearna_heals_only_the_hand_attachment_recipient_while_active() {
        let water = card("Water Energy");
        for (active, recipient, damage, expected) in [
            (true, 1, 120, 30),
            (true, 1, 40, 0),
            (true, 0, 40, 0),
            (false, 0, 120, 120),
        ] {
            let mut b = board(card("Magearna"), &[]);
            b[1] = basic("Bloodmoon Ursaluna ex");
            if !active {
                b.swap(0, 1);
            }
            b[recipient].damage = damage;
            b[1 - recipient].damage = 20;
            let mut pos = position(b);
            pos.hand[0] = vec![water];
            let mut g = pos.game();
            g.act(Action::AttachEnergy {
                def_id: water.0,
                slot: recipient as u8,
            });
            assert_eq!(
                (g.damage(recipient), g.damage(1 - recipient)),
                (expected, 20)
            );
        }
        let attached = [water];
        let mut pos = position(board(card("Magearna"), &attached));
        pos.deck[0] = cards(&["Abra", "Metal Energy"]);
        let mut g = pos.game();
        g.act(ATTACK_0);
        assert_eq!(g.damage(OPP), 20);
        assert_eq!(
            sorted(g.view().own_hand),
            sorted(vec![id("Abra"), id("Metal Energy")])
        );
    }

    #[test]
    fn magearna_does_not_heal_an_attachment_from_discard() {
        let mut b = board(card("Magearna"), &[]);
        b[1] = basic("Duraludon");
        b[1].damage = 60;
        let mut pos = position(b);
        pos.hand[0] = cards(&["Archaludon ex"]);
        pos.discard[0] = cards(&["Metal Energy"]);
        let mut g = pos.game();
        g.act(Action::Evolve {
            def_id: id("Archaludon ex"),
            slot: 1,
        });
        g.act(mode(1));
        g.act(choose("Metal Energy"));
        g.act(target(1));
        assert_eq!(g.energy(1), [id("Metal Energy")]);
        assert_eq!(g.damage(1), 60);
    }

    #[test]
    fn suppressing_okidogis_ability_removes_both_bonuses() {
        let energy = cards(&["Fighting Energy", "Fighting Energy", "Darkness Energy"]);
        let mut b = board(by_printing("TWM", "111"), &energy);
        b[OPP] = basic("Flutter Mane");
        let mut g = position(b).game();
        assert_eq!(g.state.effective_hp(&g.spec, 0), 130);
        g.act(ATTACK_0);
        assert_eq!(g.damage(OPP), 70);
    }

    #[test]
    fn doublade_reveals_only_committed_copies_simultaneously_and_keeps_them() {
        let energy = [card("Water Energy"); 2];
        let mut pos = position(board(by_printing("POR", "98"), &energy));
        pos.hand[0] = cards(&["Honedge", "Honedge", "Doublade", "Aegislash", "Duraludon"]);
        let mut g = pos.game();
        g.act(ATTACK_0);
        assert!(!g.legal(choose("Duraludon")));
        let mut skip = g.fork();
        for _ in &pos.hand[0] {
            skip.act(Action::Done);
        }
        assert_eq!(skip.damage(OPP), 0);
        for name in ["Honedge", "Doublade", "Honedge", "Aegislash"] {
            assert!(g.opp_view().opp_revealed_hand.is_empty());
            g.act(choose(name));
        }
        assert!(!g.legal(choose("Honedge")));
        g.act(Action::Done);
        assert_eq!(g.damage(OPP), 240);
        assert_eq!(
            sorted(g.opp_view().opp_revealed_hand),
            sorted(vec![
                id("Honedge"),
                id("Doublade"),
                id("Honedge"),
                id("Aegislash")
            ])
        );
        assert_eq!(g.view().own_hand.len(), 5);
    }

    #[test]
    fn aegislash_metal_slash_blocks_both_attacks_for_one_own_turn() {
        let energy = [card("Metal Energy"); 4];
        let mut g = position(board(card("Aegislash"), &energy)).game();
        let mut slash = g.fork();
        slash.act(ATTACK_0);
        assert_eq!(slash.damage(OPP), 80);
        slash.act_p1(Action::EndTurn);
        assert!(slash.legal(ATTACK_0) && slash.legal(ATTACK_1));
        g.act(ATTACK_1);
        assert_eq!(g.damage(OPP), 230);
        g.act_p1(Action::EndTurn);
        assert!(!g.legal(ATTACK_0) && !g.legal(ATTACK_1));
        g.act(Action::EndTurn);
        g.act_p1(Action::EndTurn);
        assert!(g.legal(ATTACK_0) && g.legal(ATTACK_1));
    }

    #[test]
    fn archaludon_evolution_accepts_only_basic_metal_and_allows_split_or_same_host() {
        let metal = card("Metal Energy");
        let special = by_printing("TEF", "162");
        let mut b = board(card("Duraludon"), &[]);
        b[1] = basic("Magearna");
        b[2] = basic("Abra");
        let mut pos = position(b);
        pos.hand[0] = vec![by_printing("SSP", "241")];
        pos.discard[0] = vec![metal, metal, metal, special, card("Water Energy")];
        let mut g = pos.game();
        g.act(Action::Evolve {
            def_id: pid("SSP", "130"),
            slot: 0,
        });
        let mut decline = g.fork();
        decline.act(mode(0));
        assert_eq!(decline.view().own_discard.len(), 5);
        g.act(mode(1));
        assert!(g.legal(Action::Done));
        assert!(!g.legal(choose_card(special)) && !g.legal(choose("Water Energy")));
        g.act(choose_card(metal));
        assert!(!g.legal(target(2)));
        g.act(target(1));
        let mut stop = g.fork();
        stop.act(Action::Done);
        assert_eq!(stop.energy(1), [metal.0]);
        g.act(choose_card(metal));
        let mut same = g.fork();
        same.act(target(1));
        assert_eq!(same.energy(1), [metal.0; 2]);
        g.act(target(0));
        assert_eq!(g.energy(0), [metal.0]);
        assert_eq!(g.energy(1), [metal.0]);
        assert_eq!(g.view().own_discard.len(), 3);
    }

    #[test]
    fn archaludon_has_no_fire_weakness_on_the_opponents_next_turn() {
        let metal = [card("Metal Energy"); 3];
        let fire = [card("Fire Energy"); 4];
        let mut b = board(card("Archaludon ex"), &metal);
        b[OPP] = slot("Ethan's Ho-Oh ex", &fire);
        let mut g = position(b).game();
        g.act(ATTACK_0);
        assert_eq!(g.damage(OPP), 220);
        g.act_p1(ATTACK_0);
        assert_eq!(g.damage(0), 160);
        assert!(
            g.view()
                .slot_locks_and_attack_history
                .iter()
                .all(|e| e.kind != prizeline_core::EffectKind::NoWeakness)
        );
    }

    #[test]
    fn annihilape_places_all_five_counters_on_one_chosen_bench_or_skips_an_empty_bench() {
        let energy = [card("Psychic Energy"); 2];
        let mut b = board(card("Annihilape"), &energy);
        let mut alone = position(b).game();
        alone.act(ATTACK_0);
        assert_eq!(alone.damage(OPP), 100);
        b[OPP_BENCH] = basic("Duraludon");
        b[OPP_BENCH + 1] = basic("Magearna");
        let mut g = position(b).game();
        g.act(ATTACK_0);
        assert!(!g.legal(target(OPP)));
        g.act(target(OPP_BENCH + 1));
        assert_eq!(
            (g.damage(OPP), g.damage(OPP_BENCH), g.damage(OPP_BENCH + 1)),
            (100, 0, 50)
        );
    }

    #[test]
    fn annihilape_flips_only_on_lethal_attack_damage() {
        let energy = [card("Psychic Energy"); 2];
        let mut b = board(card("Annihilape"), &energy);
        b[OPP] = basic("Annihilape");
        let mut nonlethal = position(b).game();
        nonlethal.act(ATTACK_0);
        assert_eq!(nonlethal.damage(OPP), 100);
        b[OPP].damage = 60;
        let mut g = position(b).game();
        g.act(ATTACK_0);
        let mut heads = g.fork();
        heads.flip(true);
        assert_eq!(heads.damage(OPP), 140);
        g.flip(false);
        assert_eq!(g.slot_def(OPP), None);

        b[OPP] = basic("Mega Excadrill ex");
        b[OPP_BENCH] = basic("Annihilape");
        b[OPP_BENCH].damage = 100;
        let mut counters = position(b).game();
        counters.act(ATTACK_0);
        counters.act(target(OPP_BENCH));
        assert_eq!(counters.slot_def(OPP_BENCH), None);
        assert_eq!(counters.view().own_prizes_len, 5);
    }
}
