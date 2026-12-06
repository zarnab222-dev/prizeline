//! Independently authored Standard printings for the Psychic techs shard.

use crate::{
    CardProvenance, CardVerificationStatus, PrintingAlias, StandardCardEntry,
    author::{CardDraft, ability, attack, cost_c, cost_p, plain_attack},
    card_ref,
    traits::{TRAIT_ANCIENT, TRAIT_LILLIE},
};
use prizeline_core::{
    BoardFilter, Condition, Element, EnergyCost, PassiveEffect,
    RelSeat::{Actor, Opponent},
};
use prizeline_dsl::{
    BuildError, CardSupertype, CreatureStage, EffectCategory as Effect, ElementType,
    ProgramBuilder, TrainerKind,
};

const fn verified(source: &'static str, note: &'static str) -> CardProvenance {
    CardProvenance {
        status: CardVerificationStatus::Verified,
        ..card_ref(source, note)
    }
}

const fn entry(
    name: &'static str,
    set: &'static str,
    number: &'static str,
    basic_hp: Option<u16>,
    trait_mask: u32,
    categories: &'static [Effect],
    provenance: CardProvenance,
) -> StandardCardEntry {
    let (supertype, stage, element, hp, trainer_kind) = match basic_hp {
        Some(hp) => (
            CardSupertype::Creature,
            Some(CreatureStage::Basic),
            Some(ElementType::Psychic),
            hp,
            None,
        ),
        None => (
            CardSupertype::Trainer,
            None,
            None,
            0,
            Some(TrainerKind::Tool),
        ),
    };
    StandardCardEntry {
        canonical_name: name,
        canonical_set: set,
        canonical_number: number,
        supertype,
        stage,
        trainer_kind,
        element,
        hp,
        energy_kind: None,
        has_rule_box: false,
        prize_value: 1,
        is_ace_spec: false,
        is_tera: false,
        trait_mask,
        categories,
        provenance,
    }
}

macro_rules! printing {
    ($name:literal, $set:literal, $num:literal, $creature:expr, $trait:expr, $categories:expr, $note:literal) => {
        entry(
            $name,
            $set,
            $num,
            $creature,
            $trait,
            $categories,
            verified(
                concat!("https://limitlesstcg.com/cards/", $set, "/", $num),
                $note,
            ),
        )
    };
}

pub const ENTRIES: &[StandardCardEntry] = &[
    printing!(
        "Lillie's Pearl",
        "JTG",
        "151",
        None,
        0,
        &[Effect::ContinuousStatModifier],
        "Reduce the opponent's Prize award by one when their attack damage KOs the attached creature and it bears Lillie's affiliation."
    ),
    printing!(
        "Flutter Mane",
        "TEF",
        "78",
        Some(90),
        TRAIT_ANCIENT,
        &[
            Effect::PlayRestrictionLock,
            Effect::ActiveAttackDamage,
            Effect::PlaceDamageCounters
        ],
        "In the Active Spot, this Ancient creature suppresses the opposing Active's other abilities and leaves Midnight Fluttering in effect. Its attack deals 90 and distributes two counters among opposing Bench slots."
    ),
    printing!(
        "Abra",
        "TWM",
        "80",
        Some(40),
        0,
        &[Effect::SelfBounceOrShuffle, Effect::ActiveAttackDamage],
        "Its controller may use the ability from the Active Spot during their turn to shuffle the creature and its attachments into their deck. Its attack deals 10."
    ),
    printing!(
        "Enamorus",
        "TWM",
        "93",
        Some(120),
        0,
        &[Effect::ActiveAttackDamage],
        "The first attack deals 30. The second deals 200 if a type is present on both boards, including either Bench, and 80 otherwise."
    ),
    printing!(
        "Gravity Gemstone",
        "SCR",
        "137",
        None,
        0,
        &[Effect::ContinuousStatModifier],
        "An attachment on either Active raises each Active's Retreat Cost by one Colorless Energy."
    ),
];

pub const PRINTING_ALIASES: &[PrintingAlias] = &[];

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

pub fn author_card(entry: &StandardCardEntry) -> Option<Result<CardDraft, BuildError>> {
    use Element::{Darkness, Fighting, Metal, Psychic};

    let build = || -> Result<Option<CardDraft>, BuildError> {
        let draft = match (entry.canonical_set, entry.canonical_number) {
            ("JTG", "151") => CardDraft {
                passive: PassiveEffect::ReducePrizeTakenByOneForTrait {
                    trait_mask: TRAIT_LILLIE,
                },
                ..CardDraft::default()
            },
            ("TEF", "78") => CardDraft {
                weakness: Some(Metal),
                retreat: 1,
                passive: PassiveEffect::LockAbilitiesWhileActive {
                    filter: BoardFilter::Any,
                    opp_active_only: true,
                },
                attacks: vec![attack(cost_c(3), 90, |b| {
                    b.deal_active_damage(90).distribute_bench_counters(2);
                })?],
                ..CardDraft::default()
            },
            ("TWM", "80") => CardDraft {
                weakness: Some(Darkness),
                resistance: Some(Fighting),
                retreat: 1,
                ability: Some(ability(None, false, |b| {
                    b.precondition(Condition::HostIsActive)
                        .bounce_or_shuffle_host(true)
                        .shuffle_deck(Actor);
                })?),
                attacks: vec![plain_attack(cost_p(), 10)?],
                ..CardDraft::default()
            },
            ("TWM", "93") => CardDraft {
                weakness: Some(Metal),
                retreat: 1,
                attacks: vec![
                    plain_attack(cost_c(1), 30)?,
                    attack(EnergyCost::single(Psychic, 1, 2), 80, shared_type_attack)?,
                ],
                ..CardDraft::default()
            },
            ("SCR", "137") => CardDraft {
                passive: PassiveEffect::RetreatCostIncreaseWhileActive {
                    amount: 1,
                    both_actives: true,
                },
                ..CardDraft::default()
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
    use crate::{
        DecklistError, PrintingId, compile_standard_card_pool, parse_and_validate_standard_deck,
        resolve_printing,
        worlds_2026::{CompiledCardPool, card_def_id, resolved_deck_def_ids},
    };
    use prizeline_core::{
        AbilityDef, Action, CardDefId, FormatConfig, MatchOutcome, MatchSpec, MatchState, Phase,
        PlayerView, ProgramId, RngDomain, Seat, SimpleEffect, Stage, Supertype, active_slot,
        deterministic_shuffle,
    };
    use prizeline_dsl::verify_ruling_ref;

    const P0_ACTIVE: u8 = active_slot(Seat::P0) as u8;
    const P0_BENCH: u8 = P0_ACTIVE + 1;
    const P1_ACTIVE: u8 = active_slot(Seat::P1) as u8;
    const P1_BENCH: u8 = P1_ACTIVE + 1;

    fn id(set: &str, number: &str) -> CardDefId {
        CardDefId(resolve_printing(&PrintingId::new(set, number)).unwrap() as u16)
    }

    fn named(name: &str) -> CardDefId {
        card_def_id(name).unwrap()
    }

    #[test]
    fn verified_cards_have_printed_stats_and_enter_a_standard_deck() {
        let input = ENTRIES
            .iter()
            .map(|e| {
                format!(
                    "1 {} {} {}\n",
                    e.canonical_name, e.canonical_set, e.canonical_number
                )
            })
            .collect::<String>()
            + "55 Psychic Energy MEE 13\n";
        let deck = resolved_deck_def_ids(&parse_and_validate_standard_deck(&input).unwrap());
        let pool = compile_standard_card_pool().unwrap();
        let spec = MatchSpec::with_programs(
            FormatConfig::STANDARD_2026_02,
            pool.card_defs,
            pool.programs,
            &deck,
            &deck,
        )
        .unwrap();
        for entry in ENTRIES {
            let def_id = id(entry.canonical_set, entry.canonical_number);
            assert!(deck.contains(&def_id));
            assert_eq!(entry.provenance.status, CardVerificationStatus::Verified);
            verify_ruling_ref(&entry.provenance.ruling).unwrap();
            assert_eq!(
                entry.provenance.ruling.source,
                format!(
                    "https://limitlesstcg.com/cards/{}/{}",
                    entry.canonical_set, entry.canonical_number
                )
            );
            assert!(!pool.card_text[usize::from(def_id.0)].trim().is_empty());
        }
        let abra = id("TWM", "80");
        let flutter = id("TEF", "78");
        for (def_id, hp, weakness, resistance, attacks) in [
            (
                flutter,
                90,
                Element::Metal,
                None,
                [Some((cost_c(3), 90)), None],
            ),
            (
                abra,
                40,
                Element::Darkness,
                Some(Element::Fighting),
                [Some((cost_p(), 10)), None],
            ),
            (
                id("TWM", "93"),
                120,
                Element::Metal,
                None,
                [
                    Some((cost_c(1), 30)),
                    Some((EnergyCost::single(Element::Psychic, 1, 2), 80)),
                ],
            ),
        ] {
            let def = spec.def(def_id);
            assert_eq!(def.supertype, Supertype::Creature);
            assert_eq!(def.stage, Some(Stage::Basic));
            assert_eq!(def.hp, hp);
            assert_eq!(def.element, Element::Psychic);
            assert_eq!(def.weakness, Some(weakness));
            assert_eq!(def.resistance, resistance);
            assert_eq!(def.retreat_cost, 1);
            assert_eq!(def.prize_value, 1);
            assert!(!def.has_rule_box);
            assert_eq!(
                def.attacks.map(|a| a.map(|a| (a.cost, a.base_damage))),
                attacks
            );
        }
        assert_eq!(spec.def(flutter).trait_mask, TRAIT_ANCIENT);
        let ability = spec.def(abra).ability.unwrap();
        assert_eq!(ability.named_group_bit, None);
        assert!(!ability.is_self_ko);
        for (def_id, passive) in [
            (
                id("JTG", "151"),
                PassiveEffect::ReducePrizeTakenByOneForTrait {
                    trait_mask: TRAIT_LILLIE,
                },
            ),
            (
                id("SCR", "137"),
                PassiveEffect::RetreatCostIncreaseWhileActive {
                    amount: 1,
                    both_actives: true,
                },
            ),
        ] {
            let def = spec.def(def_id);
            assert_eq!(def.supertype, Supertype::Trainer);
            assert_eq!(def.trainer_kind, Some(prizeline_core::TrainerKind::Tool));
            assert_eq!(def.passive, passive);
        }
        assert_ne!(abra, id("MEG", "54"));
        assert_eq!(
            spec.def(abra).species_id,
            spec.def(id("MEG", "54")).species_id
        );
        assert!(matches!(
            parse_and_validate_standard_deck(
                "2 Abra TWM 80\n3 Abra MEG 54\n55 Psychic Energy MEE 13\n"
            ),
            Err(DecklistError::TooManyCopies { count: 5, .. })
        ));
    }

    struct Game {
        spec: MatchSpec,
        state: MatchState,
    }

    impl Game {
        fn new(hands: [&[CardDefId]; 2]) -> Self {
            Self::with_pool(hands, compile_standard_card_pool().unwrap())
        }

        // Invert the actual setup shuffle to deal the selected opening cards.
        fn with_pool(hands: [&[CardDefId]; 2], pool: CompiledCardPool) -> Self {
            let energy = named("Psychic Energy");
            let mut counter = 0;
            let decks = hands.map(|hand| {
                assert!((1..=7).contains(&hand.len()));
                let mut order: [usize; 60] = std::array::from_fn(|i| i);
                deterministic_shuffle(&mut order, 17, 0, RngDomain::SetupShuffle, &mut counter);
                let mut deck = [energy; 60];
                for (index, &card) in order.into_iter().zip(hand) {
                    deck[index] = card;
                }
                deck
            });
            let spec = MatchSpec::with_programs(
                FormatConfig::STANDARD_2026_02,
                pool.card_defs,
                pool.programs,
                &decks[0],
                &decks[1],
            )
            .unwrap();
            let state = MatchState::new_initial(&spec, 17, 0, Seat::P0);
            let mut game = Self { state, spec };
            game.state.advance(&game.spec);
            game.shuffle();
            assert_eq!(game.state.mulligan_counts(), [0, 0]);
            for hand in hands {
                game.act(Action::SetupPlaceActive { def_id: hand[0] });
                game.act(Action::Done);
            }
            game
        }

        fn view(&self) -> PlayerView {
            self.state.player_view(&self.spec, Seat::P0)
        }

        fn legal(&self, action: Action) -> bool {
            self.state.legal_actions(&self.spec).contains(&action)
        }

        fn act(&mut self, action: Action) {
            self.state
                .apply_action(&self.spec, action)
                .unwrap_or_else(|err| panic!("{action:?} on turn {}: {err:?}", self.state.turn()));
            self.state.verify_invariants().unwrap();
        }

        fn shuffle(&mut self) {
            assert_eq!(self.state.phase(), Phase::AwaitChance);
            self.state.apply_chance(&self.spec, 0).unwrap();
            self.state.verify_invariants().unwrap();
        }

        fn bench(&mut self, def_id: CardDefId) {
            self.act(Action::PlayBasicToBench { def_id });
        }

        fn energy(&mut self, slot: u8) {
            self.act(Action::AttachEnergy {
                def_id: named("Psychic Energy"),
                slot,
            });
        }

        fn hit(&mut self, attack_idx: u8) {
            self.act(Action::Attack { attack_idx });
        }

        fn slot(&mut self, slot: u8) {
            self.act(Action::ChooseSlot { slot });
        }

        fn damage(&self, slot: u8) -> u16 {
            self.view().board[usize::from(slot)]
                .as_ref()
                .unwrap()
                .damage
        }
    }

    #[test]
    fn damp_blocks_the_counter_then_self_ko_sequence_on_a_synthetic_host() {
        let host = named("Dhelmise");
        let pivot = id("TWM", "80");
        let target = named("Fezandipiti ex");
        let psyduck = id("ASC", "39");
        for (counters, damp) in [(5, false), (5, true), (13, false), (13, true)] {
            let mut pool = compile_standard_card_pool().unwrap();
            let program = ProgramId(u16::try_from(pool.programs.len()).unwrap());
            pool.programs.push(
                crate::author::prog(|b| {
                    b.place_counters_on_chosen_opp_slot(counters).self_ko_host();
                })
                .unwrap(),
            );
            pool.card_defs[usize::from(host.0)].ability = Some(AbilityDef {
                program: Some(program),
                is_self_ko: true,
                ..AbilityDef::new(SimpleEffect::Draw { count: 0 })
            });
            let mut game = Game::with_pool([&[pivot, host], &[target, psyduck]], pool);
            game.bench(host);
            game.act(Action::EndTurn);
            if damp {
                game.bench(psyduck);
            }
            game.act(Action::EndTurn);
            let action = Action::UseAbility { slot: P0_BENCH };
            assert_eq!(game.legal(action), !damp);
            if !damp {
                game.act(action);
                game.slot(P1_ACTIVE);
                assert_eq!(game.damage(P1_ACTIVE), 10 * u16::from(counters));
                assert!(game.view().own_discard.contains(&host));
                assert_eq!(game.view().opp_prizes_len, 5);
            }
        }
    }

    #[test]
    fn teleporter_only_works_from_active_and_shuffles_attachments_without_a_prize() {
        let abra = id("TWM", "80");
        let gem = id("SCR", "137");
        let mut game = Game::new([&[abra, abra, gem], &[named("Dhelmise")]]);
        game.bench(abra);
        game.energy(P0_ACTIVE);
        game.act(Action::AttachTool {
            def_id: gem,
            slot: P0_ACTIVE,
        });
        assert!(!game.legal(Action::UseAbility { slot: P0_BENCH }));
        let before = game.view().own_deck_len;
        game.act(Action::UseAbility { slot: P0_ACTIVE });
        game.shuffle();
        game.slot(P0_BENCH);
        let after = game.view();
        assert_eq!(after.own_deck_len, before + 3);
        let active = after.board[usize::from(P0_ACTIVE)].as_ref().unwrap();
        assert!(active.attached_energy.is_empty() && active.attached_tools.is_empty());
        assert_eq!(after.opp_prizes_len, 6);
        assert!(game.legal(Action::UseAbility { slot: P0_ACTIVE }));
        game.act(Action::UseAbility { slot: P0_ACTIVE });
        game.shuffle();
        assert_eq!(game.state.outcome(), Some(MatchOutcome::Winner(Seat::P1)));
    }

    #[test]
    fn midnight_fluttering_leaves_the_opposing_bench_abilities_available() {
        let flutter = id("TEF", "78");
        let abra = id("TWM", "80");
        let dunsparce = named("Dunsparce");
        let dudunsparce = named("Dudunsparce");
        let pivot = named("Dhelmise");
        let mut game = Game::new([&[flutter, pivot], &[abra, dunsparce, dudunsparce]]);
        game.energy(P0_ACTIVE);
        game.bench(pivot);
        game.act(Action::EndTurn);
        game.bench(dunsparce);
        game.act(Action::EndTurn);
        game.act(Action::EndTurn);
        game.act(Action::Evolve {
            def_id: dudunsparce,
            slot: P1_BENCH,
        });
        assert!(!game.legal(Action::UseAbility { slot: P1_ACTIVE }));
        assert!(game.legal(Action::UseAbility { slot: P1_BENCH }));
        game.act(Action::EndTurn);
        game.act(Action::Retreat {
            bench_slot: P0_BENCH,
        });
        game.act(Action::EndTurn);
        assert!(game.legal(Action::UseAbility { slot: P1_ACTIVE }));
    }

    #[test]
    fn hex_hurl_deals_active_damage_and_can_split_its_two_bench_counters() {
        let flutter = id("TEF", "78");
        let bench = named("Dhelmise");
        let mut game = Game::new([&[flutter], &[named("Fezandipiti ex"), bench, bench]]);
        game.energy(P0_ACTIVE);
        game.act(Action::EndTurn);
        game.bench(bench);
        game.bench(bench);
        game.act(Action::EndTurn);
        game.energy(P0_ACTIVE);
        game.act(Action::EndTurn);
        game.act(Action::EndTurn);
        game.energy(P0_ACTIVE);
        game.hit(0);
        assert!(!game.legal(Action::ChooseSlot { slot: P1_ACTIVE }));
        game.slot(P1_BENCH);
        game.slot(P1_BENCH + 1);
        assert_eq!(game.damage(P1_ACTIVE), 90);
        assert_eq!(game.damage(P1_BENCH), 10);
        assert_eq!(game.damage(P1_BENCH + 1), 10);
    }

    #[test]
    fn love_resonance_counts_a_type_shared_only_by_the_two_benches() {
        let enamorus = id("TWM", "93");
        let zekrom = named("N's Zekrom");
        for shared in [false, true] {
            let mut game = Game::new([&[enamorus, zekrom], &[named("Fezandipiti ex"), zekrom]]);
            if shared {
                game.bench(zekrom);
            }
            game.energy(P0_ACTIVE);
            game.act(Action::EndTurn);
            game.bench(zekrom);
            game.act(Action::EndTurn);
            game.energy(P0_ACTIVE);
            game.act(Action::EndTurn);
            game.act(Action::EndTurn);
            game.energy(P0_ACTIVE);
            game.hit(1);
            assert_eq!(game.damage(P1_ACTIVE), if shared { 200 } else { 80 });
        }
    }

    #[test]
    fn pearl_only_reduces_prizes_for_a_matching_host_knocked_out_by_attack_damage() {
        let abra = id("TWM", "80");
        let flutter = id("TEF", "78");
        let fezandipiti = named("Fezandipiti ex");
        let pearl = id("JTG", "151");
        for (matching, attack_damage, prizes_left) in
            [(true, true, 5), (false, true, 4), (true, false, 4)]
        {
            let opposing = if attack_damage {
                [abra, fezandipiti, pearl]
            } else {
                [fezandipiti, abra, pearl]
            };
            // The shard has no supported creature with the affiliation. Use a synthetic host
            // worth two prizes so that the size of the award is directly observable.
            let mut pool = compile_standard_card_pool().unwrap();
            let host = &mut pool.card_defs[usize::from(abra.0)];
            host.prize_value = 2;
            if matching {
                host.trait_mask = TRAIT_LILLIE;
            }
            let mut game = Game::with_pool([&[flutter], &opposing], pool);
            game.energy(P0_ACTIVE);
            game.act(Action::EndTurn);
            game.bench(opposing[1]);
            game.act(Action::AttachTool {
                def_id: pearl,
                slot: if attack_damage { P1_ACTIVE } else { P1_BENCH },
            });
            game.act(Action::EndTurn);
            game.energy(P0_ACTIVE);
            game.act(Action::EndTurn);
            game.act(Action::EndTurn);
            game.energy(P0_ACTIVE);
            game.hit(0);
            game.slot(P1_BENCH);
            game.slot(P1_BENCH);
            if attack_damage {
                game.slot(P1_BENCH);
            } else {
                game.act(Action::EndTurn);
                game.hit(0);
                game.slot(P1_BENCH);
                game.slot(P1_BENCH);
            }
            assert_eq!(game.view().own_prizes_len, prizes_left);
            assert!(game.view().opp_discard.contains(&pearl));
        }
    }

    #[test]
    fn gravity_gemstone_applies_to_both_actives_and_turns_off_on_the_bench() {
        let abra = id("TWM", "80");
        let air_balloon = named("Air Balloon");
        let gem = id("SCR", "137");
        let mut game = Game::new([&[abra, abra, gem], &[abra, abra, air_balloon]]);
        game.bench(abra);
        game.act(Action::AttachTool {
            def_id: gem,
            slot: P0_BENCH,
        });
        let costs = |game: &Game| {
            [P0_ACTIVE, P1_ACTIVE, P0_BENCH, P1_BENCH].map(|slot| {
                game.state
                    .effective_retreat_cost(&game.spec, usize::from(slot))
            })
        };
        assert_eq!(costs(&game), [1, 1, 1, 0]);
        game.energy(P0_ACTIVE);
        game.act(Action::Retreat {
            bench_slot: P0_BENCH,
        });
        assert_eq!(costs(&game), [2, 2, 1, 0]);
        game.act(Action::EndTurn);
        game.bench(abra);
        game.act(Action::AttachTool {
            def_id: air_balloon,
            slot: P1_ACTIVE,
        });
        assert_eq!(costs(&game), [2, 0, 1, 1]);
        game.act(Action::EndTurn);
        game.energy(P0_ACTIVE);
        assert!(!game.legal(Action::Retreat {
            bench_slot: P0_BENCH
        }));
        game.act(Action::EndTurn);
        game.act(Action::EndTurn);
        game.energy(P0_ACTIVE);
        game.act(Action::Retreat {
            bench_slot: P0_BENCH,
        });
        assert_eq!(costs(&game), [1, 0, 1, 1]);
    }
}
