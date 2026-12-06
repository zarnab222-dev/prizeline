mod m7b_passives {
    use super::*;
    use crate::spec::EnergyProvision;
    use crate::state::COND_BURNED;

    fn verify_public(st: &MatchState, spec: &MatchSpec) {
        st.verify_invariants().unwrap();
        for seat in [Seat::P0, Seat::P1] {
            assert_opp_noninterference(st, spec, seat);
            if st.header.chooser == seat as u8 {
                let sampled = st.clone_with_permuted_hidden(spec, seat, 41);
                assert_eq!(st.legal_actions(spec), sampled.legal_actions(spec));
            }
        }
    }

    #[test]
    fn attack_search_evolves_only_its_original_host_and_shuffles_on_failure() {
        let mut spec = expansion_spec(vec![
            Instr::SwitchActive {
                seat: RelSeat::Actor,
            },
            Instr::SearchAndEvolveHostFromDeck,
        ]);
        spec.card_defs[1].stage = Some(Stage::Stage1);
        spec.card_defs[1].evolves_from_species = Some(spec.card_defs[0].species_id);
        spec.card_defs[6].evolves_from_species = Some(spec.card_defs[1].species_id);
        spec.card_defs[0].attacks[0].as_mut().unwrap().program = Some(ProgramId(0));
        let mut st = ready_main_state(&spec, 1);
        st.board[0].turn_entered = 1;
        let bench = move_def_deck_to_bench(&mut st, &spec, Seat::P0, CardDefId(0));
        st.apply_action(&spec, Action::Attack { attack_idx: 0 })
            .unwrap();
        st.apply_action(&spec, Action::ChooseSlot { slot: bench as u8 })
            .unwrap();

        assert!(
            st.player_view(&spec, Seat::P0)
                .own_revealed
                .contains(&CardDefId(1))
        );
        assert!(st.player_view(&spec, Seat::P1).own_revealed.is_empty());
        assert_eq!(
            st.legal_actions(&spec).as_slice(),
            &[Action::Done, Action::ChooseCardDef { def_id: CardDefId(1) }]
        );
        verify_public(&st, &spec);
        let mut declined = st.snapshot();
        declined.apply_action(&spec, Action::Done).unwrap();
        assert_eq!(declined.header.chance_kind, ChanceKind::ShuffleDeck as u8);
        assert_eq!(declined.evo_depth(bench), 0);
        verify_public(&declined, &spec);

        st.apply_action(
            &spec,
            Action::ChooseCardDef {
                def_id: CardDefId(1),
            },
        )
        .unwrap();
        assert_eq!(st.evo_depth(0), 0);
        assert_eq!(st.evo_depth(bench), 1);
        assert_eq!(
            spec.def_id_of(CardId(st.board[bench].root_card)),
            CardDefId(1)
        );
        assert_eq!(st.header.chance_kind, ChanceKind::ShuffleDeck as u8);
        st.apply_chance(&spec, 0).unwrap();
        verify_public(&st, &spec);
    }

    #[test]
    fn host_cure_and_filtered_attack_immunity_preserve_unrelated_effects() {
        let mut spec = expansion_spec(vec![Instr::ClearHostConditions]);
        let mut st = ready_main_state(&spec, 3);
        st.apply_special_condition(&spec, 0, COND_CONFUSED | COND_POISONED | COND_BURNED);
        st.apply_special_condition(&spec, 9, COND_POISONED);
        st.board[0].damage = 20;
        run_main_program(&mut st, &spec);
        assert_eq!(st.board[0].special_conditions, 0);
        assert_eq!(st.board[0].damage, 20);
        assert_eq!(st.board[9].special_conditions, COND_POISONED);
        let mask = spec.card_defs[0].trait_mask;
        spec.card_defs[5].passive =
            PassiveEffect::PreventDamageFromOppBoardFilter(BoardFilter::HasTrait(mask));
        attach_from_deck(&mut st, &spec, Seat::P1, 5, 9);
        st.deal_attack_damage(&spec, Seat::P0, 9, 50, false);
        assert_eq!(st.board[9].damage, 0);
        assert!(!st.attack_effect_shield(&spec, 9));
        st.deal_attack_damage(&spec, Seat::P0, 9, 50, true);
        assert_eq!(st.board[9].damage, 50);
        spec.card_defs[0].trait_mask = 0;
        spec.card_defs[0].has_rule_box = true;
        st.deal_attack_damage(&spec, Seat::P0, 9, 50, false);
        assert_eq!(st.board[9].damage, 100);
        verify_public(&st, &spec);
    }

    #[test]
    fn restricted_units_share_capacity_and_follow_evolution() {
        use Element::*;
        let mut spec = expansion_spec(vec![]);
        spec.card_defs[4].energy_provision = EnergyProvision::TraitRestrictedDual {
            trait_mask: 1 << 27,
            elem_a: Darkness,
            elem_b: Psychic,
        };
        let mut st = ready_main_state(&spec, 3);
        let bench = move_def_deck_to_bench(&mut st, &spec, Seat::P0, CardDefId(1));
        move_def_deck_to_hand(&mut st, &spec, Seat::P0, CardDefId(4));
        let attach = |slot| Action::AttachEnergy {
            def_id: CardDefId(4),
            slot,
        };
        assert!(st.legal_actions(&spec).contains(&attach(0)));
        assert!(!st.legal_actions(&spec).contains(&attach(bench as u8)));
        st.apply_action(&spec, attach(0)).unwrap();
        attach_from_deck(&mut st, &spec, Seat::P0, 2, 0);
        let pool = st.attached_energy_pool(&spec, 0);
        for cost in [
            EnergyCost::triple(Darkness, 1, Psychic, 1, Fire, 1, 0),
            EnergyCost::triple(Psychic, 1, Psychic, 1, Fire, 1, 0),
        ] {
            assert!(cost.is_satisfied_by_pool(&pool));
        }
        for cost in [
            EnergyCost::triple(Psychic, 1, Darkness, 1, Darkness, 1, 0),
            EnergyCost::single(Water, 1, 0),
        ] {
            assert!(!cost.is_satisfied_by_pool(&pool));
        }
        assert_eq!(st.energy_units_matching(&spec, 0, &[Psychic, Darkness]), 2);
        let energy = st
            .find_attached_energy_by_def(&spec, 0, CardDefId(4))
            .unwrap();
        assert!(st.energy_provides_element(&spec, 0, energy, Psychic));
        assert!(!st.energy_provides_element(&spec, 0, energy, Fire));
        move_def_deck_to_hand(&mut st, &spec, Seat::P0, CardDefId(6));
        st.apply_action(
            &spec,
            Action::Evolve {
                def_id: CardDefId(6),
                slot: 0,
            },
        )
        .unwrap();
        assert_eq!(st.cards[energy.0 as usize].zone, Zone::Discard as u8);
        assert_eq!(st.attached_energy_units(&spec, 0), 1);
        verify_public(&st, &spec);
    }

    #[test]
    fn restricted_attachment_picks_only_accepted_card_host_pairs() {
        let mut spec = expansion_spec(vec![Instr::PickFromZone {
            zone_owner: RelSeat::Actor,
            src: PickZone::Deck,
            filter: CardFilter::AnyEnergy,
            min: 1,
            max: 1,
            distinct_elements: false,
            dest: PickDest::AttachToChosenActorSlots,
            reveal_public: false,
        }]);
        spec.card_defs[4].energy_provision = EnergyProvision::TraitRestrictedDual {
            trait_mask: 1 << 27,
            elem_a: Element::Darkness,
            elem_b: Element::Psychic,
        };
        let mut st = ready_main_state(&spec, 3);
        let bench = move_def_deck_to_bench(&mut st, &spec, Seat::P0, CardDefId(1));
        run_main_program(&mut st, &spec);
        st.apply_action(
            &spec,
            Action::ChooseCardDef {
                def_id: CardDefId(4),
            },
        )
        .unwrap();
        assert!(
            st.legal_actions(&spec)
                .contains(&Action::ChooseSlot { slot: 0 })
        );
        assert!(
            !st.legal_actions(&spec)
                .contains(&Action::ChooseSlot { slot: bench as u8 })
        );
        verify_public(&st, &spec);
        st.apply_action(&spec, Action::ChooseSlot { slot: 0 })
            .unwrap();
        verify_public(&st, &spec);
        spec.programs[0].instrs[0] = Instr::MoveAttachedEnergy { basic_only: false };
        let mut incompatible = st.snapshot();
        run_main_program(&mut incompatible, &spec);
        selection_step(&mut incompatible, &spec, Action::ChooseSlot { slot: 0 });
        selection_step(&mut incompatible, &spec, Action::ChooseCardDef { def_id: CardDefId(4) });
        selection_step(&mut incompatible, &spec, Action::ChooseSlot { slot: bench as u8 });
        assert!(!incompatible.slot_has_attached_energy(&spec, bench, true));
        assert_eq!(incompatible.piles[discard_pile(Seat::P0)].len, 1);
        verify_public(&incompatible, &spec);
        spec.card_defs[1].trait_mask = 1 << 27;
        run_main_program(&mut st, &spec);
        st.apply_action(&spec, Action::ChooseSlot { slot: 0 })
            .unwrap();
        st.apply_action(
            &spec,
            Action::ChooseCardDef {
                def_id: CardDefId(4),
            },
        )
        .unwrap();
        st.apply_action(&spec, Action::ChooseSlot { slot: bench as u8 })
            .unwrap();
        assert!(st.slot_has_attached_energy(&spec, bench, true));
        verify_public(&st, &spec);
    }

    #[test]
    fn printed_provision_requires_an_attached_host() {
        use Element::*;
        let mut spec = expansion_spec(vec![]);
        let mut st = ready_main_state(&spec, 3);
        attach_from_deck(&mut st, &spec, Seat::P0, 4, 0);
        let card = st.find_attached_energy_by_def(&spec, 0, CardDefId(4)).unwrap();
        for (provision, element) in [
            (EnergyProvision::TraitRestrictedDual { trait_mask: 1 << 27, elem_a: Psychic, elem_b: Darkness }, Psychic),
            (EnergyProvision::BasicHostAnyElement, Colorless),
            (EnergyProvision::ElementConditionShield(Water), Water),
            (EnergyProvision::ElementFreeRetreat(Darkness), Darkness),
            (EnergyProvision::ElementBenchDamageShield(Metal), Metal),
            (EnergyProvision::ElementActiveDamageBonus { element: Lightning, amount: 20 }, Lightning),
            (EnergyProvision::ReturnAfterHostAttackDiscard, Colorless),
        ] {
            spec.card_defs[4].energy_provision = provision;
            let filter = CardFilter::EnergyProviding(element);
            assert!(!spec.card_defs[4].matches_filter(filter));
            assert!(!spec.card_defs[4].matches_filter(CardFilter::EnergyProviding(Colorless)));
            assert!(spec.card_defs[4].matches_filter(CardFilter::SpecialEnergy));
            assert!(st.host_energy_matches_filter(&spec, 0, card, filter));
            verify_public(&st, &spec);
        }
    }

    #[test]
    fn multi_unit_payments_allow_one_unit_from_each_selected_card() {
        let choose = |id| Action::ChooseCardDef { def_id: CardDefId(id) };
        for moving in [false, true] {
            for target in [2, 8] {
                let mut spec = expansion_spec(vec![if moving {
                    Instr::MoveHostEnergyUnitsToChosenBench { units: target }
                } else {
                    Instr::DiscardHostEnergyByUnits {
                        min_units: target,
                        element: None,
                        to_deck: false,
                    }
                }]);
                spec.card_defs[4].energy_provision = EnergyProvision::AnyElement(3);
                spec.card_defs[2].energy_amount = 2;
                let mut st = ready_main_state(&spec, 3);
                let bench = move_def_deck_to_bench(&mut st, &spec, Seat::P0, CardDefId(1));
                for id in [2, 4, 2] {
                    attach_from_deck(&mut st, &spec, Seat::P0, id, 0);
                }
                run_main_program(&mut st, &spec);
                if moving {
                    selection_step(&mut st, &spec, Action::ChooseSlot { slot: bench as u8 });
                }
                selection_step(&mut st, &spec, choose(4));
                assert_eq!(st.prompt_remaining_energy_cards(&spec), Some(target - 1));
                if target == 2 {
                    assert_eq!(st.prompt_remaining_energy_units(&spec), Some(0));
                    let mut stop = st.snapshot();
                    selection_step(&mut stop, &spec, Action::Done);
                    assert_eq!(stop.attached_energy_units(&spec, 0), 4);
                } else {
                    assert!(!st.legal_actions(&spec).contains(&Action::Done));
                }
                selection_step(&mut st, &spec, choose(2));
                if target == 8 {
                    selection_step(&mut st, &spec, choose(2));
                }
                assert_eq!(st.phase(), Phase::Main);
                assert_eq!(st.attached_energy_units(&spec, 0), if target == 2 { 2 } else { 0 });
                verify_public(&st, &spec);
            }
        }
    }

    #[test]
    fn matching_energy_modifiers_and_host_recoil() {
        let mut spec = expansion_spec(vec![Instr::SelfAttackDamage { damage: 40 }]);
        let mut st = ready_main_state(&spec, 3);
        spec.card_defs[0].passive = PassiveEffect::ZeroRetreatIfNoEnergy;
        assert_eq!(st.effective_retreat_cost(&spec, 0), 0);
        spec.card_defs[4].energy_provision = EnergyProvision::ElementConditionShield(Element::Fire);
        let energy = take_from_deck(&mut st, &spec, Seat::P0, 4);
        st.apply_special_condition(&spec, 0, COND_POISONED);
        st.attach_energy_from_zone(&spec, 0, energy, PickZone::Deck);
        assert_eq!(st.board[0].special_conditions, 0);
        st.apply_special_condition(&spec, 0, COND_BURNED);
        assert_eq!(st.board[0].special_conditions, 0);
        assert_eq!(st.effective_retreat_cost(&spec, 0), 1);
        spec.card_defs[4].energy_provision = EnergyProvision::ElementFreeRetreat(Element::Fire);
        assert_eq!(st.effective_retreat_cost(&spec, 0), 0);
        spec.card_defs[4].energy_provision = EnergyProvision::BasicHostAnyElement;
        assert!(st.energy_provides_element(&spec, 0, energy, Element::Water));
        spec.card_defs[0].stage = Some(Stage::Stage1);
        assert!(!st.energy_provides_element(&spec, 0, energy, Element::Water));
        spec.card_defs[4].energy_provision = EnergyProvision::ElementActiveDamageBonus {
            element: Element::Fire,
            amount: 20,
        };
        st.apply_active_attack_damage(&spec, Seat::P0, 10);
        assert_eq!(st.board[9].damage, 30);
        spec.card_defs[5].passive = PassiveEffect::DamageReductionFromAttacks { amount: 30 };
        attach_from_deck(&mut st, &spec, Seat::P0, 5, 0);
        run_main_program(&mut st, &spec);
        assert_eq!(st.board[0].damage, 10);
        st.deal_attack_damage(&spec, Seat::P1, 0, 50, false);
        assert_eq!(st.board[0].damage, 30);
        verify_public(&st, &spec);
    }

    #[test]
    fn attack_boosts_stack_only_from_distinct_permitted_sources() {
        let mut spec = expansion_spec(vec![]);
        let mut st = ready_main_state(&spec, 3);
        let attacker_trait = spec.card_defs[0].trait_mask;
        let bonus = |both_players, non_stacking| PassiveEffect::DamageBoostForBoardFilter {
            filter: BoardFilter::HasTrait(attacker_trait),
            amount: 20,
            both_players,
            non_stacking,
        };
        for _ in 0..2 {
            move_def_deck_to_bench(&mut st, &spec, Seat::P0, CardDefId(1));
        }
        let stadium = take_from_deck(&mut st, &spec, Seat::P1, 3);
        st.play_stadium(&spec, Seat::P1, stadium);
        spec.card_defs[1].passive = bonus(false, true);
        spec.card_defs[3].passive = bonus(false, false);
        st.apply_active_attack_damage(&spec, Seat::P0, 10);
        assert_eq!(st.board[9].damage, 30);
        // A distinct provider with the same numbers supplies its own bonus.
        spec.card_defs[0].passive = bonus(false, true);
        st.board[9].damage = 0;
        st.apply_active_attack_damage(&spec, Seat::P0, 10);
        assert_eq!(st.board[9].damage, 50);
        spec.card_defs[0].passive = PassiveEffect::None;
        st.board[9].damage = 30;
        spec.card_defs[3].passive = bonus(true, false);
        spec.card_defs[1].passive = bonus(false, false);
        spec.card_defs[5].passive = PassiveEffect::HostDamageBoostVsFilter {
            defender: BoardFilter::Basic,
            require_non_rule_box: true,
            amount: 10,
        };
        attach_from_deck(&mut st, &spec, Seat::P0, 5, 0);
        st.apply_active_attack_damage(&spec, Seat::P0, 10);
        assert_eq!(st.board[9].damage, 110);
        spec.card_defs[0].has_rule_box = true;
        st.apply_active_attack_damage(&spec, Seat::P0, 10);
        assert_eq!(st.board[9].damage, 180);
        verify_public(&st, &spec);
    }

    #[test]
    fn board_shields_and_checkup_scope() {
        let mut spec = expansion_spec(vec![]);
        let mut st = ready_main_state(&spec, 3);
        let bench = move_def_deck_to_bench(&mut st, &spec, Seat::P1, CardDefId(1));
        let own = move_def_deck_to_bench(&mut st, &spec, Seat::P0, CardDefId(1));
        spec.card_defs[1].passive = PassiveEffect::PreventBenchDamageAndEffectsAll;
        assert!(st.attack_effect_shield(&spec, bench));
        assert!(!st.attack_effect_shield(&spec, 9));
        st.deal_attack_damage(&spec, Seat::P0, bench, 50, false);
        assert_eq!(st.board[bench].damage, 0);
        spec.card_defs[1].passive = PassiveEffect::PreventOppAttackEffectsForBoardFilter {
            filter: BoardFilter::HasSpecies(11),
        };
        assert!(st.attack_effect_shield(&spec, 9));
        assert!(!st.attack_effect_shield(&spec, bench));
        attach_from_deck(&mut st, &spec, Seat::P1, 4, bench);
        spec.card_defs[4].energy_provision =
            EnergyProvision::ElementBenchDamageShield(Element::Water);
        st.deal_attack_damage(&spec, Seat::P0, bench, 50, false);
        assert_eq!(st.board[bench].damage, 0);
        spec.card_defs[0].passive = PassiveEffect::ExtraPoisonCheckupWhileActive { counters: 5 };
        spec.card_defs[1].passive = PassiveEffect::CheckupPlaceCountersOnAbilities { counters: 1 };
        st.apply_special_condition(&spec, 9, COND_POISONED);
        st.apply_action(&spec, Action::EndTurn).unwrap();
        assert_eq!(st.board[9].damage, 80);
        assert_eq!(st.board[0].damage, 20);
        assert_eq!(st.board[bench].damage + st.board[own].damage, 0);
        verify_public(&st, &spec);
    }

    #[test]
    fn tool_modifiers_obey_trait_and_prize_conditions() {
        let mut spec = expansion_spec(vec![]);
        let mut st = ready_main_state(&spec, 3);
        attach_from_deck(&mut st, &spec, Seat::P0, 5, 0);
        let mask = spec.card_defs[0].trait_mask;
        let cost = EnergyCost::single(Element::Water, 1, 2);
        spec.card_defs[5].passive = PassiveEffect::MaxHpBonusIfTrait {
            trait_mask: mask,
            amount: 70,
        };
        assert_eq!(st.effective_hp(&spec, 0), 270);
        spec.card_defs[5].passive = PassiveEffect::AttackCostReductionForTrait {
            trait_mask: mask,
            colorless: 4,
        };
        assert_eq!(st.effective_attack_cost(&spec, 0, cost).total, 1);
        spec.card_defs[5].passive = PassiveEffect::HostAttackModifiersForTrait {
            trait_mask: mask,
            colorless: 1,
            damage: 30,
        };
        assert_eq!(st.effective_attack_cost(&spec, 0, cost).total, 2);
        st.apply_active_attack_damage(&spec, Seat::P0, 10);
        assert_eq!(st.board[9].damage, 40);
        spec.card_defs[5].passive = PassiveEffect::AttackCostReductionIfMorePrizes { colorless: 1 };
        assert_eq!(st.effective_attack_cost(&spec, 0, cost).total, 3);
        let prize = st.pop_pile_front(prize_pile(Seat::P1)).unwrap();
        st.push_pile_back(
            hand_pile(Seat::P1),
            prize,
            Zone::Hand,
            reveal_bit_for(Seat::P1),
        );
        assert_eq!(st.effective_attack_cost(&spec, 0, cost).total, 2);
        verify_public(&st, &spec);
    }

    #[test]
    fn ability_locks_gate_attacks_and_trainers_and_inheritance() {
        let mut spec = expansion_spec(vec![]);
        let mut st = ready_main_state(&spec, 3);
        spec.card_defs[0].passive = PassiveEffect::RequireBoardCountToAttack {
            filter: BoardFilter::Basic,
            min: 2,
        };
        let attack = Action::Attack { attack_idx: 0 };
        assert!(!st.legal_actions(&spec).contains(&attack));
        move_def_deck_to_bench(&mut st, &spec, Seat::P0, CardDefId(1));
        assert!(st.legal_actions(&spec).contains(&attack));
        spec.card_defs[1].passive = PassiveEffect::CanUsePreEvolutionAttacks;
        let evo = take_from_deck(&mut st, &spec, Seat::P0, 6);
        st.evolve_slot(&spec, 0, evo);
        let inherited = Action::Attack { attack_idx: 2 };
        assert!(st.legal_actions(&spec).contains(&inherited));
        spec.card_defs[3].passive = PassiveEffect::LockAbilitiesByFilter {
            filter: BoardFilter::HasSpecies(12),
        };
        let stadium = take_from_deck(&mut st, &spec, Seat::P0, 3);
        st.play_stadium(&spec, Seat::P0, stadium);
        assert!(!st.legal_actions(&spec).contains(&inherited));
        move_def_deck_to_hand(&mut st, &spec, Seat::P0, CardDefId(5));
        let tool = Action::AttachTool {
            def_id: CardDefId(5),
            slot: 0,
        };
        spec.card_defs[0].passive = PassiveEffect::LockOppItemsAndToolsWhileActive;
        assert!(!st.legal_actions(&spec).contains(&tool));
        spec.card_defs[0].passive = PassiveEffect::None;
        spec.card_defs[3].passive = PassiveEffect::None;
        assert!(st.legal_actions(&spec).contains(&tool));
        st.apply_action(&spec, inherited).unwrap();
        assert_eq!(st.board[9].damage, 20);
        verify_public(&st, &spec);
    }

    #[test]
    fn discarded_energy_returns_to_attacker_after_switch() {
        let mut spec = expansion_spec(vec![
            Instr::MoveHostEnergy {
                min: 1,
                max: 1,
                filter: CardFilter::AnyEnergy,
                to_hand: false,
                to_deck: false,
            },
            Instr::SwitchActive {
                seat: RelSeat::Actor,
            },
        ]);
        spec.card_defs[4].energy_provision = EnergyProvision::ReturnAfterHostAttackDiscard;
        spec.card_defs[0].attacks[0].as_mut().unwrap().program = Some(ProgramId(0));
        let mut st = ready_main_state(&spec, 3);
        let bench = move_def_deck_to_bench(&mut st, &spec, Seat::P0, CardDefId(1));
        attach_from_deck(&mut st, &spec, Seat::P0, 4, 0);
        st.apply_action(&spec, Action::Attack { attack_idx: 0 })
            .unwrap();
        if st.legal_actions(&spec).contains(&Action::ChooseCardDef {
            def_id: CardDefId(4),
        }) {
            st.apply_action(
                &spec,
                Action::ChooseCardDef {
                    def_id: CardDefId(4),
                },
            )
            .unwrap();
        }
        assert_eq!(st.piles[discard_pile(Seat::P0)].len, 1);
        st.apply_action(&spec, Action::ChooseSlot { slot: bench as u8 })
            .unwrap();
        assert!(st.slot_has_attached_energy(&spec, bench, true));
        assert!(!st.slot_has_attached_energy(&spec, 0, true));
        verify_public(&st, &spec);
    }
}
