//! Independently verified Standard printings for the Mega & Misc Techs shard.
//!
//! Assigned printings whose effects need a core primitive that does not exist yet are left out
//! of `ENTRIES` instead of being approximated (see the shard report).

use crate::{verified, alias};
use crate::{
    PrintingAlias, StandardCardEntry,
    author::{CardDraft, ability, attack, cost_c, pick, prog},
    traits::{TRAIT_MEGA, TRAIT_TERA},
};
use prizeline_core::{
    BoardFilter, CardFilter, Condition, Element, EnergyCost, PickDest, PickZone,
    RelSeat::{Actor, Opponent},
    bytecode::DamageScale,
};
use prizeline_dsl::{
    BuildError, CardSupertype, CreatureStage, EffectCategory as Effect, ElementType,
    ProgramBuilder, TrainerKind,
};


const BASIC_CREATURE: StandardCardEntry = StandardCardEntry {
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

const SUPPORTER: StandardCardEntry = StandardCardEntry {
    supertype: CardSupertype::Trainer,
    stage: None,
    trainer_kind: Some(TrainerKind::Supporter),
    ..BASIC_CREATURE
};

pub const ENTRIES: &[StandardCardEntry] = &[
    StandardCardEntry {
        canonical_name: "Mega Audino ex",
        canonical_set: "ASC",
        canonical_number: "172",
        element: Some(ElementType::Colorless),
        hp: 270,
        prize_value: 3,
        trait_mask: TRAIT_MEGA,
        has_rule_box: true,
        categories: &[
            Effect::CoinFlipChance,
            Effect::DeckSearchAndShuffle,
            Effect::ActiveAttackDamage,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/ASC/172",
            "First attack: all three coins resolve before one hidden deck search for at most two basic Energy per heads, each attached to any friendly creature; the deck is randomized afterwards on every coin outcome. Second attack: 20 base plus 80 per Energy unit on the opposing Active. Mega rule box gives up three Prizes. Equivalent printing: https://limitlesstcg.com/cards/ASC/253.",
        ),
        ..BASIC_CREATURE
    },
    StandardCardEntry {
        canonical_name: "Azurill",
        canonical_set: "DLR",
        canonical_number: "80",
        element: Some(ElementType::Colorless),
        hp: 30,
        categories: &[Effect::DeckSearchAndShuffle],
        provenance: verified(
            "https://limitlesstcg.com/cards/DLR/80",
            "The free attack fetches at most one Energy card of any kind from the deck onto a friendly Benched creature, then randomizes the deck. With no Bench no search or shuffle occurs. Equivalent printing: https://limitlesstcg.com/cards/DLR/115.",
        ),
        ..BASIC_CREATURE
    },
    StandardCardEntry {
        canonical_name: "Canari",
        canonical_set: "ASC",
        canonical_number: "185",
        categories: &[Effect::DeckSearchAndShuffle],
        provenance: verified(
            "https://limitlesstcg.com/cards/ASC/185",
            "Playing it requires discarding one other hand card as a cost, paid first. Then publicly fetch zero to four Lightning creatures from the deck and randomize it. Equivalent printings: https://limitlesstcg.com/cards/ASC/257 and https://limitlesstcg.com/cards/ASC/291.",
        ),
        ..SUPPORTER
    },
    StandardCardEntry {
        canonical_name: "Mega Absol ex",
        canonical_set: "MEG",
        canonical_number: "86",
        element: Some(ElementType::Darkness),
        hp: 280,
        prize_value: 3,
        trait_mask: TRAIT_MEGA,
        has_rule_box: true,
        categories: &[
            Effect::ActiveAttackDamage,
            Effect::OpponentHandRevealDiscard,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/MEG/86",
            "Six counters on the defender allow the first attack to score an effect KO. The second hits for 200 and lets the attacker inspect the opposing hand and select one card to discard.",
        ),
        ..BASIC_CREATURE
    },
    StandardCardEntry {
        canonical_name: "Mega Darkrai ex",
        canonical_set: "PBL",
        canonical_number: "48",
        element: Some(ElementType::Darkness),
        hp: 280,
        prize_value: 3,
        trait_mask: TRAIT_MEGA,
        has_rule_box: true,
        categories: &[Effect::ActiveAttackDamage],
        provenance: verified(
            "https://limitlesstcg.com/cards/PBL/48",
            "A damaged friendly Bench member raises the first hit from 110 to 220. The second attack scores an effect KO against a defender with any Special Condition.",
        ),
        ..BASIC_CREATURE
    },
    StandardCardEntry {
        canonical_name: "Mega Dragonite ex",
        canonical_set: "ASC",
        canonical_number: "152",
        stage: Some(CreatureStage::Stage2),
        element: Some(ElementType::Dragon),
        hp: 370,
        prize_value: 3,
        trait_mask: TRAIT_MEGA,
        has_rule_box: true,
        categories: &[
            Effect::SwitchActive,
            Effect::ActiveAttackDamage,
            Effect::EnergyRemoval,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/ASC/152",
            "Each copy can bring a friendly Bench member forward once per turn, including itself. Its attack hits for 330 before the attacker sheds two Energy units.",
        ),
        ..BASIC_CREATURE
    },
    StandardCardEntry {
        canonical_name: "Hydreigon ex",
        canonical_set: "SSP",
        canonical_number: "119",
        stage: Some(CreatureStage::Stage2),
        element: Some(ElementType::Darkness),
        hp: 330,
        prize_value: 2,
        trait_mask: TRAIT_TERA,
        has_rule_box: true,
        is_tera: true,
        categories: &[
            Effect::ActiveAttackDamage,
            Effect::BenchSnipeDamage,
            Effect::PreventBenchAttackDamage,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/SSP/119",
            "The 200 hit mills three opposing cards. The other attack assigns 130 to the defender and 130 apiece to two distinct opposing Bench members, or as many as are present. Tera protects this creature from attack damage while Benched.",
        ),
        ..BASIC_CREATURE
    },
    StandardCardEntry {
        canonical_name: "Mankey",
        canonical_set: "PBL",
        canonical_number: "42",
        element: Some(ElementType::Fighting),
        hp: 50,
        categories: &[Effect::ActiveAttackDamage],
        provenance: verified(
            "https://limitlesstcg.com/cards/PBL/42",
            "Basic Fighting creature (50 HP, Psychic weakness, retreat 1). One Colorless deals 20 damage.",
        ),
        ..BASIC_CREATURE
    },
    StandardCardEntry {
        canonical_name: "Primeape",
        canonical_set: "PBL",
        canonical_number: "43",
        stage: Some(CreatureStage::Stage1),
        element: Some(ElementType::Fighting),
        hp: 110,
        categories: &[Effect::ActiveAttackDamage],
        provenance: verified(
            "https://limitlesstcg.com/cards/PBL/43",
            "Stage 1 Fighting creature evolving from Mankey (110 HP, Psychic weakness, retreat 2). Two Colorless deal 50 damage.",
        ),
        ..BASIC_CREATURE
    },
];


pub const PRINTING_ALIASES: &[PrintingAlias] = &[
    alias("ASC", "253", "ASC", "172"),
    alias("DLR", "115", "DLR", "80"),
    alias("ASC", "257", "ASC", "185"),
    alias("ASC", "291", "ASC", "185"),
];

fn trainer(f: impl FnOnce(&mut ProgramBuilder)) -> Result<CardDraft, BuildError> {
    Ok(CardDraft {
        trainer: Some(prog(f)?),
        ..CardDraft::default()
    })
}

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

pub fn author_card(entry: &StandardCardEntry) -> Option<Result<CardDraft, BuildError>> {
    use Element::{Darkness, Fighting, Grass, Lightning, Metal, Psychic, Water};
    use PickDest::{ActorDiscard, ActorHand};
    use PickZone::{Deck, Hand};

    let build = || -> Result<Option<CardDraft>, BuildError> {
        let draft = match (entry.canonical_set, entry.canonical_number) {
            ("ASC", "172") => CardDraft {
                weakness: Some(Fighting),
                retreat: 1,
                attacks: vec![
                    attack(cost_c(1), 0, kaleidowaltz)?,
                    attack(cost_c(3), 20, |b| {
                        b.deal_scaled_damage(20, 80, DamageScale::OppActiveAttachedEnergy, false);
                    })?,
                ],
                ..CardDraft::default()
            },
            ("DLR", "80") => CardDraft {
                weakness: Some(Fighting),
                attacks: vec![attack(EnergyCost::FREE, 0, |b| {
                    let search = b.declare_label();
                    let done = b.declare_label();
                    b.jump_if_to(Condition::HasBenchCreature(Actor), search)
                        .jump_to(done)
                        .bind_label(search);
                    pick(
                        b,
                        Deck,
                        CardFilter::AnyEnergy,
                        0,
                        1,
                        PickDest::AttachToMatchingActorSlots(BoardFilter::BenchOnly),
                        false,
                    );
                    b.shuffle_deck(Actor).bind_label(done);
                })?],
                ..CardDraft::default()
            },
            ("ASC", "185") => trainer(|b| {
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
            })?,
            ("MEG", "86") => CardDraft {
                weakness: Some(Grass),
                retreat: 2,
                attacks: vec![
                    attack(EnergyCost::single(Darkness, 1, 1), 0, |b| {
                        b.when(Condition::OppActiveDamageCountersEqual(6), |b| {
                            b.ko_opp_active();
                        });
                    })?,
                    attack(EnergyCost::single(Darkness, 2, 1), 200, |b| {
                        b.deal_active_damage(200)
                            .when(Condition::HandNonEmpty(Opponent), |b| {
                                b.with_revealed_opp_hand(|b| {
                                    b.pick_from_zone(
                                        Opponent,
                                        Hand,
                                        CardFilter::Any,
                                        1,
                                        1,
                                        false,
                                        PickDest::ZoneOwnerDiscard,
                                        true,
                                    );
                                });
                            });
                    })?,
                ],
                ..CardDraft::default()
            },
            ("PBL", "48") => CardDraft {
                weakness: Some(Grass),
                retreat: 2,
                attacks: vec![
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
                ],
                ..CardDraft::default()
            },
            ("ASC", "152") => CardDraft {
                evolves_from: Some("Dragonair"),
                retreat: 2,
                ability: Some(ability(None, false, |b| {
                    b.precondition(Condition::HasBenchCreature(Actor))
                        .switch_active(Actor);
                })?),
                attacks: vec![attack(
                    EnergyCost::dual(Water, 1, Lightning, 2, 0),
                    330,
                    |b| {
                        b.deal_active_damage(330).discard_host_energy_by_units(2);
                    },
                )?],
                ..CardDraft::default()
            },
            ("SSP", "119") => CardDraft {
                evolves_from: Some("Zweilous"),
                weakness: Some(Grass),
                retreat: 3,
                attacks: vec![
                    attack(EnergyCost::single(Darkness, 1, 1), 200, |b| {
                        b.deal_active_damage(200).discard_top_deck(Opponent, 3);
                    })?,
                    attack(
                        EnergyCost::triple(Psychic, 1, Darkness, 1, Metal, 1, 1),
                        130,
                        |b| {
                            b.deal_active_damage(130).bench_snipe_filtered(
                                130,
                                BoardFilter::BenchOnly,
                                false,
                                2,
                            );
                        },
                    )?,
                ],
                ..CardDraft::default()
            },
            ("PBL", "42") => CardDraft {
                weakness: Some(Psychic),
                retreat: 1,
                attacks: vec![crate::author::plain_attack(cost_c(1), 20)?],
                ..CardDraft::default()
            },
            ("PBL", "43") => CardDraft {
                evolves_from: Some("Mankey"),
                weakness: Some(Psychic),
                retreat: 2,
                attacks: vec![crate::author::plain_attack(cost_c(2), 50)?],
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
    use crate::CardVerificationStatus;
    use crate::{
        PrintingId, compile_standard_card_pool, parse_and_validate_standard_deck, resolve_printing,
        worlds_2026::{card_def_id, render_card_text, resolved_deck_def_ids},
    };
    use prizeline_core::{
        Action, CardDefId, FormatConfig, MAX_BOARD_SLOTS, MatchSpec, MatchState, PassiveEffect,
        Phase, PlayerView, PublicEvent, Seat, SettledBoardSlot, SettledMainSnapshot, Stage,
        Supertype, TrainerKind as CoreTrainerKind, active_slot,
    };
    use prizeline_dsl::{render_program_text, verify_program, verify_ruling_ref};

    fn id(name: &str) -> CardDefId {
        card_def_id(name).unwrap()
    }

    fn card(name: &str) -> (CardDefId, i32) {
        (id(name), 0)
    }

    fn basic(name: &str) -> SettledBoardSlot<'static> {
        SettledBoardSlot {
            root: Some(card(name)),
            turn_entered: 1,
            ..SettledBoardSlot::default()
        }
    }

    const OPP_ACTIVE: usize = active_slot(Seat::P1);
    const HEADS: u16 = 1;
    const TAILS: u16 = 0;

    struct Game {
        spec: MatchSpec,
        state: MatchState,
    }

    impl Game {
        fn new(
            board: &[SettledBoardSlot<'_>; MAX_BOARD_SLOTS],
            deck_top: &[(CardDefId, i32)],
            hand: &[(CardDefId, i32)],
        ) -> Self {
            Self::with_zones(board, [deck_top, &[]], [hand, &[]])
        }

        fn with_zones(
            board: &[SettledBoardSlot<'_>; MAX_BOARD_SLOTS],
            deck_tops: [&[(CardDefId, i32)]; 2],
            hands: [&[(CardDefId, i32)]; 2],
        ) -> Self {
            let filler = card("Psychic Energy");
            let prize_cards = [filler; 6];
            let deck = |seat: Seat, slots: &[SettledBoardSlot<'_>], top: &[(CardDefId, i32)]| {
                let in_play = slots
                    .iter()
                    .flat_map(|slot| {
                        slot.root
                            .iter()
                            .chain(slot.under_evolutions)
                            .chain(slot.attached_energy)
                            .chain(slot.attached_tools)
                    })
                    .copied()
                    .collect::<Vec<_>>();
                let mut pile = top.to_vec();
                pile.resize(
                    60 - in_play.len() - prize_cards.len() - hands[seat as usize].len(),
                    filler,
                );
                let defs = in_play
                    .iter()
                    .chain(&prize_cards)
                    .chain(hands[seat as usize])
                    .chain(&pile)
                    .map(|&(def, _)| def)
                    .collect::<Vec<_>>();
                (defs, pile)
            };
            let (p0, pile0) = deck(Seat::P0, &board[..OPP_ACTIVE], deck_tops[0]);
            let (p1, pile1) = deck(Seat::P1, &board[OPP_ACTIVE..], deck_tops[1]);
            let pool = compile_standard_card_pool().unwrap();
            let spec = MatchSpec::with_programs(
                FormatConfig::STANDARD_2026_02,
                pool.card_defs,
                pool.programs,
                &p0,
                &p1,
            )
            .unwrap();
            let snapshot = SettledMainSnapshot {
                run_seed: 23,
                episode_id: 0,
                turn: 3,
                first_seat: Seat::P0,
                active_seat: Seat::P0,
                flags: [0; 2],
                bench_limit: [5; 2],
                ability_group_used: [0; 2],
                effects: &[],
                stadium: None,
                stadium_partner: None,
                second_attack_only: false,
                board_slots: board,
                hand: hands,
                discard: [&[]; 2],
                lost: [&[]; 2],
                deck: [&pile0, &pile1],
                prizes: [&prize_cards[..]; 2],
            };
            let (state, _) = MatchState::from_settled_main_snapshot(&spec, &snapshot).unwrap();
            Self { spec, state }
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
                .unwrap_or_else(|err| panic!("{action:?}: {err:?}"));
            self.state.verify_invariants().unwrap();
        }

        fn chance(&mut self, outcome: u16) {
            assert_eq!(self.state.phase(), Phase::AwaitChance);
            self.state.apply_chance(&self.spec, outcome).unwrap();
            self.state.verify_invariants().unwrap();
        }

        fn pick(&mut self, name: &str) {
            self.act(Action::ChooseCardDef { def_id: id(name) });
        }

        fn energy_on(&self, slot: usize) -> usize {
            self.view().board[slot]
                .as_ref()
                .map_or(0, |s| s.attached_energy.len())
        }
    }

    #[test]
    fn verified_printings_and_aliases_compile_verify_render_and_import() {
        let pool = compile_standard_card_pool().unwrap();
        for entry in ENTRIES {
            assert_eq!(entry.provenance.status, CardVerificationStatus::Verified);
            verify_ruling_ref(&entry.provenance.ruling).unwrap();
            assert_eq!(
                entry.provenance.ruling.source,
                format!(
                    "https://limitlesstcg.com/cards/{}/{}",
                    entry.canonical_set, entry.canonical_number
                )
            );
            let idx = resolve_printing(&PrintingId::new(
                entry.canonical_set,
                entry.canonical_number,
            ))
            .unwrap();
            let def = &pool.card_defs[idx];
            let text = render_card_text(entry, def, &pool.programs);
            assert_eq!(text, pool.card_text[idx]);
            assert!(
                !text.trim().is_empty() && !text.contains("No effect."),
                "{text}"
            );
            assert!(ENTRIES.iter().all(|e| !text.contains(e.canonical_name)));
            let programs = def
                .attacks
                .iter()
                .flatten()
                .map(|a| a.program.unwrap())
                .chain(def.ability.and_then(|a| a.program))
                .chain(def.trainer_program)
                .collect::<Vec<_>>();
            assert!(!programs.is_empty() && def.passive == PassiveEffect::None);
            for pid in programs {
                let program = &pool.programs[pid.0 as usize];
                verify_program(program).unwrap();
                assert!(!render_program_text(program).trim().is_empty());
            }
        }
        for a in PRINTING_ALIASES {
            let canonical =
                resolve_printing(&PrintingId::new(a.canonical_set, a.canonical_number)).unwrap();
            assert_eq!(
                resolve_printing(&PrintingId::new(a.set, a.number)),
                Some(canonical)
            );
        }
        let deck = parse_and_validate_standard_deck(
            "2 Mega Audino ex ASC 172\n1 Mega Audino ex ASC 253\n2 Azurill DLR 80\n1 Azurill DLR 115\n2 Canari ASC 185\n1 Canari ASC 257\n1 Canari ASC 291\n50 Psychic Energy MEE 13",
        )
        .unwrap();
        let deck = resolved_deck_def_ids(&deck);
        assert_eq!(deck.len(), 60);
        for (name, copies) in [("Mega Audino ex", 3), ("Azurill", 3), ("Canari", 4)] {
            assert_eq!(deck.iter().filter(|&&d| d == id(name)).count(), copies);
        }
        MatchSpec::with_programs(
            FormatConfig::STANDARD_2026_02,
            pool.card_defs,
            pool.programs,
            &deck,
            &deck,
        )
        .unwrap();
    }

    #[test]
    fn compiled_stats_and_attack_costs_match_the_printings() {
        let pool = compile_standard_card_pool().unwrap();
        let def = |name: &str| &pool.card_defs[id(name).0 as usize];
        for (name, hp, retreat, prize, rule_box, traits, attacks) in [
            (
                "Mega Audino ex",
                270,
                1,
                3,
                true,
                TRAIT_MEGA,
                vec![(cost_c(1), 0), (cost_c(3), 20)],
            ),
            ("Azurill", 30, 0, 1, false, 0, vec![(EnergyCost::FREE, 0)]),
        ] {
            let d = def(name);
            assert_eq!(d.supertype, Supertype::Creature);
            assert_eq!(d.stage, Some(Stage::Basic));
            assert_eq!(d.element, Element::Colorless);
            assert_eq!(d.hp, hp);
            assert_eq!(d.weakness, Some(Element::Fighting));
            assert_eq!(d.resistance, None);
            assert_eq!(d.retreat_cost, retreat);
            assert_eq!(d.prize_value, prize);
            assert_eq!(d.has_rule_box, rule_box);
            assert_eq!(d.trait_mask, traits);
            assert!(!d.is_tera && !d.is_ace_spec);
            assert!(d.ability.is_none() && d.evolves_from_species.is_none());
            let compiled = d
                .attacks
                .iter()
                .flatten()
                .map(|a| {
                    assert!(a.program.is_some());
                    (a.cost, a.base_damage)
                })
                .collect::<Vec<_>>();
            assert_eq!(compiled, attacks);
        }
        let d = def("Canari");
        assert_eq!(d.supertype, Supertype::Trainer);
        assert_eq!(d.trainer_kind, Some(CoreTrainerKind::Supporter));
        assert!(d.trainer_program.is_some() && !d.is_ace_spec);
    }

    /// Board with an Audino carrying one Energy, one friendly Bench creature, and a sturdy
    /// opposing Active.
    fn audino_board(
        audino_energy: &'static [(CardDefId, i32)],
        opp_energy: &'static [(CardDefId, i32)],
    ) -> [SettledBoardSlot<'static>; MAX_BOARD_SLOTS] {
        let mut board = [SettledBoardSlot::default(); MAX_BOARD_SLOTS];
        board[0] = SettledBoardSlot {
            attached_energy: audino_energy,
            ..basic("Mega Audino ex")
        };
        board[1] = basic("Azurill");
        board[OPP_ACTIVE] = SettledBoardSlot {
            attached_energy: opp_energy,
            ..basic("Dhelmise")
        };
        board
    }

    #[test]
    fn kaleidowaltz_flips_all_coins_before_one_search_capped_at_two_per_heads() {
        let one = Box::leak(Box::new([card("Psychic Energy")]));
        let top = [card("Darkness Energy"); 8];
        for coins in 0u8..8 {
            let flips =
                [coins & 4, coins & 2, coins & 1].map(|bit| if bit != 0 { HEADS } else { TAILS });
            let heads = flips.iter().filter(|&&f| f == HEADS).count();
            let mut g = Game::new(&audino_board(one, &[]), &top, &[]);
            g.act(Action::Attack { attack_idx: 0 });
            for flip in flips {
                g.chance(flip);
            }
            if heads == 0 {
                // No search and no shuffle on 0 heads.
                assert_eq!(g.state.phase(), Phase::Main, "0 heads skips shuffle");
            } else {
                for n in 0..2 * heads {
                    assert!(g.legal(Action::Done), "the search minimum is zero");
                    assert!(!g.legal(Action::ChooseCardDef {
                        def_id: id("Mega Audino ex")
                    }));
                    g.pick("Darkness Energy");
                    let slot = if n % 2 == 0 { 0 } else { 1 };
                    assert!(g.legal(Action::ChooseSlot { slot: 1 }));
                    g.act(Action::ChooseSlot { slot });
                }
                g.chance(0);
            }
            assert_eq!(g.state.phase(), Phase::Main, "{flips:?}");
            assert_eq!(g.energy_on(0) + g.energy_on(1), 1 + 2 * heads, "{flips:?}");
            assert_eq!(g.energy_on(1), heads, "{flips:?}");
        }
    }

    #[test]
    fn kaleidowaltz_search_may_stop_early_and_still_randomizes_the_deck() {
        let one = Box::leak(Box::new([card("Psychic Energy")]));
        let mut g = Game::new(&audino_board(one, &[]), &[card("Darkness Energy"); 6], &[]);
        let deck = g.view().own_deck_len;
        g.act(Action::Attack { attack_idx: 0 });
        for _ in 0..3 {
            g.chance(HEADS);
        }
        g.pick("Darkness Energy");
        g.act(Action::ChooseSlot { slot: 1 });
        g.act(Action::Done);
        g.chance(0);
        assert_eq!(g.state.phase(), Phase::Main);
        assert_eq!(g.view().own_deck_len, deck - 1);
        assert_eq!(g.energy_on(1), 1);
    }

    #[test]
    fn ear_force_adds_eighty_per_energy_unit_on_the_opposing_active() {
        let three = Box::leak(Box::new([card("Psychic Energy"); 3]));
        let opp: [&'static [(CardDefId, i32)]; 3] = [
            &[],
            Box::leak(Box::new([card("Darkness Energy")])),
            Box::leak(Box::new([card("Darkness Energy"), card("Fire Energy")])),
        ];
        for (energy, expected) in opp.into_iter().zip([20, 100, 180]) {
            let mut g = Game::new(&audino_board(three, energy), &[], &[]);
            g.spec.card_defs[id("Dhelmise").0 as usize].hp = 400;
            g.act(Action::Attack { attack_idx: 1 });
            assert_eq!(
                g.view().board[OPP_ACTIVE].as_ref().unwrap().damage,
                expected
            );
        }
    }

    #[test]
    fn azurill_attaches_one_energy_card_only_to_a_benched_creature() {
        let mut board = [SettledBoardSlot::default(); MAX_BOARD_SLOTS];
        board[0] = basic("Azurill");
        board[OPP_ACTIVE] = basic("Dhelmise");
        let top = [
            card("Enriching Energy"),
            card("Ultra Ball"),
            card("Dhelmise"),
        ];

        // Without a Bench there is no destination: neither search nor shuffle occurs.
        let mut lone = Game::new(&board, &top, &[]);
        let deck = lone.view().own_deck_len;
        lone.act(Action::Attack { attack_idx: 0 });
        assert_eq!(lone.state.phase(), Phase::Main);
        assert_eq!(lone.view().own_deck_len, deck);
        assert_eq!(lone.energy_on(0), 0);

        board[1] = basic("Mega Audino ex");
        board[2] = basic("Azurill");
        let mut g = Game::new(&board, &top, &[]);
        g.act(Action::Attack { attack_idx: 0 });
        assert!(g.legal(Action::Done));
        for not_energy in ["Ultra Ball", "Dhelmise"] {
            assert!(!g.legal(Action::ChooseCardDef {
                def_id: id(not_energy)
            }));
        }
        g.pick("Enriching Energy");
        let slots = g.view().legal_actions;
        assert_eq!(
            slots,
            [
                Action::ChooseSlot { slot: 1 },
                Action::ChooseSlot { slot: 2 }
            ]
        );
        g.act(Action::ChooseSlot { slot: 2 });
        g.chance(0);
        assert_eq!(g.state.phase(), Phase::Main);
        assert_eq!(
            g.view().board[2].as_ref().unwrap().attached_energy,
            [id("Enriching Energy")]
        );
        assert_eq!(g.view().own_deck_len, deck - 1 - 2);
        assert_eq!(g.view().own_hand.len(), 0, "a deck attach never draws");
    }

    fn trainer_board() -> [SettledBoardSlot<'static>; MAX_BOARD_SLOTS] {
        let mut board = [SettledBoardSlot::default(); MAX_BOARD_SLOTS];
        board[0] = basic("Azurill");
        board[OPP_ACTIVE] = basic("Dhelmise");
        board
    }

    fn attack_board<'a>(
        attacker: &str,
        energy: &'a [(CardDefId, i32)],
    ) -> [SettledBoardSlot<'a>; MAX_BOARD_SLOTS] {
        let mut board = [SettledBoardSlot::default(); MAX_BOARD_SLOTS];
        board[0] = SettledBoardSlot {
            attached_energy: energy,
            ..basic(attacker)
        };
        board[OPP_ACTIVE] = basic("Mega Audino ex");
        board
    }

    #[test]
    fn mega_and_tera_printings_resolve_with_their_rule_boxes_and_evolution_species() {
        use Element::{Darkness, Dragon, Grass};
        let pool = compile_standard_card_pool().unwrap();
        for (set, num, name, element, hp, retreat, weakness, base) in [
            (
                "MEG",
                "86",
                "Mega Absol ex",
                Darkness,
                280,
                2,
                Some(Grass),
                None,
            ),
            (
                "PBL",
                "48",
                "Mega Darkrai ex",
                Darkness,
                280,
                2,
                Some(Grass),
                None,
            ),
            (
                "ASC",
                "152",
                "Mega Dragonite ex",
                Dragon,
                370,
                2,
                None,
                Some("Dragonair"),
            ),
            (
                "SSP",
                "119",
                "Hydreigon ex",
                Darkness,
                330,
                3,
                Some(Grass),
                Some("Zweilous"),
            ),
        ] {
            let idx = resolve_printing(&PrintingId::new(set, num)).unwrap();
            let def = &pool.card_defs[idx];
            assert_eq!(def.id, id(name));
            assert_eq!(
                (def.element, def.hp, def.retreat_cost),
                (element, hp, retreat)
            );
            assert_eq!((def.weakness, def.resistance), (weakness, None));
            assert_eq!(
                def.stage,
                Some(if base.is_some() {
                    Stage::Stage2
                } else {
                    Stage::Basic
                })
            );
            assert_eq!(
                def.evolves_from_species,
                base.map(|name| pool.card_defs[id(name).0 as usize].species_id)
            );
            let tera = name == "Hydreigon ex";
            assert!(def.has_rule_box);
            assert_eq!(def.is_tera, tera);
            assert_eq!(
                (def.trait_mask, def.prize_value),
                if tera {
                    (TRAIT_TERA, 2)
                } else {
                    (TRAIT_MEGA, 3)
                }
            );
        }
    }

    #[test]
    fn absol_requires_exactly_six_counters_for_an_effect_ko() {
        let energy = [card("Darkness Energy"), card("Fire Energy")];
        for damage in [50, 60, 70] {
            let mut board = attack_board("Mega Absol ex", &energy);
            board[OPP_ACTIVE].damage = damage;
            board[OPP_ACTIVE + 1] = basic("Azurill");
            let mut g = Game::new(&board, &[], &[]);
            g.act(Action::Attack { attack_idx: 0 });
            assert_eq!(
                g.view().opp_discard.contains(&id("Mega Audino ex")),
                damage == 60
            );
            assert!(!g.state.settled_main_history().ko_by_attack[1]);
            if damage != 60 {
                assert_eq!(g.view().board[OPP_ACTIVE].as_ref().unwrap().damage, damage);
            }
        }
    }

    #[test]
    fn absol_hits_even_with_an_empty_hand_and_must_discard_one_from_a_revealed_hand() {
        let energy = [card("Darkness Energy"); 3];
        let board = attack_board("Mega Absol ex", &energy);
        let hand = [card("Ultra Ball"), card("Fire Energy")];
        for len in 0..=2 {
            let mut g = Game::with_zones(&board, [&[], &[]], [&[], &hand[..len]]);
            assert!(g.view().opp_revealed_hand.is_empty());
            g.act(Action::Attack { attack_idx: 1 });
            assert_eq!(g.view().board[OPP_ACTIVE].as_ref().unwrap().damage, 200);
            if len != 0 {
                let revealed = g.view().opp_revealed_hand;
                assert_eq!(revealed.len(), len);
                for &(def_id, _) in &hand[..len] {
                    assert!(
                        revealed.contains(&def_id) && g.legal(Action::ChooseCardDef { def_id })
                    );
                }
                assert!(!g.legal(Action::Done));
                g.act(Action::ChooseCardDef {
                    def_id: hand[len - 1].0,
                });
                assert_eq!(g.view().opp_discard, [hand[len - 1].0]);
            }
            assert_eq!(g.state.phase(), Phase::Main);
            assert_eq!(g.view().opp_hand_len as usize, len.saturating_sub(1) + 1);
        }
    }

    #[test]
    fn darkrai_counts_only_friendly_bench_damage_and_applies_the_bonus_once() {
        let energy = [card("Darkness Energy"); 2];
        for active_damage in [0, 10] {
            for damaged_bench in 0..=2 {
                let mut board = attack_board("Mega Darkrai ex", &energy);
                board[0].damage = active_damage;
                for slot in &mut board[1..1 + damaged_bench] {
                    *slot = SettledBoardSlot {
                        damage: 10,
                        ..basic("Azurill")
                    };
                }
                board[OPP_ACTIVE + 1] = SettledBoardSlot {
                    damage: 10,
                    ..basic("Azurill")
                };
                let mut g = Game::new(&board, &[], &[]);
                g.act(Action::Attack { attack_idx: 0 });
                let expected = if damaged_bench > 0 { 220 } else { 110 };
                assert_eq!(
                    g.view().board[OPP_ACTIVE].as_ref().unwrap().damage,
                    expected
                );
            }
        }
    }

    #[test]
    fn darkrai_checks_all_five_conditions_before_effect_ko() {
        use prizeline_core::{
            COND_ASLEEP, COND_BURNED, COND_CONFUSED, COND_PARALYZED, COND_POISONED,
        };
        let energy = [card("Darkness Energy"); 3];
        for condition in [
            0,
            COND_ASLEEP,
            COND_BURNED,
            COND_CONFUSED,
            COND_PARALYZED,
            COND_POISONED,
        ] {
            let mut board = attack_board("Mega Darkrai ex", &energy);
            board[OPP_ACTIVE].special_conditions = condition;
            board[OPP_ACTIVE + 1] = basic("Azurill");
            let mut g = Game::new(&board, &[], &[]);
            g.act(Action::Attack { attack_idx: 1 });
            assert_eq!(
                g.view().opp_discard.contains(&id("Mega Audino ex")),
                condition != 0
            );
            assert!(!g.state.settled_main_history().ko_by_attack[1]);
        }
    }

    #[test]
    fn dragonite_switches_once_per_copy_from_either_position() {
        let chain = [card("Dragonair"), card("Dratini")];
        let mut board = attack_board("Mega Dragonite ex", &[]);
        board[0].under_evolutions = &chain;
        let alone = Game::new(&board, &[], &[]);
        assert!(!alone.legal(Action::UseAbility { slot: 0 }));
        board[1] = board[0];
        board[2] = basic("Azurill");
        let mut g = Game::new(&board, &[], &[]);
        g.act(Action::UseAbility { slot: 1 });
        // The benched ability source may bring up a different creature.
        g.act(Action::ChooseSlot { slot: 2 });
        assert_eq!(
            g.view().board[0].as_ref().unwrap().root_def,
            Some(id("Azurill"))
        );
        assert!(!g.legal(Action::UseAbility { slot: 1 }));
        g.act(Action::UseAbility { slot: 2 });
        g.act(Action::ChooseSlot { slot: 2 });
        assert!(!g.legal(Action::UseAbility { slot: 0 }));

        let mut g = Game::new(&board, &[], &[]);
        g.act(Action::UseAbility { slot: 0 });
        g.act(Action::ChooseSlot { slot: 1 });
        assert!(g.legal(Action::UseAbility { slot: 0 }));
        assert!(!g.legal(Action::UseAbility { slot: 1 }));
    }

    #[test]
    fn dragonite_discards_two_units_after_damage_including_a_single_double_energy() {
        let chain = [card("Dragonair"), card("Dratini")];
        let water = card("Water Energy");
        let lightning = card("Lightning Energy");
        let double = card("Neo Upper Energy");
        for (energy, discard) in [
            (
                vec![water, lightning, lightning],
                vec![lightning, lightning],
            ),
            (vec![water, double], vec![double]),
        ] {
            let mut board = attack_board("Mega Dragonite ex", &energy);
            board[0].under_evolutions = &chain;
            board[OPP_ACTIVE] = board[0];
            let mut g = Game::new(&board, &[], &[]);
            g.act(Action::Attack { attack_idx: 0 });
            assert_eq!(g.view().board[OPP_ACTIVE].as_ref().unwrap().damage, 330);
            for &(def_id, _) in &discard {
                assert!(!g.legal(Action::Done));
                g.act(Action::ChooseCardDef { def_id });
            }
            if discard.len() == 1 {
                g.act(Action::Done);
            }
            assert_eq!(g.state.phase(), Phase::Main);
            assert_eq!(
                g.view().board[0].as_ref().unwrap().attached_energy,
                [water.0]
            );
            assert_eq!(g.view().own_discard.len(), discard.len());
        }
    }

    #[test]
    fn hydreigon_mills_the_opponents_top_three_after_damage() {
        let energy = [card("Darkness Energy"), card("Water Energy")];
        let chain = [card("Zweilous"), card("Deino")];
        let mut board = attack_board("Hydreigon ex", &energy);
        board[0].under_evolutions = &chain;
        let top = ["Ultra Ball", "Darkness Energy", "Azurill", "Fire Energy"].map(card);
        let mut g = Game::with_zones(&board, [&[], &top], [&[], &[]]);
        g.act(Action::Attack { attack_idx: 0 });
        let v = g.view();
        assert_eq!(v.board[OPP_ACTIVE].as_ref().unwrap().damage, 200);
        assert_eq!(v.opp_discard.len(), 3);
        for &(id, _) in &top[..3] {
            assert!(v.opp_discard.contains(&id));
        }
        assert_eq!(g.state.player_view(&g.spec, Seat::P1).own_hand, [top[3].0]);
    }

    #[test]
    fn hydreigon_requires_three_distinct_types_and_hits_distinct_bench_targets() {
        let chain = [card("Zweilous"), card("Deino")];
        let energy = [
            "Psychic Energy",
            "Darkness Energy",
            "Metal Energy",
            "Water Energy",
        ]
        .map(card);
        for idx in 0..3 {
            let mut wrong = energy;
            wrong[idx] = card("Water Energy");
            let mut board = attack_board("Hydreigon ex", &wrong);
            board[0].under_evolutions = &chain;
            assert!(!Game::new(&board, &[], &[]).legal(Action::Attack { attack_idx: 1 }));
        }
        for benches in 0..=3 {
            let mut board = attack_board("Hydreigon ex", &energy);
            board[0].under_evolutions = &chain;
            for slot in &mut board[OPP_ACTIVE + 1..OPP_ACTIVE + 1 + benches] {
                *slot = basic("Mega Audino ex");
            }
            if benches == 2 {
                board[OPP_ACTIVE + 2] = board[0];
            }
            let mut g = Game::new(&board, &[], &[]);
            g.act(Action::Attack { attack_idx: 1 });
            for i in 1..=benches.min(2) {
                assert!(!g.legal(Action::Done));
                assert!(!g.legal(Action::ChooseSlot {
                    slot: (OPP_ACTIVE + i - 1) as u8
                }));
                g.act(Action::ChooseSlot {
                    slot: (OPP_ACTIVE + i) as u8,
                });
            }
            let v = g.view();
            assert_eq!(g.state.phase(), Phase::Main);
            assert_eq!(v.board[OPP_ACTIVE].as_ref().unwrap().damage, 130);
            for i in 1..=benches {
                let protected_or_unchosen = (benches == 2 && i == 2) || i == 3;
                assert_eq!(
                    v.board[OPP_ACTIVE + i].as_ref().unwrap().damage,
                    if protected_or_unchosen { 0 } else { 130 }
                );
            }
        }
    }

    #[test]
    fn canari_requires_and_pays_a_discard_before_fetching_lightning_creatures() {
        let top = [
            card("Iron Thorns ex"),
            card("Tapu Koko ex"),
            card("Dhelmise"),
            card("Lightning Energy"),
        ];
        let play = Action::PlayTrainer {
            def_id: id("Canari"),
        };
        let lone = Game::new(&trainer_board(), &top, &[card("Canari")]);
        assert!(
            !lone.legal(play),
            "the discard cost needs another hand card"
        );

        let mut g = Game::new(
            &trainer_board(),
            &top,
            &[card("Canari"), card("Ultra Ball")],
        );
        let deck = g.view().own_deck_len;
        g.act(play);
        assert_eq!(
            g.view().legal_actions,
            [Action::ChooseCardDef {
                def_id: id("Ultra Ball")
            }]
        );
        g.pick("Ultra Ball");
        assert!(g.legal(Action::Done));
        for wrong in ["Dhelmise", "Lightning Energy"] {
            assert!(!g.legal(Action::ChooseCardDef { def_id: id(wrong) }));
        }
        g.pick("Iron Thorns ex");
        g.pick("Tapu Koko ex");
        g.act(Action::Done);
        g.chance(0);
        let v = g.view();
        assert_eq!(v.own_hand, [id("Iron Thorns ex"), id("Tapu Koko ex")]);
        assert!(v.own_discard.contains(&id("Ultra Ball")) && v.own_discard.contains(&id("Canari")));
        assert_eq!(v.own_deck_len, deck - 2);
        for name in ["Iron Thorns ex", "Tapu Koko ex"] {
            assert!(v.public_events.contains(&PublicEvent::SearchReveal {
                seat: Seat::P0,
                def_id: id(name)
            }));
        }
    }

    #[test]
    fn canari_caps_the_search_at_four() {
        let top = [card("Iron Thorns ex"); 3]
            .into_iter()
            .chain([card("Tapu Koko ex"); 3])
            .collect::<Vec<_>>();
        let mut g = Game::new(
            &trainer_board(),
            &top,
            &[card("Canari"), card("Ultra Ball")],
        );
        g.act(Action::PlayTrainer {
            def_id: id("Canari"),
        });
        g.pick("Ultra Ball");
        for name in [
            "Iron Thorns ex",
            "Iron Thorns ex",
            "Tapu Koko ex",
            "Tapu Koko ex",
        ] {
            g.pick(name);
        }
        assert_eq!(g.state.phase(), Phase::AwaitChance);
        g.chance(0);
        assert_eq!(g.view().own_hand.len(), 4);
    }

    #[test]
    fn mankey_and_primeape_pre_evos_compile_and_deal_printed_damage() {
        use crate::test_harness::{Position, by_printing, slot_card};
        let mankey = by_printing("PBL", "42");
        let primeape = by_printing("PBL", "43");
        let pool = compile_standard_card_pool().unwrap();
        let m_def = &pool.card_defs[mankey.0.0 as usize];
        let p_def = &pool.card_defs[primeape.0.0 as usize];
        assert_eq!((m_def.hp, m_def.retreat_cost), (50, 1));
        assert_eq!((p_def.hp, p_def.retreat_cost), (110, 2));
        assert_eq!(p_def.evolves_from_species, Some(m_def.species_id));

        let fe = card("Fighting Energy");
        let target = by_printing("TWM", "128");
        for (attacker, under, energies, dmg) in [
            (mankey, &[][..], &[fe][..], 20),
            (primeape, &[mankey][..], &[fe, fe][..], 50),
        ] {
            let mut pos = Position::new(attacker, target);
            pos.board[0] = slot_card(attacker, energies);
            pos.board[0].under_evolutions = under;
            let mut game = pos.game();
            game.act(Action::Attack { attack_idx: 0 });
            assert_eq!(game.damage(crate::test_harness::OPP), dmg);
        }
    }
}
