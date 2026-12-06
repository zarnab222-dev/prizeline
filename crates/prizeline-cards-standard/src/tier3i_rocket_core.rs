//! Verified Team Rocket printings from Destined Rivals and Ascended Heroes.
//!
//! Assigned printings skipped because `prizeline-core` lacks an exact primitive:
//! - Team Rocket's Porygon (DRI/153): its attack makes the opponent discard one card of the
//!   opponent's own choosing from their hand. Every VM hand pick is answered by the actor, and
//!   `DiscardHandDownTo` only discards down to a fixed hand size, so no op discards exactly one
//!   owner-chosen card from the opposing hand.
//! - Team Rocket's Porygon2 (DRI/154): fully expressible on its own, but it evolves from
//!   Porygon above; registering it without its evolution base fails pool compilation.

use crate::{
    CardProvenance, CardVerificationStatus, PrintingAlias, StandardCardEntry,
    author::{AttackDraft, CardDraft, ability, attack, pick, plain_attack, prog},
    traits::TRAIT_TEAM_ROCKET,
};
use prizeline_core::{
    BoardFilter, CardFilter, Condition, Element, EnergyCost, PassiveEffect, PickDest, PickZone,
    RelSeat::{Actor, Opponent},
    bytecode::DamageScale,
};
use prizeline_dsl::{
    BuildError, CardSupertype, CreatureStage, EffectCategory, ElementType, ProgramBuilder,
    RulingRef, TrainerKind,
};

const TAROUNTULA: &str = "Team Rocket's Tarountula";
const SPIDOPS: &str = "Team Rocket's Spidops";
const MURKROW: &str = "Team Rocket's Murkrow";

/// Ariana's default and all-Team-Rocket hand-size targets.
const ARIANA_BASE: u8 = 5;
const ARIANA_FULL: u8 = 8;
/// Team Rocket's creatures needed in play before Mewtwo ex may attack.
const MEWTWO_MIN_ROCKETS: u8 = 4;
/// Upper bound for "any number" of hand discards; the VM clamps it to the hand size.
const ANY_NUMBER: u8 = 60;

const ROCKET: BoardFilter = BoardFilter::HasTrait(TRAIT_TEAM_ROCKET);

const fn verified(source: &'static str, note: &'static str) -> CardProvenance {
    CardProvenance {
        status: CardVerificationStatus::Verified,
        ruling: RulingRef { source, note },
    }
}

const fn rocket_pokemon(
    name: &'static str,
    (set, number): (&'static str, &'static str),
    stage: CreatureStage,
    element: ElementType,
    hp: u16,
    categories: &'static [EffectCategory],
    provenance: CardProvenance,
) -> StandardCardEntry {
    StandardCardEntry {
        canonical_name: name,
        canonical_set: set,
        canonical_number: number,
        supertype: CardSupertype::Creature,
        stage: Some(stage),
        trainer_kind: None,
        energy_kind: None,
        element: Some(element),
        hp,
        prize_value: 1,
        trait_mask: TRAIT_TEAM_ROCKET,
        has_rule_box: false,
        is_ace_spec: false,
        is_tera: false,
        categories,
        provenance,
    }
}

const fn rocket_supporter(
    name: &'static str,
    number: &'static str,
    categories: &'static [EffectCategory],
    provenance: CardProvenance,
) -> StandardCardEntry {
    StandardCardEntry {
        canonical_name: name,
        canonical_set: "DRI",
        canonical_number: number,
        supertype: CardSupertype::Trainer,
        stage: None,
        trainer_kind: Some(TrainerKind::Supporter),
        energy_kind: None,
        element: None,
        hp: 0,
        prize_value: 1,
        trait_mask: TRAIT_TEAM_ROCKET,
        has_rule_box: false,
        is_ace_spec: false,
        is_tera: false,
        categories,
        provenance,
    }
}

pub const ENTRIES: &[StandardCardEntry] = &[
    rocket_pokemon(
        TAROUNTULA,
        ("DRI", "19"),
        CreatureStage::Basic,
        ElementType::Grass,
        50,
        &[EffectCategory::ActiveAttackDamage],
        verified(
            "https://limitlesstcg.com/cards/DRI/19",
            "Take Down hits the defender for 30 before type modifiers and the attacker for 10 recoil.",
        ),
    ),
    rocket_pokemon(
        SPIDOPS,
        ("DRI", "20"),
        CreatureStage::Stage1,
        ElementType::Grass,
        130,
        &[
            EffectCategory::DiscardRecovery,
            EffectCategory::ActiveAttackDamage,
        ],
        verified(
            "https://limitlesstcg.com/cards/DRI/20",
            "Each copy can recover one Basic Energy onto itself per turn. Rocket Rush counts friendly Team Rocket creatures, including the attacker, at 30 damage apiece.",
        ),
    ),
    rocket_supporter(
        "Team Rocket's Archer",
        "170",
        &[EffectCategory::HandShuffleDraw],
        verified(
            "https://limitlesstcg.com/cards/DRI/170",
            "Only playable right after the opponent's turn in which a friendly Team Rocket creature was Knocked Out. Both hands go back into their decks and are randomized; the user then draws five and the opponent three.",
        ),
    ),
    rocket_supporter(
        "Team Rocket's Ariana",
        "171",
        &[EffectCategory::DrawCards],
        verified(
            "https://limitlesstcg.com/cards/DRI/171",
            "Refills the hand to five cards, or to eight when every friendly creature in play is a Team Rocket creature. Unplayable with an empty deck or when it would draw nothing.",
        ),
    ),
    rocket_supporter(
        "Team Rocket's Giovanni",
        "174",
        &[EffectCategory::SwitchActive],
        verified(
            "https://limitlesstcg.com/cards/DRI/174",
            "Needs a Team Rocket Active and a Team Rocket on the Bench; the user swaps them, then picks which opposing Benched creature becomes the opposing Active (skipped if that Bench is empty).",
        ),
    ),
    rocket_supporter(
        "Team Rocket's Proton",
        "177",
        &[EffectCategory::DeckSearchAndShuffle],
        verified(
            "https://limitlesstcg.com/cards/DRI/177",
            "Exempt from the first-player opening-turn Supporter ban. Fetch as many as three Basic Team Rocket creatures from the deck, shown to both players, then randomize the deck.",
        ),
    ),
    rocket_pokemon(
        "Team Rocket's Articuno",
        ("DRI", "51"),
        CreatureStage::Basic,
        ElementType::Water,
        120,
        &[
            EffectCategory::ContinuousStatModifier,
            EffectCategory::ActiveAttackDamage,
        ],
        verified(
            "https://limitlesstcg.com/cards/DRI/51",
            "While in play and its Ability is live, non-damage effects of opposing attacks cannot touch its owner's Basic Team Rocket creatures. Dark Frost hits for 60, doubled to 120 when any Team Rocket Energy card is attached to it.",
        ),
    ),
    StandardCardEntry {
        prize_value: 2,
        has_rule_box: true,
        ..rocket_pokemon(
            "Team Rocket's Mewtwo ex",
            ("DRI", "81"),
            CreatureStage::Basic,
            ElementType::Psychic,
            280,
            &[
                EffectCategory::ContinuousStatModifier,
                EffectCategory::EnergyRemoval,
                EffectCategory::ActiveAttackDamage,
            ],
            verified(
                "https://limitlesstcg.com/cards/DRI/81",
                "Two-Prize Rule Box creature. Its Ability bars it from attacking until its owner has at least four Team Rocket creatures in play (itself included). Erasure Ball: optionally throw away as many as two Energy cards from friendly Benched creatures, then hit for 160 plus 60 per card thrown away.",
            ),
        )
    },
    rocket_pokemon(
        "Team Rocket's Mimikyu",
        ("DRI", "87"),
        CreatureStage::Basic,
        ElementType::Psychic,
        60,
        &[EffectCategory::ActiveAttackDamage],
        verified(
            "https://limitlesstcg.com/cards/DRI/87",
            "Gemstone Mimicry runs one chosen attack of the opposing Active as its own, without paying that attack's cost, only when that Active is a Tera creature; otherwise it does nothing.",
        ),
    ),
    rocket_pokemon(
        MURKROW,
        ("DRI", "127"),
        CreatureStage::Basic,
        ElementType::Darkness,
        80,
        &[
            EffectCategory::DeckSearchAndShuffle,
            EffectCategory::ActiveAttackDamage,
            EffectCategory::PlayRestrictionLock,
        ],
        verified(
            "https://limitlesstcg.com/cards/DRI/127",
            "Deceit fetches one Supporter from the deck, shown to both players, and randomizes the deck. Torment hits for 30 and picks one attack of the opposing Active; that creature cannot use it during the opponent's next turn.",
        ),
    ),
    rocket_pokemon(
        "Team Rocket's Honchkrow",
        ("ASC", "127"),
        CreatureStage::Stage1,
        ElementType::Darkness,
        130,
        &[EffectCategory::ActiveAttackDamage],
        verified(
            "https://limitlesstcg.com/cards/ASC/127",
            "Rocket Feathers throws away any number of Team Rocket Supporters from the hand and hits for 60 per card thrown away. Hammer In is a flat 100.",
        ),
    ),
];

pub const PRINTING_ALIASES: &[PrintingAlias] = &[
    alias("ASC", "18", "DRI", "19"),
    alias("ASC", "19", "DRI", "20"),
    alias("DRI", "187", "DRI", "20"),
    alias("DRI", "223", "DRI", "170"),
    alias("ASC", "201", "DRI", "170"),
    alias("DRI", "224", "DRI", "171"),
    alias("DRI", "237", "DRI", "171"),
    alias("ASC", "202", "DRI", "171"),
    alias("DRI", "225", "DRI", "174"),
    alias("DRI", "238", "DRI", "174"),
    alias("ASC", "204", "DRI", "174"),
    alias("DRI", "227", "DRI", "177"),
    alias("ASC", "208", "DRI", "177"),
    alias("SVP", "205", "DRI", "81"),
    alias("SVP", "216", "DRI", "81"),
    alias("ASC", "79", "DRI", "81"),
    alias("ASC", "281", "DRI", "81"),
    alias("ASC", "97", "DRI", "87"),
    alias("ASC", "238", "DRI", "87"),
    alias("DRI", "200", "DRI", "127"),
    alias("ASC", "126", "DRI", "127"),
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

fn supporter(f: impl FnOnce(&mut ProgramBuilder)) -> Result<CardDraft, BuildError> {
    Ok(CardDraft {
        trainer: Some(prog(f)?),
        ..CardDraft::default()
    })
}

fn creature(
    weakness: Element,
    resistance: Option<Element>,
    retreat: u8,
    evolves_from: Option<&'static str>,
    attacks: Vec<AttackDraft>,
) -> CardDraft {
    CardDraft {
        weakness: Some(weakness),
        resistance,
        retreat,
        evolves_from,
        attacks,
        ..CardDraft::default()
    }
}

pub fn author_card(entry: &StandardCardEntry) -> Option<Result<CardDraft, BuildError>> {
    use Element::{Darkness, Fighting, Fire, Grass, Lightning, Psychic, Water};

    let build = || -> Result<Option<CardDraft>, BuildError> {
        let card = match (entry.canonical_set, entry.canonical_number) {
            ("DRI", "19") => creature(
                Fire,
                None,
                1,
                None,
                vec![attack(EnergyCost::single(Grass, 1, 0), 30, |b| {
                    b.deal_active_damage(30).self_attack_damage(10);
                })?],
            ),
            ("DRI", "20") => CardDraft {
                ability: Some(ability(None, false, |b| {
                    b.precondition(Condition::HasZoneMatching {
                        seat: Actor,
                        zone: PickZone::Discard,
                        filter: CardFilter::BasicEnergy,
                        min: 1,
                    });
                    pick(
                        b,
                        PickZone::Discard,
                        CardFilter::BasicEnergy,
                        1,
                        1,
                        PickDest::AttachToHost,
                        false,
                    );
                })?),
                ..creature(
                    Fire,
                    None,
                    2,
                    Some(TAROUNTULA),
                    vec![attack(EnergyCost::single(Grass, 1, 1), 0, |b| {
                        b.deal_scaled_damage(0, 30, DamageScale::BoardCount(Actor, ROCKET), false);
                    })?],
                )
            },
            ("DRI", "170") => supporter(|b| {
                b.precondition(Condition::OppKoLastTurnWithTrait(TRAIT_TEAM_ROCKET))
                    .any_preconditions([
                        Condition::HandNonEmpty(Actor),
                        Condition::DeckNonEmpty(Actor),
                        Condition::HandNonEmpty(Opponent),
                        Condition::DeckNonEmpty(Opponent),
                    ])
                    .shuffle_hand_into_deck(Actor)
                    .shuffle_hand_into_deck(Opponent)
                    .draw(Actor, 5)
                    .draw(Opponent, 3);
            })?,
            // Playable only when it draws: deck non-empty and the applicable target exceeds
            // the hand (the base target implies the larger one).
            ("DRI", "171") => supporter(|b| {
                let all_rocket = Condition::AllOwnBoardMatch(ROCKET);
                b.preconditions([
                    Condition::DeckNonEmpty(Actor),
                    Condition::HandSizeBelow(ARIANA_FULL),
                ])
                .any_preconditions([Condition::HandSizeBelow(ARIANA_BASE), all_rocket])
                .if_else(
                    all_rocket,
                    |b| {
                        b.draw_until_hand_size(ARIANA_FULL);
                    },
                    |b| {
                        b.draw_until_hand_size(ARIANA_BASE);
                    },
                );
            })?,
            // Own-seat switches are never effect-shielded, so the preconditions guarantee the
            // first swap; the opposing switch is skipped only when that Bench is empty.
            ("DRI", "174") => supporter(|b| {
                let rocket_bench = BoardFilter::BenchWithTrait(TRAIT_TEAM_ROCKET);
                b.preconditions([
                    Condition::OwnActiveMatches(ROCKET),
                    Condition::HasBoardMatching {
                        seat: Actor,
                        filter: rocket_bench,
                    },
                ])
                .switch_active_filtered(Actor, Actor, rocket_bench)
                .switch_active(Opponent);
            })?,
            ("DRI", "177") => CardDraft {
                allow_turn_one_first_supporter: true,
                ..supporter(|b| {
                    b.precondition(Condition::DeckNonEmpty(Actor));
                    pick(
                        b,
                        PickZone::Deck,
                        CardFilter::BasicCreatureWithTrait(TRAIT_TEAM_ROCKET),
                        0,
                        3,
                        PickDest::ActorHand,
                        true,
                    );
                    b.shuffle_deck(Actor);
                })?
            },
            ("DRI", "51") => CardDraft {
                passive: PassiveEffect::PreventOppAttackEffectsForBoardFilter {
                    filter: BoardFilter::BasicWithTrait(TRAIT_TEAM_ROCKET),
                },
                ..creature(
                    Lightning,
                    Some(Fighting),
                    1,
                    None,
                    vec![attack(EnergyCost::single(Water, 1, 2), 60, |b| {
                        b.if_else(
                            Condition::HostAttachedEnergyCardsAtLeast {
                                filter: CardFilter::HasTrait(TRAIT_TEAM_ROCKET),
                                min: 1,
                            },
                            |b| {
                                b.deal_active_damage(120);
                            },
                            |b| {
                                b.deal_active_damage(60);
                            },
                        );
                    })?],
                )
            },
            ("DRI", "81") => CardDraft {
                passive: PassiveEffect::RequireBoardCountToAttack {
                    filter: ROCKET,
                    min: MEWTWO_MIN_ROCKETS,
                },
                ..creature(
                    Darkness,
                    Some(Fighting),
                    3,
                    None,
                    vec![attack(EnergyCost::single(Psychic, 2, 1), 160, |b| {
                        b.discard_own_board_energy_filtered(
                            CardFilter::AnyEnergy,
                            BoardFilter::BenchOnly,
                            0,
                            2,
                        )
                        .deal_scaled_damage(
                            160,
                            60,
                            DamageScale::LastCount,
                            false,
                        );
                    })?],
                )
            },
            ("DRI", "87") => creature(
                Darkness,
                Some(Fighting),
                0,
                None,
                vec![attack(EnergyCost::single(Psychic, 1, 1), 0, |b| {
                    b.copy_opp_active_attack_if_tera();
                })?],
            ),
            ("DRI", "127") => creature(
                Lightning,
                Some(Fighting),
                1,
                None,
                vec![
                    attack(EnergyCost::colorless(1), 0, |b| {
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
                    attack(EnergyCost::single(Darkness, 1, 1), 30, |b| {
                        b.deal_active_damage(30).lock_chosen_opp_attack_slot();
                    })?,
                ],
            ),
            ("ASC", "127") => creature(
                Lightning,
                Some(Fighting),
                1,
                Some(MURKROW),
                vec![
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
                ],
            ),
            _ => return Ok(None),
        };
        Ok(Some(card))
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
        Action, COND_CONFUSED, CardDef, CardDefId, FormatConfig, MAX_BOARD_SLOTS, MatchSpec,
        MatchState, Phase, PlayerView, Seat, SettledBoardSlot, SettledMainHistory,
        SettledMainSnapshot, Stage, Supertype, TrainerKind as DefTrainerKind, active_slot,
        state::SEAT_FLAG_KO_DURING_OPP_LAST_TURN,
    };
    use prizeline_dsl::{verify_program, verify_ruling_ref};

    const OPP: usize = active_slot(Seat::P1);
    const ARCHER: &str = "Team Rocket's Archer";
    const ARIANA: &str = "Team Rocket's Ariana";
    const GIOVANNI: &str = "Team Rocket's Giovanni";
    const PROTON: &str = "Team Rocket's Proton";
    const ARTICUNO: &str = "Team Rocket's Articuno";
    const MEWTWO: &str = "Team Rocket's Mewtwo ex";
    const MIMIKYU: &str = "Team Rocket's Mimikyu";
    const HONCHKROW: &str = "Team Rocket's Honchkrow";
    type Card = (CardDefId, i32);

    fn id(name: &str) -> CardDefId {
        card_def_id(name).unwrap()
    }

    fn card(name: &str) -> Card {
        (id(name), 0)
    }

    fn slot(name: &str) -> SettledBoardSlot<'static> {
        SettledBoardSlot {
            root: Some(card(name)),
            turn_entered: 1,
            ..Default::default()
        }
    }

    fn play(name: &str) -> Action {
        Action::PlayTrainer { def_id: id(name) }
    }

    fn choose(name: &str) -> Action {
        Action::ChooseCardDef { def_id: id(name) }
    }

    /// Zones and match-history knobs layered over a settled Main phase for P0.
    #[derive(Default)]
    struct Setup<'a> {
        hand: &'a [Card],
        discard: &'a [Card],
        deck_top: &'a [Card],
        opp_hand: &'a [Card],
        /// Global turn one with P0 going first (turn three otherwise).
        first_turn: bool,
        p0_flags: u8,
        history: SettledMainHistory,
        patch: Option<fn(&mut [CardDef])>,
    }

    struct Game {
        spec: MatchSpec,
        state: MatchState,
    }

    impl Game {
        fn new(
            board: &[SettledBoardSlot<'_>; MAX_BOARD_SLOTS],
            hand: &[Card],
            discard: &[Card],
        ) -> Self {
            Self::with(
                board,
                &Setup {
                    hand,
                    discard,
                    ..Setup::default()
                },
            )
        }

        fn with(board: &[SettledBoardSlot<'_>; MAX_BOARD_SLOTS], setup: &Setup<'_>) -> Self {
            let filler = card("Psychic Energy");
            let prizes = [filler; 6];
            let hands = [setup.hand, setup.opp_hand];
            let discards: [&[Card]; 2] = [setup.discard, &[]];
            let tops: [&[Card]; 2] = [setup.deck_top, &[]];
            let mut decks = [Vec::new(), Vec::new()];
            let mut piles = [Vec::new(), Vec::new()];
            for (seat, slots) in board.as_chunks::<OPP>().0.iter().enumerate() {
                let deck = &mut decks[seat];
                for slot in slots {
                    deck.extend(
                        slot.root
                            .iter()
                            .chain(slot.under_evolutions)
                            .chain(slot.attached_energy)
                            .map(|c| c.0),
                    );
                }
                deck.extend(
                    hands[seat]
                        .iter()
                        .chain(discards[seat])
                        .chain(&prizes)
                        .map(|c| c.0),
                );
                piles[seat].extend_from_slice(tops[seat]);
                piles[seat].resize(60 - deck.len(), filler);
                deck.extend(piles[seat].iter().map(|c| c.0));
            }
            let mut pool = compile_standard_card_pool().unwrap();
            if let Some(patch) = setup.patch {
                patch(&mut pool.card_defs);
            }
            let spec = MatchSpec::with_programs(
                FormatConfig::STANDARD_2026_02,
                pool.card_defs,
                pool.programs,
                &decks[0],
                &decks[1],
            )
            .unwrap();
            let snapshot = SettledMainSnapshot {
                run_seed: 17,
                episode_id: 0,
                turn: if setup.first_turn { 1 } else { 3 },
                first_seat: Seat::P0,
                active_seat: Seat::P0,
                flags: [setup.p0_flags, 0],
                bench_limit: [5; 2],
                ability_group_used: [0; 2],
                effects: &[],
                stadium: None,
                stadium_partner: None,
                second_attack_only: false,
                board_slots: board,
                hand: hands,
                discard: discards,
                lost: [&[]; 2],
                deck: [&piles[0], &piles[1]],
                prizes: [&prizes; 2],
            };
            let (state, _) = MatchState::from_settled_main_snapshot_with_history(
                &spec,
                &snapshot,
                setup.history,
            )
            .unwrap();
            Self { spec, state }
        }

        fn act(&mut self, action: Action) {
            self.state
                .apply_action(&self.spec, action)
                .unwrap_or_else(|err| panic!("{action:?}: {err:?}"));
            self.state.verify_invariants().unwrap();
        }

        fn legal(&self, action: Action) -> bool {
            self.view().legal_actions.contains(&action)
        }

        /// Resolve every pending single-outcome chance node (deck shuffles); returns how many.
        fn resolve_shuffles(&mut self) -> usize {
            let mut n = 0;
            while self.state.phase() == Phase::AwaitChance {
                self.state.apply_chance(&self.spec, 0).unwrap();
                self.state.verify_invariants().unwrap();
                n += 1;
            }
            n
        }

        fn view(&self) -> PlayerView {
            self.state.player_view(&self.spec, Seat::P0)
        }

        fn opp_view(&self) -> PlayerView {
            self.state.player_view(&self.spec, Seat::P1)
        }

        fn root(&self, slot: usize) -> Option<CardDefId> {
            self.view().board[slot].as_ref().and_then(|s| s.root_def)
        }

        fn damage(&self, slot: usize) -> u16 {
            self.view().board[slot].as_ref().unwrap().damage
        }
    }

    fn rocket_ko_history() -> SettledMainHistory {
        SettledMainHistory {
            ko_traits: [TRAIT_TEAM_ROCKET, 0],
            ..SettledMainHistory::default()
        }
    }

    #[test]
    fn printings_compile_verify_and_render() {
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
            assert_eq!(entry.trait_mask, TRAIT_TEAM_ROCKET);
            let idx = resolve_printing(&PrintingId::new(
                entry.canonical_set,
                entry.canonical_number,
            ))
            .unwrap();
            assert_eq!(idx, id(entry.canonical_name).0 as usize);
            let def = &pool.card_defs[idx];
            assert_eq!(def.trait_mask, TRAIT_TEAM_ROCKET);
            for pid in def
                .attacks
                .iter()
                .flatten()
                .filter_map(|a| a.program)
                .chain(def.ability.and_then(|a| a.program))
                .chain(def.trainer_program)
            {
                verify_program(&pool.programs[pid.0 as usize]).unwrap();
            }
            assert!(!pool.card_text[idx].is_empty());
        }

        // (name, stage, element, hp, prizes, weakness, resistance, retreat, attack costs)
        let creatures = [
            (
                TAROUNTULA,
                Stage::Basic,
                Element::Grass,
                50,
                1,
                Element::Fire,
                None,
                1,
                vec![EnergyCost::single(Element::Grass, 1, 0)],
            ),
            (
                SPIDOPS,
                Stage::Stage1,
                Element::Grass,
                130,
                1,
                Element::Fire,
                None,
                2,
                vec![EnergyCost::single(Element::Grass, 1, 1)],
            ),
            (
                ARTICUNO,
                Stage::Basic,
                Element::Water,
                120,
                1,
                Element::Lightning,
                Some(Element::Fighting),
                1,
                vec![EnergyCost::single(Element::Water, 1, 2)],
            ),
            (
                MEWTWO,
                Stage::Basic,
                Element::Psychic,
                280,
                2,
                Element::Darkness,
                Some(Element::Fighting),
                3,
                vec![EnergyCost::single(Element::Psychic, 2, 1)],
            ),
            (
                MIMIKYU,
                Stage::Basic,
                Element::Psychic,
                60,
                1,
                Element::Darkness,
                Some(Element::Fighting),
                0,
                vec![EnergyCost::single(Element::Psychic, 1, 1)],
            ),
            (
                MURKROW,
                Stage::Basic,
                Element::Darkness,
                80,
                1,
                Element::Lightning,
                Some(Element::Fighting),
                1,
                vec![
                    EnergyCost::colorless(1),
                    EnergyCost::single(Element::Darkness, 1, 1),
                ],
            ),
            (
                HONCHKROW,
                Stage::Stage1,
                Element::Darkness,
                130,
                1,
                Element::Lightning,
                Some(Element::Fighting),
                1,
                vec![
                    EnergyCost::colorless(2),
                    EnergyCost::single(Element::Darkness, 1, 2),
                ],
            ),
        ];
        for (name, stage, element, hp, prizes, weakness, resistance, retreat, costs) in creatures {
            let def = &pool.card_defs[id(name).0 as usize];
            assert_eq!(
                (
                    def.supertype,
                    def.stage,
                    def.element,
                    def.hp,
                    def.prize_value
                ),
                (Supertype::Creature, Some(stage), element, hp, prizes),
                "{name}"
            );
            assert_eq!(
                (def.weakness, def.resistance, def.retreat_cost),
                (Some(weakness), resistance, retreat),
                "{name}"
            );
            let actual: Vec<_> = def.attacks.iter().flatten().map(|a| a.cost).collect();
            assert_eq!(actual, costs, "{name}");
        }
        let species = |name| pool.card_defs[id(name).0 as usize].species_id;
        let mewtwo = &pool.card_defs[id(MEWTWO).0 as usize];
        assert!(mewtwo.has_rule_box && !mewtwo.is_tera);
        assert_eq!(
            pool.card_defs[id(HONCHKROW).0 as usize].evolves_from_species,
            Some(species(MURKROW))
        );
        for name in [ARCHER, ARIANA, GIOVANNI, PROTON] {
            let def = &pool.card_defs[id(name).0 as usize];
            assert_eq!(def.trainer_kind, Some(DefTrainerKind::Supporter), "{name}");
            assert!(def.trainer_program.is_some(), "{name}");
            assert_eq!(def.allow_turn_one_first_supporter, name == PROTON, "{name}");
        }

        for (name, phrase) in [
            (ARCHER, "knocked out during the opponent's previous turn"),
            (ARIANA, "until you have 8 cards"),
            (GIOVANNI, "Switch opponent's Active creature"),
            (PROTON, "up to 3 Basic creature"),
            (ARTICUNO, "from opposing attack effects"),
            (MEWTWO, "at least 4 allied"),
            (MIMIKYU, "Copy an attack from the opposing Active"),
            (MURKROW, "cannot use that attack during its next turn"),
            (HONCHKROW, "60 times the previous count"),
        ] {
            let rendered = &pool.card_text[id(name).0 as usize];
            assert!(rendered.contains(phrase), "{name}: {rendered}");
        }

        for (set, num, expected) in [
            ("ASC", "18", TAROUNTULA),
            ("ASC", "19", SPIDOPS),
            ("DRI", "187", SPIDOPS),
            ("DRI", "223", ARCHER),
            ("ASC", "201", ARCHER),
            ("DRI", "224", ARIANA),
            ("DRI", "237", ARIANA),
            ("ASC", "202", ARIANA),
            ("DRI", "225", GIOVANNI),
            ("DRI", "238", GIOVANNI),
            ("ASC", "204", GIOVANNI),
            ("DRI", "227", PROTON),
            ("ASC", "208", PROTON),
            ("SVP", "205", MEWTWO),
            ("SVP", "216", MEWTWO),
            ("ASC", "79", MEWTWO),
            ("ASC", "281", MEWTWO),
            ("ASC", "97", MIMIKYU),
            ("ASC", "238", MIMIKYU),
            ("DRI", "200", MURKROW),
            ("ASC", "126", MURKROW),
        ] {
            assert_eq!(
                resolve_printing(&PrintingId::new(set, num)),
                Some(id(expected).0 as usize),
                "{set}-{num}"
            );
        }
        for (set, num) in [("DRI", "153"), ("DRI", "154")] {
            assert_eq!(resolve_printing(&PrintingId::new(set, num)), None);
        }
    }

    #[test]
    fn take_down_damages_defender_and_can_knock_out_attacker() {
        let mut board = [SettledBoardSlot::default(); MAX_BOARD_SLOTS];
        let energy = [card("Grass Energy")];
        board[0] = SettledBoardSlot {
            attached_energy: &energy,
            ..slot(TAROUNTULA)
        };
        board[1] = slot("Toxel");
        board[OPP] = slot("Mega Kangaskhan ex");
        let attack = Action::Attack { attack_idx: 0 };
        let mut game = Game::new(&board, &[], &[]);
        game.act(attack);
        let view = game.view();
        assert_eq!(view.board[OPP].as_ref().unwrap().damage, 30);
        assert_eq!(view.board[0].as_ref().unwrap().damage, 10);

        board[0].damage = 40;
        let mut game = Game::new(&board, &[], &[]);
        game.act(attack);
        let view = game.view();
        assert_eq!(view.board[OPP].as_ref().unwrap().damage, 30);
        assert!(view.own_discard.contains(&id(TAROUNTULA)));
        assert!(view.own_discard.contains(&id("Grass Energy")));
        assert_eq!(view.opp_prizes_len, 5);
    }

    #[test]
    fn charging_up_attaches_to_each_copy_once_and_rocket_rush_counts_friendly_roots() {
        let mut board = [SettledBoardSlot::default(); MAX_BOARD_SLOTS];
        let energy = [card("Grass Energy")];
        board[0] = SettledBoardSlot {
            attached_energy: &energy,
            ..slot(TAROUNTULA)
        };
        board[1] = slot(TAROUNTULA);
        board[2] = slot("Toxel");
        board[OPP] = slot("Mega Kangaskhan ex");
        board[OPP + 1] = slot(TAROUNTULA);
        let hand = [card(SPIDOPS); 2];
        let discard = [
            card("Water Energy"),
            card("Fire Energy"),
            card("Ignition Energy"),
        ];
        let mut game = Game::new(&board, &hand, &discard);
        let evolve = |slot| Action::Evolve {
            def_id: id(SPIDOPS),
            slot,
        };
        assert!(!game.view().legal_actions.contains(&evolve(2)));
        game.act(evolve(0));
        game.act(evolve(1));
        let attack = Action::Attack { attack_idx: 0 };
        assert!(!game.view().legal_actions.contains(&attack));
        let use_ability = |slot| Action::UseAbility { slot };
        game.act(use_ability(1));
        let legal = game.view().legal_actions;
        assert_eq!(legal.len(), 2);
        assert!(legal.contains(&choose("Water Energy")) && legal.contains(&choose("Fire Energy")));
        game.act(choose("Water Energy"));
        let view = game.view();
        assert_eq!(
            view.board[1].as_ref().unwrap().attached_energy,
            [id("Water Energy")]
        );
        assert!(!view.legal_actions.contains(&use_ability(1)));
        assert!(view.legal_actions.contains(&use_ability(0)));
        game.act(use_ability(0));
        game.act(choose("Fire Energy"));
        let view = game.view();
        assert_eq!(view.own_discard, [id("Ignition Energy")]);
        let attached = &view.board[0].as_ref().unwrap().attached_energy;
        assert_eq!(attached.len(), 2);
        assert!(attached.contains(&id("Grass Energy")) && attached.contains(&id("Fire Energy")));
        game.act(attack);
        assert_eq!(game.view().board[OPP].as_ref().unwrap().damage, 60);
    }

    #[test]
    fn charging_up_requires_basic_energy_in_own_discard() {
        let mut board = [SettledBoardSlot::default(); MAX_BOARD_SLOTS];
        board[0] = slot(TAROUNTULA);
        board[OPP] = slot("Mega Kangaskhan ex");
        let hand = [card(SPIDOPS), card("Grass Energy")];
        let mut game = Game::new(&board, &hand, &[card("Ignition Energy")]);
        game.act(Action::Evolve {
            def_id: id(SPIDOPS),
            slot: 0,
        });
        assert!(
            !game
                .view()
                .legal_actions
                .contains(&Action::UseAbility { slot: 0 })
        );
    }

    #[test]
    fn archer_requires_a_rocket_knock_out_last_turn_then_refreshes_both_hands() {
        let mut board = [SettledBoardSlot::default(); MAX_BOARD_SLOTS];
        board[0] = slot(TAROUNTULA);
        board[OPP] = slot("Mega Kangaskhan ex");
        let hand = [card(ARCHER), card("Toxel"), card("Grass Energy")];
        let opp_hand = [card("Toxel"); 4];
        let setup = |p0_flags, history| Setup {
            hand: &hand,
            opp_hand: &opp_hand,
            p0_flags,
            history,
            ..Setup::default()
        };
        let ko = SEAT_FLAG_KO_DURING_OPP_LAST_TURN;
        // No KO, a KO of a creature without the trait, and a KO of another trait all fail.
        for (flags, history) in [
            (0, SettledMainHistory::default()),
            (ko, SettledMainHistory::default()),
            (
                ko,
                SettledMainHistory {
                    ko_traits: [crate::traits::TRAIT_MEGA, 0],
                    ..SettledMainHistory::default()
                },
            ),
        ] {
            assert!(!Game::with(&board, &setup(flags, history)).legal(play(ARCHER)));
        }

        let mut game = Game::with(&board, &setup(ko, rocket_ko_history()));
        let (own_deck, opp_deck) = (game.view().own_deck_len, game.view().opp_deck_len);
        game.act(play(ARCHER));
        assert_eq!(game.resolve_shuffles(), 2);
        let view = game.view();
        assert_eq!(view.own_hand.len(), 5);
        assert_eq!(view.opp_hand_len, 3);
        assert_eq!(view.own_deck_len, own_deck + 2 - 5);
        assert_eq!(view.opp_deck_len, opp_deck + 4 - 3);
        assert_eq!(view.own_discard, [id(ARCHER)]);
    }

    #[test]
    fn ariana_draws_to_five_or_to_eight_when_every_friendly_creature_is_rocket() {
        let mixed = {
            let mut b = [SettledBoardSlot::default(); MAX_BOARD_SLOTS];
            b[0] = slot(TAROUNTULA);
            b[1] = slot("Toxel");
            b[OPP] = slot("Mega Kangaskhan ex");
            b
        };
        let all_rocket = {
            let mut b = mixed;
            b[1] = slot(MURKROW);
            b
        };
        let run = |board: &[SettledBoardSlot<'_>; MAX_BOARD_SLOTS], hand: &[Card]| {
            let mut game = Game::new(board, hand, &[]);
            let playable = game.legal(play(ARIANA));
            if playable {
                game.act(play(ARIANA));
            }
            (playable, game.view().own_hand.len())
        };
        let with_extras = |n: usize| {
            let mut hand = vec![card(ARIANA)];
            hand.resize(n + 1, card("Grass Energy"));
            hand
        };
        assert_eq!(run(&mixed, &with_extras(1)), (true, 5));
        // Only the user's own creatures matter: the non-Rocket opposing Active is ignored.
        assert_eq!(run(&all_rocket, &with_extras(1)), (true, 8));
        assert_eq!(run(&mixed, &with_extras(5)), (false, 6));
        assert_eq!(run(&all_rocket, &with_extras(5)), (true, 8));
        assert_eq!(run(&all_rocket, &with_extras(7)), (true, 8));
        assert_eq!(run(&all_rocket, &with_extras(8)), (false, 9));
    }

    #[test]
    fn giovanni_swaps_rocket_actives_then_drags_up_the_chosen_opposing_bench() {
        let base = {
            let mut b = [SettledBoardSlot::default(); MAX_BOARD_SLOTS];
            b[0] = slot(TAROUNTULA);
            b[1] = slot("Toxel");
            b[2] = slot(MURKROW);
            b[OPP] = slot("Mega Kangaskhan ex");
            b[OPP + 1] = slot("Toxel");
            b[OPP + 2] = slot(TAROUNTULA);
            b
        };
        let hand = [card(GIOVANNI)];
        let mut game = Game::new(&base, &hand, &[]);
        game.act(play(GIOVANNI));
        assert_eq!(
            game.view().legal_actions,
            [Action::ChooseSlot { slot: 2 }],
            "only the Benched Rocket creature may come up"
        );
        game.act(Action::ChooseSlot { slot: 2 });
        let opp_choices = game.view().legal_actions;
        assert_eq!(opp_choices.len(), 2);
        game.act(Action::ChooseSlot {
            slot: (OPP + 2) as u8,
        });
        assert_eq!(game.root(0), Some(id(MURKROW)));
        assert_eq!(game.root(2), Some(id(TAROUNTULA)));
        assert_eq!(game.root(OPP), Some(id(TAROUNTULA)));
        assert_eq!(game.root(OPP + 2), Some(id("Mega Kangaskhan ex")));

        // Without an opposing Bench, only the friendly swap happens.
        let mut lone = base;
        lone[OPP + 1] = SettledBoardSlot::default();
        lone[OPP + 2] = SettledBoardSlot::default();
        let mut game = Game::new(&lone, &hand, &[]);
        game.act(play(GIOVANNI));
        game.act(Action::ChooseSlot { slot: 2 });
        assert_eq!(game.root(0), Some(id(MURKROW)));
        assert_eq!(game.root(OPP), Some(id("Mega Kangaskhan ex")));
        assert_eq!(game.view().own_discard, [id(GIOVANNI)]);

        let mut non_rocket_active = base;
        non_rocket_active[0] = slot("Toxel");
        let mut no_rocket_bench = base;
        no_rocket_bench[2] = SettledBoardSlot::default();
        for board in [non_rocket_active, no_rocket_bench] {
            assert!(!Game::new(&board, &hand, &[]).legal(play(GIOVANNI)));
        }
    }

    #[test]
    fn proton_opens_on_turn_one_and_fetches_up_to_three_basic_rockets() {
        let mut board = [SettledBoardSlot::default(); MAX_BOARD_SLOTS];
        board[0] = slot("Toxel");
        board[OPP] = slot("Mega Kangaskhan ex");
        let deck_top = [
            card(TAROUNTULA),
            card(SPIDOPS),
            card("Toxel"),
            card(ARTICUNO),
            card(MURKROW),
            card(MEWTWO),
        ];
        let hand = [card(PROTON), card(ARIANA)];
        let mut game = Game::with(
            &board,
            &Setup {
                hand: &hand,
                deck_top: &deck_top,
                first_turn: true,
                ..Setup::default()
            },
        );
        assert!(!game.legal(play(ARIANA)), "ordinary Supporters stay banned");
        game.act(play(PROTON));
        let legal = game.view().legal_actions;
        for name in [TAROUNTULA, ARTICUNO, MURKROW, MEWTWO] {
            assert!(legal.contains(&choose(name)), "{name}");
        }
        for name in [SPIDOPS, "Toxel", "Psychic Energy"] {
            assert!(!legal.contains(&choose(name)), "{name}");
        }
        game.act(choose(MEWTWO));
        game.act(choose(ARTICUNO));
        game.act(choose(TAROUNTULA));
        assert_eq!(game.resolve_shuffles(), 1);
        let mut hand = game.view().own_hand;
        hand.sort();
        let mut expected = vec![id(ARIANA), id(MEWTWO), id(ARTICUNO), id(TAROUNTULA)];
        expected.sort();
        assert_eq!(hand, expected);
    }

    #[test]
    fn articuno_shields_basic_rockets_from_attack_effects_but_not_damage() {
        // P0's Munkidori deals 60 and Confuses; P1 runs Articuno.
        let energy = [card("Psychic Energy"); 2];
        let spidops_under = [card(TAROUNTULA)];
        let cases = [
            (slot(ARTICUNO), true),
            (slot(MURKROW), true),
            (
                SettledBoardSlot {
                    under_evolutions: &spidops_under,
                    ..slot(SPIDOPS)
                },
                false,
            ),
            (slot("Munkidori"), false),
        ];
        for (defender, shielded) in cases {
            let mut board = [SettledBoardSlot::default(); MAX_BOARD_SLOTS];
            board[0] = SettledBoardSlot {
                attached_energy: &energy,
                ..slot("Munkidori")
            };
            board[OPP] = defender;
            if defender.root != Some(card(ARTICUNO)) {
                board[OPP + 1] = slot(ARTICUNO);
            }
            let mut game = Game::new(&board, &[], &[]);
            game.act(Action::Attack { attack_idx: 0 });
            let view = game.view();
            let target = view.board[OPP].as_ref().unwrap();
            assert_eq!(target.damage, 60);
            assert_eq!(
                target.special_conditions & COND_CONFUSED == 0,
                shielded,
                "{:?}",
                defender.root
            );
        }

        // Without Articuno in play, the same Basic Rocket defender is Confused.
        let mut board = [SettledBoardSlot::default(); MAX_BOARD_SLOTS];
        board[0] = SettledBoardSlot {
            attached_energy: &energy,
            ..slot("Munkidori")
        };
        board[OPP] = slot(MURKROW);
        let mut game = Game::new(&board, &[], &[]);
        game.act(Action::Attack { attack_idx: 0 });
        assert_ne!(
            game.view().board[OPP].as_ref().unwrap().special_conditions & COND_CONFUSED,
            0
        );
    }

    #[test]
    fn dark_frost_doubles_only_with_a_team_rocket_energy_attached() {
        // No Team Rocket Energy card is registered yet; a test-only fixture marks Fire Energy.
        fn mark_fire_energy(defs: &mut [CardDef]) {
            defs[id("Fire Energy").0 as usize].trait_mask = TRAIT_TEAM_ROCKET;
        }
        let energy = [
            card("Water Energy"),
            card("Fire Energy"),
            card("Grass Energy"),
        ];
        let mut board = [SettledBoardSlot::default(); MAX_BOARD_SLOTS];
        board[0] = SettledBoardSlot {
            attached_energy: &energy,
            ..slot(ARTICUNO)
        };
        board[OPP] = slot("Mega Kangaskhan ex");
        for (patch, damage) in [
            (None, 60),
            (Some(mark_fire_energy as fn(&mut [CardDef])), 120),
        ] {
            let mut game = Game::with(
                &board,
                &Setup {
                    patch,
                    ..Setup::default()
                },
            );
            game.act(Action::Attack { attack_idx: 0 });
            assert_eq!(game.damage(OPP), damage);
        }
    }

    #[test]
    fn mewtwo_needs_four_friendly_rockets_and_erasure_ball_scales_with_bench_discards() {
        let psychic = [card("Psychic Energy"); 3];
        let grass = [card("Grass Energy")];
        let pair = [card("Fire Energy"), card("Water Energy")];
        let spidops_under = [card(TAROUNTULA)];
        let mut board = [SettledBoardSlot::default(); MAX_BOARD_SLOTS];
        board[0] = SettledBoardSlot {
            attached_energy: &psychic,
            ..slot(MEWTWO)
        };
        board[1] = SettledBoardSlot {
            attached_energy: &grass,
            ..slot(TAROUNTULA)
        };
        board[2] = SettledBoardSlot {
            attached_energy: &pair,
            under_evolutions: &spidops_under,
            ..slot(SPIDOPS)
        };
        board[3] = slot("Toxel");
        board[OPP] = slot("Mega Kangaskhan ex");
        board[OPP + 1] = slot(TAROUNTULA);
        let attack = Action::Attack { attack_idx: 0 };
        // Three friendly Rockets (Mewtwo included) plus an opposing one: still locked.
        assert!(!Game::new(&board, &[], &[]).legal(attack));

        board[4] = slot(MURKROW);
        let mut game = Game::new(&board, &[], &[]);
        assert!(game.legal(attack));
        game.act(attack);
        let legal = game.view().legal_actions;
        assert!(legal.contains(&Action::Done));
        assert!(legal.contains(&Action::ChooseSlot { slot: 1 }));
        assert!(legal.contains(&Action::ChooseSlot { slot: 2 }));
        assert!(
            !legal.contains(&Action::ChooseSlot { slot: 0 }),
            "Active is excluded"
        );
        game.act(Action::ChooseSlot { slot: 2 });
        game.act(choose("Fire Energy"));
        game.act(Action::ChooseSlot { slot: 1 });
        let view = game.view();
        assert_eq!(view.board[OPP].as_ref().unwrap().damage, 280);
        assert_eq!(view.board[0].as_ref().unwrap().attached_energy.len(), 3);
        assert!(view.board[1].as_ref().unwrap().attached_energy.is_empty());
        assert_eq!(
            view.board[2].as_ref().unwrap().attached_energy,
            [id("Water Energy")]
        );
        let mut discard = view.own_discard;
        discard.sort();
        let mut expected = vec![id("Fire Energy"), id("Grass Energy")];
        expected.sort();
        assert_eq!(discard, expected);

        let mut game = Game::new(&board, &[], &[]);
        game.act(attack);
        game.act(Action::Done);
        assert_eq!(game.damage(OPP), 160);
        assert!(game.view().own_discard.is_empty());
    }

    #[test]
    fn gemstone_mimicry_copies_a_chosen_tera_attack_and_whiffs_otherwise() {
        let energy = [card("Psychic Energy"), card("Grass Energy")];
        let dragapult_under = [card("Dreepy"), card("Drakloak")];
        let mut board = [SettledBoardSlot::default(); MAX_BOARD_SLOTS];
        board[0] = SettledBoardSlot {
            attached_energy: &energy,
            ..slot(MIMIKYU)
        };
        board[OPP] = SettledBoardSlot {
            under_evolutions: &dragapult_under,
            ..slot("Dragapult ex")
        };
        let attack = Action::Attack { attack_idx: 0 };
        for (copied, damage) in [(0, 70), (1, 200)] {
            let mut game = Game::new(&board, &[], &[]);
            game.act(attack);
            let legal = game.view().legal_actions;
            assert_eq!(
                legal,
                [
                    Action::ChooseCount { count: 0 },
                    Action::ChooseCount { count: 1 }
                ]
            );
            game.act(Action::ChooseCount { count: copied });
            assert_eq!(game.damage(OPP), damage);
        }

        board[OPP] = slot("Mega Kangaskhan ex");
        let mut game = Game::new(&board, &[], &[]);
        game.act(attack);
        assert_eq!(game.damage(OPP), 0);
        assert_eq!(game.view().active_seat, Seat::P1);
    }

    #[test]
    fn deceit_fetches_one_supporter_from_the_deck() {
        let energy = [card("Psychic Energy")];
        let mut board = [SettledBoardSlot::default(); MAX_BOARD_SLOTS];
        board[0] = SettledBoardSlot {
            attached_energy: &energy,
            ..slot(MURKROW)
        };
        board[OPP] = slot("Mega Kangaskhan ex");
        let deck_top = [card("Ultra Ball"), card(ARCHER), card("Boss's Orders")];
        let mut game = Game::with(
            &board,
            &Setup {
                deck_top: &deck_top,
                ..Setup::default()
            },
        );
        game.act(Action::Attack { attack_idx: 0 });
        let legal = game.view().legal_actions;
        assert!(legal.contains(&choose(ARCHER)) && legal.contains(&choose("Boss's Orders")));
        assert!(!legal.contains(&choose("Ultra Ball")));
        game.act(choose("Boss's Orders"));
        assert_eq!(game.resolve_shuffles(), 1);
        let view = game.view();
        assert_eq!(view.own_hand, [id("Boss's Orders")]);
        assert_eq!(view.board[OPP].as_ref().unwrap().damage, 0);
    }

    #[test]
    fn torment_locks_only_the_chosen_attack_during_the_next_opposing_turn() {
        let darkness = [card("Darkness Energy"), card("Psychic Energy")];
        let opp_energy = [card("Psychic Energy")];
        let dragapult_under = [card("Dreepy"), card("Drakloak")];
        let mut board = [SettledBoardSlot::default(); MAX_BOARD_SLOTS];
        board[0] = SettledBoardSlot {
            attached_energy: &darkness,
            ..slot(MURKROW)
        };
        board[OPP] = SettledBoardSlot {
            attached_energy: &opp_energy,
            under_evolutions: &dragapult_under,
            ..slot("Dragapult ex")
        };
        for (locked, jet_headbutt_open) in [(0u8, false), (1, true)] {
            let mut game = Game::new(&board, &[], &[]);
            game.act(Action::Attack { attack_idx: 1 });
            assert_eq!(game.damage(OPP), 30);
            game.act(Action::ChooseCount { count: locked });
            game.resolve_shuffles();
            assert_eq!(game.view().active_seat, Seat::P1);
            let opp_legal = game.opp_view().legal_actions;
            assert_eq!(
                opp_legal.contains(&Action::Attack { attack_idx: 0 }),
                jet_headbutt_open
            );
        }
    }

    #[test]
    fn rocket_feathers_scales_with_discarded_rocket_supporters_and_hammer_in_is_flat() {
        let energy = [
            card("Darkness Energy"),
            card("Psychic Energy"),
            card("Psychic Energy"),
        ];
        let under = [card(MURKROW)];
        let mut board = [SettledBoardSlot::default(); MAX_BOARD_SLOTS];
        board[0] = SettledBoardSlot {
            attached_energy: &energy,
            under_evolutions: &under,
            ..slot(HONCHKROW)
        };
        board[OPP] = slot("Mega Kangaskhan ex");
        let hand = [
            card(ARCHER),
            card(ARIANA),
            card("Boss's Orders"),
            card("Grass Energy"),
        ];
        let mut game = Game::new(&board, &hand, &[]);
        game.act(Action::Attack { attack_idx: 0 });
        let legal = game.view().legal_actions;
        assert!(legal.contains(&choose(ARCHER)) && legal.contains(&choose(ARIANA)));
        assert!(!legal.contains(&choose("Boss's Orders")));
        assert!(!legal.contains(&choose("Grass Energy")));
        game.act(choose(ARCHER));
        game.act(choose(ARIANA));
        // Two other hand cards remain, so the optional pick waits for an explicit stop.
        game.act(Action::Done);
        let view = game.view();
        assert_eq!(view.board[OPP].as_ref().unwrap().damage, 120);
        let mut discard = view.own_discard;
        discard.sort();
        let mut expected = vec![id(ARCHER), id(ARIANA)];
        expected.sort();
        assert_eq!(discard, expected);

        let mut game = Game::new(&board, &hand, &[]);
        game.act(Action::Attack { attack_idx: 0 });
        game.act(Action::Done);
        assert_eq!(game.damage(OPP), 0);
        assert_eq!(game.view().own_hand.len(), 4);

        let mut game = Game::new(&board, &hand, &[]);
        game.act(Action::Attack { attack_idx: 1 });
        assert_eq!(game.damage(OPP), 100);
    }
}
