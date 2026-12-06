//! Verified Standard printings for Hop, Iono, and Lightning decks.

use crate::author::{CardDraft, ability, attack, cost_c, pick, plain_attack, trigger};
use crate::traits::{TRAIT_HOP, TRAIT_IONO};
use crate::{CardProvenance, CardVerificationStatus, PrintingAlias, StandardCardEntry};
use prizeline_core::bytecode::HostLockKind;
use prizeline_core::{
    BoardFilter, CardFilter, Condition, Element, EnergyCost, PickDest, PickZone, RelSeat,
    TriggerKind,
};
use prizeline_dsl::{
    BuildError, CardSupertype, CreatureStage, EffectCategory, ElementType, RulingRef,
};

const fn verified(source: &'static str, note: &'static str) -> CardProvenance {
    CardProvenance {
        status: CardVerificationStatus::Verified,
        ruling: RulingRef { source, note },
    }
}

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
        canonical_name: "Hop's Cramorant",
        canonical_set: "JTG",
        canonical_number: "138",
        element: Some(ElementType::Colorless),
        hp: 110,
        trait_mask: TRAIT_HOP,
        categories: &[EffectCategory::ActiveAttackDamage],
        provenance: verified(
            "https://limitlesstcg.com/cards/JTG/138",
            "Fickle Spitting deals 120 damage only when the opponent has three or four prizes left.",
        ),
        ..BASIC
    },
    StandardCardEntry {
        canonical_name: "Hop's Wooloo",
        canonical_set: "JTG",
        canonical_number: "135",
        element: Some(ElementType::Colorless),
        hp: 70,
        trait_mask: TRAIT_HOP,
        categories: &[EffectCategory::ActiveAttackDamage],
        provenance: verified(
            "https://limitlesstcg.com/cards/JTG/135",
            "Smash Kick costs three Colorless and hits the defender for 50.",
        ),
        ..BASIC
    },
    StandardCardEntry {
        canonical_name: "Hop's Dubwool",
        canonical_set: "JTG",
        canonical_number: "136",
        element: Some(ElementType::Colorless),
        hp: 120,
        trait_mask: TRAIT_HOP,
        stage: Some(CreatureStage::Stage1),
        categories: &[
            EffectCategory::ReactiveTrigger,
            EffectCategory::SwitchActive,
            EffectCategory::ActiveAttackDamage,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/JTG/136",
            "Defiant Horn lets the evolving player promote an opposing reserve when evolving from hand. Headbutt hits for 80.",
        ),
        ..BASIC
    },
    StandardCardEntry {
        canonical_name: "Hop's Phantump",
        canonical_set: "ASC",
        canonical_number: "95",
        element: Some(ElementType::Psychic),
        hp: 70,
        trait_mask: TRAIT_HOP,
        categories: &[
            EffectCategory::ActiveAttackDamage,
            EffectCategory::CoinFlipChance,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/ASC/95",
            "Splashing Dodge hits for 10. Heads shields the attacker against opposing attack damage and effects through the next opposing turn.",
        ),
        ..BASIC
    },
    StandardCardEntry {
        canonical_name: "Iono's Wattrel",
        canonical_set: "JTG",
        canonical_number: "54",
        element: Some(ElementType::Lightning),
        hp: 60,
        trait_mask: TRAIT_IONO,
        categories: &[
            EffectCategory::ActiveAttackDamage,
            EffectCategory::CoinFlipChance,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/JTG/54",
            "Quick Attack resolves one damage hit, 30 on heads or 10 on tails.",
        ),
        ..BASIC
    },
    StandardCardEntry {
        canonical_name: "Iono's Kilowattrel",
        canonical_set: "JTG",
        canonical_number: "55",
        element: Some(ElementType::Lightning),
        hp: 120,
        trait_mask: TRAIT_IONO,
        stage: Some(CreatureStage::Stage1),
        categories: &[
            EffectCategory::EnergyRemoval,
            EffectCategory::DrawCards,
            EffectCategory::ActiveAttackDamage,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/JTG/55",
            "Flashing Draw spends one Basic Lightning attached to its user to refill the hand to six. Each copy can use it once per turn. Mach Bolt hits for 70.",
        ),
        ..BASIC
    },
    StandardCardEntry {
        canonical_name: "Tynamo",
        canonical_set: "ASC",
        canonical_number: "59",
        element: Some(ElementType::Lightning),
        hp: 40,
        provenance: verified(
            "https://limitlesstcg.com/cards/ASC/59",
            "Hold Still removes one damage counter from the attacker.",
        ),
        ..BASIC
    },
    StandardCardEntry {
        canonical_name: "Eelektrik",
        canonical_set: "ASC",
        canonical_number: "60",
        element: Some(ElementType::Lightning),
        hp: 90,
        stage: Some(CreatureStage::Stage1),
        categories: &[
            EffectCategory::DiscardRecovery,
            EffectCategory::ActiveAttackDamage,
        ],
        provenance: verified(
            // The official Ascended Heroes Battle Pass deck guide confirms the Basic Energy restriction.
            // https://www.pokemon.com/us/features/pokemon-tcg-live-mega-evolution-ascended-heroes-battle-pass-deck-strategies
            "https://limitlesstcg.com/cards/ASC/60",
            "Dynamotor recovers one discarded Basic Lightning onto a friendly reserve. Each copy can activate once per turn. Electric Ball hits for 50.",
        ),
        ..BASIC
    },
    StandardCardEntry {
        canonical_name: "Electrike",
        canonical_set: "MEG",
        canonical_number: "49",
        element: Some(ElementType::Lightning),
        hp: 70,
        categories: &[EffectCategory::ActiveAttackDamage],
        provenance: verified(
            "https://limitlesstcg.com/cards/MEG/49",
            "Thunder Jolt hits the defender for 30 and deals 10 recoil to its user.",
        ),
        ..BASIC
    },
];

const fn alias(
    set: &'static str,
    number: &'static str,
    canonical_set: &'static str,
    canonical_number: &'static str,
) -> PrintingAlias {
    PrintingAlias {
        set,
        number,
        canonical_set,
        canonical_number,
    }
}

pub const PRINTING_ALIASES: &[PrintingAlias] = &[
    alias("ASC", "177", "JTG", "138"),
    alias("JTG", "170", "JTG", "135"),
    alias("ASC", "71", "JTG", "54"),
    alias("ASC", "231", "JTG", "54"),
    alias("SVP", "182", "JTG", "55"),
    alias("JTG", "163", "JTG", "55"),
    alias("ASC", "72", "JTG", "55"),
    alias("BLK", "30", "ASC", "59"),
    alias("BLK", "113", "ASC", "59"),
    alias("BLK", "31", "ASC", "60"),
    alias("BLK", "114", "ASC", "60"),
];

const BASIC_LIGHTNING: CardFilter = CardFilter::BasicEnergyOfElement(Element::Lightning);

pub fn author_card(entry: &StandardCardEntry) -> Option<Result<CardDraft, BuildError>> {
    use Element::{Darkness, Fighting, Lightning};
    use RelSeat::{Actor, Opponent};

    let build = || -> Result<Option<CardDraft>, BuildError> {
        Ok(Some(match (entry.canonical_set, entry.canonical_number) {
            ("JTG", "138") => CardDraft {
                weakness: Some(Lightning),
                resistance: Some(Fighting),
                retreat: 1,
                attacks: vec![attack(cost_c(1), 120, |b| {
                    let hit = b.declare_label();
                    b.jump_if_to(Condition::OppPrizesEqual(3), hit)
                        .jump_if_to(Condition::OppPrizesEqual(4), hit)
                        .halt()
                        .bind_label(hit)
                        .deal_active_damage(120);
                })?],
                ..CardDraft::default()
            },
            ("JTG", "135") => CardDraft {
                weakness: Some(Fighting),
                retreat: 1,
                attacks: vec![plain_attack(cost_c(3), 50)?],
                ..CardDraft::default()
            },
            ("JTG", "136") => CardDraft {
                weakness: Some(Fighting),
                retreat: 2,
                evolves_from: Some("Hop's Wooloo"),
                trigger: Some(trigger(TriggerKind::OnEvolveFromHand, true, None, |b| {
                    b.precondition(Condition::HasBenchCreature(Opponent))
                        .switch_active(Opponent);
                })?),
                attacks: vec![plain_attack(cost_c(3), 80)?],
                ..CardDraft::default()
            },
            ("ASC", "95") => CardDraft {
                weakness: Some(Darkness),
                resistance: Some(Fighting),
                retreat: 2,
                attacks: vec![attack(cost_c(1), 10, |b| {
                    b.deal_active_damage(10).on_heads(|b| {
                        b.apply_host_lock(HostLockKind::PreventDamageAndEffects, 2);
                    });
                })?],
                ..CardDraft::default()
            },
            ("JTG", "54") => CardDraft {
                weakness: Some(Lightning),
                resistance: Some(Fighting),
                retreat: 1,
                attacks: vec![attack(EnergyCost::single(Lightning, 1, 0), 10, |b| {
                    b.coin_flip(
                        |b| {
                            b.deal_active_damage(30);
                        },
                        |b| {
                            b.deal_active_damage(10);
                        },
                    );
                })?],
                ..CardDraft::default()
            },
            ("JTG", "55") => CardDraft {
                weakness: Some(Lightning),
                resistance: Some(Fighting),
                retreat: 1,
                evolves_from: Some("Iono's Wattrel"),
                ability: Some(ability(None, false, |b| {
                    b.preconditions([
                        Condition::HostAttachedEnergyCardsAtLeast {
                            filter: BASIC_LIGHTNING,
                            min: 1,
                        },
                        Condition::HandSizeBelow(6),
                        Condition::DeckNonEmpty(Actor),
                    ])
                    .move_host_energy(1, 1, BASIC_LIGHTNING, false, false)
                    .draw_until_hand_size(6);
                })?),
                attacks: vec![plain_attack(EnergyCost::single(Lightning, 1, 2), 70)?],
                ..CardDraft::default()
            },
            ("ASC", "59") => CardDraft {
                weakness: Some(Fighting),
                attacks: vec![attack(cost_c(1), 0, |b| {
                    b.heal_active(10);
                })?],
                ..CardDraft::default()
            },
            ("ASC", "60") => CardDraft {
                weakness: Some(Fighting),
                retreat: 2,
                evolves_from: Some("Tynamo"),
                ability: Some(ability(None, false, |b| {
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
                })?),
                attacks: vec![plain_attack(EnergyCost::single(Lightning, 2, 1), 50)?],
                ..CardDraft::default()
            },
            ("MEG", "49") => CardDraft {
                weakness: Some(Fighting),
                retreat: 1,
                attacks: vec![attack(EnergyCost::single(Lightning, 1, 0), 30, |b| {
                    b.deal_active_damage(30).self_attack_damage(10);
                })?],
                ..CardDraft::default()
            },
            _ => return Ok(None),
        }))
    };
    build().transpose()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        PrintingId, compile_standard_card_pool, resolve_printing, worlds_2026::card_def_id,
    };
    use prizeline_core::{
        Action, COND_CONFUSED, CardDefId, FormatConfig, MAX_BOARD_SLOTS, MatchSpec, MatchState,
        Phase, PlayerView, Seat, SettledBoardSlot, SettledMainSnapshot, active_slot,
    };
    use prizeline_dsl::{verify_program, verify_ruling_ref};

    const OPP: usize = active_slot(Seat::P1);
    const ATTACK: Action = Action::Attack { attack_idx: 0 };
    type Card = (CardDefId, i32);
    type Board<'a> = [SettledBoardSlot<'a>; MAX_BOARD_SLOTS];

    fn card(name: &str) -> Card {
        (card_def_id(name).unwrap(), 0)
    }
    fn slot<'a>(name: &str, energy: &'a [Card]) -> SettledBoardSlot<'a> {
        SettledBoardSlot {
            root: Some(card(name)),
            attached_energy: energy,
            turn_entered: 1,
            ..Default::default()
        }
    }
    fn board<'a>(name: &str, energy: &'a [Card]) -> Board<'a> {
        let mut slots = [SettledBoardSlot::default(); MAX_BOARD_SLOTS];
        slots[0] = slot(name, energy);
        slots[OPP] = slot("Mega Kangaskhan ex", &[]);
        slots
    }

    struct Game {
        spec: MatchSpec,
        state: MatchState,
    }

    impl Game {
        fn new(slots: &Board<'_>, hand: &[Card], discard: &[Card], opp_prizes: usize) -> Self {
            let filler = card("Lightning Energy");
            let prizes = [filler; 6];
            // Keep taken prizes in the opponent's hand and pad each deck to 60 total cards.
            let hands = [hand, &prizes[opp_prizes..]];
            let remaining = [&prizes[..], &prizes[..opp_prizes]];
            let discards = [discard, &[]];
            let mut decks = [Vec::new(), Vec::new()];
            let mut piles = [Vec::new(), Vec::new()];
            for (seat, side) in slots.chunks(OPP).enumerate() {
                let in_play = side.iter().flat_map(|s| {
                    s.root
                        .iter()
                        .chain(s.under_evolutions)
                        .chain(s.attached_energy)
                });
                decks[seat].extend(
                    in_play
                        .chain(hands[seat])
                        .chain(remaining[seat])
                        .chain(discards[seat])
                        .map(|c| c.0),
                );
                piles[seat].resize(60 - decks[seat].len(), filler);
                decks[seat].resize(60, filler.0);
            }
            let pool = compile_standard_card_pool().unwrap();
            let spec = MatchSpec::with_programs(
                FormatConfig::STANDARD_2026_02,
                pool.card_defs,
                pool.programs,
                &decks[0],
                &decks[1],
            )
            .unwrap();
            let snapshot = SettledMainSnapshot {
                turn: 3,
                run_seed: 0,
                episode_id: 0,
                first_seat: Seat::P0,
                active_seat: Seat::P0,
                flags: [0; 2],
                ability_group_used: [0; 2],
                bench_limit: [5; 2],
                effects: &[],
                stadium: None,
                stadium_partner: None,
                second_attack_only: false,
                board_slots: slots,
                hand: hands,
                discard: discards,
                prizes: remaining,
                lost: [&[]; 2],
                deck: [&piles[0], &piles[1]],
            };
            let (state, _) = MatchState::from_settled_main_snapshot(&spec, &snapshot).unwrap();
            Self { spec, state }
        }

        fn act(&mut self, action: Action) {
            self.state.apply_action(&self.spec, action).unwrap();
            self.state.verify_invariants().unwrap();
        }
        fn flip(&mut self, heads: bool) {
            assert_eq!(self.state.phase(), Phase::AwaitChance);
            self.state
                .apply_chance(&self.spec, u16::from(heads))
                .unwrap();
            self.state.verify_invariants().unwrap();
        }
        fn view(&self) -> PlayerView {
            self.state.player_view(&self.spec, Seat::P0)
        }
        fn damage(&self, at: usize) -> u16 {
            self.view().board[at].as_ref().unwrap().damage
        }
    }

    #[test]
    fn printings_compile_verify_and_render_with_their_printed_stats() {
        use Element::{Colorless, Darkness, Fighting, Lightning, Psychic};
        let pool = compile_standard_card_pool().unwrap();
        let stats = [
            (
                "Hop's Cramorant",
                110,
                Colorless,
                Lightning,
                Some(Fighting),
                1,
                TRAIT_HOP,
                None,
                cost_c(1),
            ),
            (
                "Hop's Wooloo",
                70,
                Colorless,
                Fighting,
                None,
                1,
                TRAIT_HOP,
                None,
                cost_c(3),
            ),
            (
                "Hop's Dubwool",
                120,
                Colorless,
                Fighting,
                None,
                2,
                TRAIT_HOP,
                Some("Hop's Wooloo"),
                cost_c(3),
            ),
            (
                "Hop's Phantump",
                70,
                Psychic,
                Darkness,
                Some(Fighting),
                2,
                TRAIT_HOP,
                None,
                cost_c(1),
            ),
            (
                "Iono's Wattrel",
                60,
                Lightning,
                Lightning,
                Some(Fighting),
                1,
                TRAIT_IONO,
                None,
                EnergyCost::single(Lightning, 1, 0),
            ),
            (
                "Iono's Kilowattrel",
                120,
                Lightning,
                Lightning,
                Some(Fighting),
                1,
                TRAIT_IONO,
                Some("Iono's Wattrel"),
                EnergyCost::single(Lightning, 1, 2),
            ),
            (
                "Tynamo",
                40,
                Lightning,
                Fighting,
                None,
                0,
                0,
                None,
                cost_c(1),
            ),
            (
                "Eelektrik",
                90,
                Lightning,
                Fighting,
                None,
                2,
                0,
                Some("Tynamo"),
                EnergyCost::single(Lightning, 2, 1),
            ),
            (
                "Electrike",
                70,
                Lightning,
                Fighting,
                None,
                1,
                0,
                None,
                EnergyCost::single(Lightning, 1, 0),
            ),
        ];
        assert_eq!(ENTRIES.len(), stats.len());
        for (entry, (name, hp, element, weakness, resistance, retreat, mask, base, cost)) in
            ENTRIES.iter().zip(stats)
        {
            assert_eq!(entry.canonical_name, name);
            assert_eq!(entry.provenance.status, CardVerificationStatus::Verified);
            let url = format!(
                "https://limitlesstcg.com/cards/{}/{}",
                entry.canonical_set, entry.canonical_number
            );
            assert_eq!(entry.provenance.ruling.source, url);
            verify_ruling_ref(&entry.provenance.ruling).unwrap();
            let idx = resolve_printing(&PrintingId::new(
                entry.canonical_set,
                entry.canonical_number,
            ))
            .unwrap();
            let def = &pool.card_defs[idx];
            assert_eq!(
                (
                    def.hp,
                    def.element,
                    def.weakness,
                    def.resistance,
                    def.retreat_cost,
                    def.trait_mask
                ),
                (hp, element, Some(weakness), resistance, retreat, mask)
            );
            assert_eq!(
                def.evolves_from_species,
                base.map(|n| pool.card_defs[card(n).0.0 as usize].species_id)
            );
            assert_eq!(
                def.stage,
                Some(if base.is_some() {
                    prizeline_core::Stage::Stage1
                } else {
                    prizeline_core::Stage::Basic
                })
            );
            assert_eq!(def.prize_value, 1);
            assert!(!def.has_rule_box);
            let attack = def.attacks[0].unwrap();
            assert_eq!(attack.cost, cost);
            assert!(def.attacks[1].is_none());
            for pid in attack
                .program
                .into_iter()
                .chain(def.ability.and_then(|a| a.program))
                .chain(def.trigger.map(|t| t.program))
            {
                verify_program(&pool.programs[pid.0 as usize]).unwrap();
            }
            let text = &pool.card_text[idx];
            assert!(text.contains(&format!("{hp} HP.")) && text.contains("Attack ["));
            assert_eq!(
                text.contains("Ability (once per turn)"),
                def.ability.is_some()
            );
            assert_eq!(text.contains("(optional)"), def.trigger.is_some());
        }
        for a in PRINTING_ALIASES {
            let canonical =
                resolve_printing(&PrintingId::new(a.canonical_set, a.canonical_number)).unwrap();
            assert_eq!(
                resolve_printing(&PrintingId::new(a.set, a.number)),
                Some(canonical)
            );
        }
    }

    #[test]
    fn cramorant_attack_is_always_declarable_and_hits_only_at_three_or_four_opposing_prizes() {
        let energy = [card("Lightning Energy")];
        for prizes in 1..=6 {
            let mut game = Game::new(&board("Hop's Cramorant", &energy), &[], &[], prizes);
            game.act(ATTACK);
            assert_eq!(
                game.damage(OPP),
                if matches!(prizes, 3 | 4) { 120 } else { 0 }
            );
            assert_eq!(game.state.active_seat(), Seat::P1);
        }
    }

    #[test]
    fn wooloo_attacks_and_dubwool_offers_the_evolving_player_a_bench_choice() {
        let energy = [card("Lightning Energy"); 3];
        let hand = [card("Hop's Dubwool")];
        let mut slots = board("Hop's Wooloo", &energy);
        let evolve = Action::Evolve {
            def_id: hand[0].0,
            slot: 0,
        };
        let mut solo = Game::new(&slots, &hand, &[], 6);
        solo.act(evolve);
        assert_eq!(solo.state.phase(), Phase::Main);
        solo.act(ATTACK);
        assert_eq!(solo.damage(OPP), 80);

        slots[OPP + 1] = slot("Tynamo", &[]);
        slots[OPP + 2] = slot("Electrike", &[]);
        let mut game = Game::new(&slots, &hand, &[], 6);
        game.act(ATTACK);
        assert_eq!(game.damage(OPP), 50);
        for accept in [false, true] {
            let mut game = Game::new(&slots, &hand, &[], 6);
            game.act(evolve);
            game.act(Action::ChooseCount {
                count: u8::from(accept),
            });
            if accept {
                let targets = [
                    Action::ChooseSlot {
                        slot: (OPP + 1) as u8,
                    },
                    Action::ChooseSlot {
                        slot: (OPP + 2) as u8,
                    },
                ];
                assert_eq!(game.view().legal_actions, targets);
                game.act(targets[1]);
            }
            let expected = if accept {
                "Electrike"
            } else {
                "Mega Kangaskhan ex"
            };
            assert_eq!(
                game.view().board[OPP].as_ref().unwrap().root_def,
                Some(card(expected).0)
            );
        }
    }

    #[test]
    fn phantump_coin_shields_damage_and_attack_effects_for_one_opposing_turn() {
        let energy = [card("Psychic Energy"); 2];
        let mut slots = board("Hop's Phantump", &energy[..1]);
        slots[OPP] = slot("Munkidori", &energy);
        for heads in [false, true] {
            let mut game = Game::new(&slots, &[], &[], 6);
            game.act(ATTACK);
            game.flip(heads);
            assert_eq!(game.damage(OPP), 10);
            game.act(ATTACK);
            assert_eq!(game.damage(0), if heads { 0 } else { 60 });
            assert_eq!(
                game.view().board[0].as_ref().unwrap().special_conditions,
                if heads { 0 } else { COND_CONFUSED }
            );
            if heads {
                game.act(Action::EndTurn);
                game.act(ATTACK);
                assert_eq!(game.damage(0), 60);
                assert_eq!(
                    game.view().board[0].as_ref().unwrap().special_conditions,
                    COND_CONFUSED
                );
            }
        }
    }

    #[test]
    fn wattrel_applies_weakness_once_to_the_result_of_quick_attack() {
        let energy = [card("Lightning Energy")];
        let mut slots = board("Iono's Wattrel", &energy);
        slots[OPP] = slot("Hop's Cramorant", &[]);
        for (heads, damage) in [(false, 20), (true, 60)] {
            let mut game = Game::new(&slots, &[], &[], 6);
            game.act(ATTACK);
            game.flip(heads);
            assert_eq!(game.damage(OPP), damage);
        }
    }

    #[test]
    fn flashing_draw_requires_drawable_cards_and_a_basic_lightning_on_the_user() {
        let energy = [card("Lightning Energy"); 3];
        let wrong = [card("Ignition Energy"), card("Fire Energy")];
        let base = [card("Iono's Wattrel")];
        let mut slots = board("Iono's Kilowattrel", &energy);
        slots[0].under_evolutions = &base;
        slots[1] = SettledBoardSlot {
            under_evolutions: &base,
            ..slot("Iono's Kilowattrel", &wrong)
        };
        let use_first = Action::UseAbility { slot: 0 };
        let use_second = Action::UseAbility { slot: 1 };
        let hand = [card("Fire Energy"); 6];
        let mut game = Game::new(&slots, &hand[..2], &[], 6);
        assert!(!game.view().legal_actions.contains(&use_second));
        game.act(use_first);
        let pay = Action::ChooseCardDef {
            def_id: energy[0].0,
        };
        assert_eq!(game.view().legal_actions, [pay]);
        game.act(pay);
        let view = game.view();
        assert_eq!(view.own_hand.len(), 6);
        assert_eq!(view.own_discard, [energy[0].0]);
        assert_eq!(view.board[0].as_ref().unwrap().attached_energy.len(), 2);
        game.act(Action::AttachEnergy {
            def_id: energy[0].0,
            slot: 1,
        });
        let legal = game.view().legal_actions;
        assert!(!legal.contains(&use_first) && legal.contains(&use_second));
        game.act(use_second);
        assert_eq!(game.view().legal_actions, [pay]);
        game.act(pay);
        assert_eq!(game.view().own_hand.len(), 6);
        assert_eq!(
            game.view().board[1].as_ref().unwrap().attached_energy.len(),
            2
        );

        let full = Game::new(&slots, &hand, &[], 6);
        assert!(!full.view().legal_actions.contains(&use_first));
        // Nine in play plus six prizes leaves 45 cards to put in discard.
        let empty = Game::new(&slots, &[], &[card("Fire Energy"); 45], 6);
        assert!(!empty.view().legal_actions.contains(&use_first));
        let mut attack = Game::new(&slots, &[], &[], 6);
        attack.act(ATTACK);
        assert_eq!(attack.damage(OPP), 70);
    }

    #[test]
    fn dynamotor_filters_the_discard_and_attaches_only_to_a_friendly_bench() {
        let energy = [card("Lightning Energy"); 3];
        let base = [card("Tynamo")];
        let mut slots = board("Eelektrik", &energy);
        slots[0].under_evolutions = &base;
        slots[OPP + 1] = slot("Electrike", &[]);
        let discard = [
            card("Fire Energy"),
            card("Ignition Energy"),
            energy[0],
            energy[0],
        ];
        let activate = Action::UseAbility { slot: 0 };
        let no_bench = Game::new(&slots, &[], &discard, 6);
        assert!(!no_bench.view().legal_actions.contains(&activate));
        slots[1] = SettledBoardSlot {
            under_evolutions: &base,
            ..slot("Eelektrik", &[])
        };
        slots[2] = slot("Electrike", &[]);
        let no_lightning = Game::new(&slots, &[], &discard[..2], 6);
        assert!(!no_lightning.view().legal_actions.contains(&activate));
        let mut game = Game::new(&slots, &[], &discard, 6);
        for (user, recipient) in [(0, 2), (1, 1)] {
            game.act(Action::UseAbility { slot: user });
            let pick = Action::ChooseCardDef {
                def_id: energy[0].0,
            };
            assert_eq!(game.view().legal_actions, [pick]);
            game.act(pick);
            let benches = [
                Action::ChooseSlot { slot: 1 },
                Action::ChooseSlot { slot: 2 },
            ];
            assert_eq!(game.view().legal_actions, benches);
            game.act(Action::ChooseSlot { slot: recipient });
            assert_eq!(
                game.view().board[recipient as usize]
                    .as_ref()
                    .unwrap()
                    .attached_energy,
                [energy[0].0]
            );
            assert!(!game.view().legal_actions.contains(&activate));
        }
        assert_eq!(game.view().own_discard.len(), 2);
        game.act(ATTACK);
        assert_eq!(game.damage(OPP), 50);
    }

    #[test]
    fn tynamo_heals_one_counter_from_itself_and_electrike_takes_recoil() {
        let energy = [card("Lightning Energy")];
        let mut slots = board("Tynamo", &energy);
        slots[1] = slot("Electrike", &[]);
        slots[1].damage = 20;
        for (before, after) in [(0, 0), (10, 0), (30, 20)] {
            slots[0].damage = before;
            let mut game = Game::new(&slots, &[], &[], 6);
            game.act(ATTACK);
            assert_eq!(
                (game.damage(0), game.damage(1), game.damage(OPP)),
                (after, 20, 0)
            );
        }

        slots[0] = slot("Electrike", &energy);
        slots[OPP] = slot("Hop's Cramorant", &[]);
        let mut game = Game::new(&slots, &[], &[], 6);
        game.act(ATTACK);
        assert_eq!((game.damage(OPP), game.damage(0)), (60, 10));
    }
}
