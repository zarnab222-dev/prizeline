//! Independently verified Standard printings for Wave 4h (Azumarill / Slaking / Slowking).
//!
//! Authored: Marill (ASC 83, alias ASC 232), Slowpoke (SCR 57), Academy at Night (SFA 54).
//! The remaining Wave 4h printings stay unregistered until `prizeline-core` gains the
//! primitives (or the pre-evolutions) they need; see the Wave 4h hand-back for the list.

use crate::author::{CardDraft, ability, attack, cost_c, pick, plain_attack};
use crate::{CardProvenance, CardVerificationStatus, PrintingAlias, StandardCardEntry};
use prizeline_core::bytecode::HostLockKind;
use prizeline_core::{CardFilter, Condition, Element, EnergyCost, PickDest, PickZone, RelSeat};
use prizeline_dsl::{
    BuildError, CardSupertype, CreatureStage, EffectCategory, ElementType, RulingRef, TrainerKind,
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
        canonical_name: "Marill",
        canonical_set: "ASC",
        canonical_number: "83",
        element: Some(ElementType::Psychic),
        hp: 70,
        categories: &[
            EffectCategory::CoinFlipChance,
            EffectCategory::ActiveAttackDamage,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/ASC/83",
            "Hide costs one Colorless and deals no damage; on heads the user is shielded from opposing attack damage and attack effects through the next opposing turn. Flop costs Psychic plus Colorless for 20. Metal weakness, retreat 1.",
        ),
        ..BASIC
    },
    StandardCardEntry {
        canonical_name: "Slowpoke",
        canonical_set: "SCR",
        canonical_number: "57",
        element: Some(ElementType::Psychic),
        hp: 80,
        categories: &[
            EffectCategory::DiscardRecovery,
            EffectCategory::ActiveAttackDamage,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/SCR/57",
            "Dangle Tail costs one Colorless and returns exactly one Pokemon from the attacker's discard to hand when any is there. Tackle costs Psychic plus Colorless for 30. Darkness weakness, Fighting resistance, retreat 2.",
        ),
        ..BASIC
    },
    StandardCardEntry {
        canonical_name: "Academy at Night",
        canonical_set: "SFA",
        canonical_number: "54",
        supertype: CardSupertype::Trainer,
        stage: None,
        trainer_kind: Some(TrainerKind::Stadium),
        hp: 0,
        provenance: verified(
            "https://limitlesstcg.com/cards/SFA/54",
            "Stadium usable by whichever player is taking the turn, once in each of their turns: move one card of their choice from hand to the top of their own deck. Requires a non-empty hand; no shuffle.",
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

/// ASC 232 is the art-rare reprint of Marill with identical stats and attacks.
pub const PRINTING_ALIASES: &[PrintingAlias] = &[alias("ASC", "232", "ASC", "83")];

pub fn author_card(entry: &StandardCardEntry) -> Option<Result<CardDraft, BuildError>> {
    use Element::{Darkness, Fighting, Metal, Psychic};
    use RelSeat::Actor;

    let build = || -> Result<Option<CardDraft>, BuildError> {
        Ok(Some(match (entry.canonical_set, entry.canonical_number) {
            ("ASC", "83") => CardDraft {
                weakness: Some(Metal),
                retreat: 1,
                attacks: vec![
                    attack(cost_c(1), 0, |b| {
                        b.on_heads(|b| {
                            b.apply_host_lock(HostLockKind::PreventDamageAndEffects, 2);
                        });
                    })?,
                    plain_attack(EnergyCost::single(Psychic, 1, 1), 20)?,
                ],
                ..CardDraft::default()
            },
            ("SCR", "57") => CardDraft {
                weakness: Some(Darkness),
                resistance: Some(Fighting),
                retreat: 2,
                attacks: vec![
                    attack(cost_c(1), 0, |b| {
                        b.when(
                            Condition::HasZoneMatching {
                                seat: Actor,
                                zone: PickZone::Discard,
                                filter: CardFilter::AnyCreature,
                                min: 1,
                            },
                            |b| {
                                pick(
                                    b,
                                    PickZone::Discard,
                                    CardFilter::AnyCreature,
                                    1,
                                    1,
                                    PickDest::ActorHand,
                                    true,
                                );
                            },
                        );
                    })?,
                    plain_attack(EnergyCost::single(Psychic, 1, 1), 30)?,
                ],
                ..CardDraft::default()
            },
            ("SFA", "54") => CardDraft {
                stadium_ability: Some(ability(None, false, |b| {
                    b.precondition(Condition::HandNonEmpty(Actor));
                    pick(
                        b,
                        PickZone::Hand,
                        CardFilter::Any,
                        1,
                        1,
                        PickDest::ActorTopDeckOrdered,
                        false,
                    );
                })?),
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
        PrintingId, compile_standard_card_pool, parse_and_validate_standard_deck, resolve_printing,
        worlds_2026::card_def_id,
    };
    use prizeline_core::{
        Action, COND_CONFUSED, CardDefId, FormatConfig, MAX_BOARD_SLOTS, MatchSpec, MatchState,
        Phase, PlayerView, Seat, SettledBoardSlot, SettledMainSnapshot, Supertype,
        TrainerKind as CoreTrainerKind, active_slot,
    };
    use prizeline_dsl::{verify_program, verify_ruling_ref};

    const OPP: usize = active_slot(Seat::P1);
    const FIRST: Action = Action::Attack { attack_idx: 0 };
    const SECOND: Action = Action::Attack { attack_idx: 1 };
    type Card = (CardDefId, i32);
    type Board<'a> = [SettledBoardSlot<'a>; MAX_BOARD_SLOTS];

    fn card(name: &str) -> Card {
        (card_def_id(name).unwrap(), 0)
    }
    fn id(name: &str) -> CardDefId {
        card(name).0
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
        fn new(
            slots: &Board<'_>,
            hand: &[Card],
            discard: &[Card],
            stadium: Option<(&str, Seat)>,
        ) -> Self {
            let filler = card("Psychic Energy");
            let prizes = [filler; 6];
            let hands = [hand, &[]];
            let discards = [discard, &[]];
            let stadium_card = stadium.map(|(name, owner)| (card(name), owner));
            let mut decks = [Vec::new(), Vec::new()];
            let mut piles = [Vec::new(), Vec::new()];
            for (seat, side) in slots.chunks(OPP).enumerate() {
                let in_play = side.iter().flat_map(|s| {
                    s.root
                        .iter()
                        .chain(s.under_evolutions)
                        .chain(s.attached_energy)
                });
                let owned_stadium = stadium_card
                    .filter(|&(_, owner)| owner as usize == seat)
                    .map(|(c, _)| c);
                decks[seat].extend(
                    in_play
                        .chain(hands[seat])
                        .chain(&prizes)
                        .chain(discards[seat])
                        .chain(owned_stadium.iter())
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
                stadium: stadium_card.map(|(c, owner)| (c.0, c.1, owner)),
                stadium_partner: None,
                second_attack_only: false,
                board_slots: slots,
                hand: hands,
                discard: discards,
                prizes: [&prizes[..], &prizes[..]],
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
        fn view_of(&self, seat: Seat) -> PlayerView {
            self.state.player_view(&self.spec, seat)
        }
        fn view(&self) -> PlayerView {
            self.view_of(Seat::P0)
        }
        fn damage(&self, at: usize) -> u16 {
            self.view().board[at].as_ref().unwrap().damage
        }
    }

    #[test]
    fn printings_compile_verify_and_render_with_their_printed_stats() {
        use Element::{Colorless, Darkness, Fighting, Metal, Psychic};
        let pool = compile_standard_card_pool().unwrap();
        let creatures = [
            (
                "Marill",
                70,
                Metal,
                None,
                1,
                [cost_c(1), EnergyCost::single(Psychic, 1, 1)],
                [0, 20],
            ),
            (
                "Slowpoke",
                80,
                Darkness,
                Some(Fighting),
                2,
                [cost_c(1), EnergyCost::single(Psychic, 1, 1)],
                [0, 30],
            ),
        ];
        assert_eq!(ENTRIES.len(), creatures.len() + 1);
        for entry in ENTRIES {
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
            assert_eq!((def.prize_value, def.has_rule_box), (1, false));
            assert!(!def.is_ace_spec && !def.is_tera && def.trait_mask == 0);
            for pid in def
                .attacks
                .iter()
                .flatten()
                .filter_map(|a| a.program)
                .chain(def.stadium_ability.and_then(|a| a.program))
            {
                verify_program(&pool.programs[pid.0 as usize]).unwrap();
            }
        }
        for (entry, (name, hp, weakness, resistance, retreat, costs, damage)) in
            ENTRIES.iter().zip(creatures)
        {
            assert_eq!(entry.canonical_name, name);
            let def = &pool.card_defs[card(name).0.0 as usize];
            assert_eq!(def.supertype, Supertype::Creature);
            assert_eq!(def.stage, Some(prizeline_core::Stage::Basic));
            assert_eq!(def.evolves_from_species, None);
            assert_eq!(
                (
                    def.hp,
                    def.element,
                    def.weakness,
                    def.resistance,
                    def.retreat_cost
                ),
                (hp, Psychic, Some(weakness), resistance, retreat)
            );
            assert!(def.ability.is_none() && def.trigger.is_none());
            for (atk, (cost, dmg)) in def.attacks.iter().zip(costs.into_iter().zip(damage)) {
                let atk = atk.unwrap();
                assert_eq!((atk.cost, atk.base_damage), (cost, dmg));
                assert!(atk.program.is_some());
            }
            let text = &pool.card_text[card(name).0.0 as usize];
            assert!(text.contains(&format!("{hp} HP.")) && text.contains("Attack ["));
        }
        let academy = &pool.card_defs[id("Academy at Night").0 as usize];
        assert_eq!(academy.supertype, Supertype::Trainer);
        assert_eq!(academy.trainer_kind, Some(CoreTrainerKind::Stadium));
        assert_eq!(academy.element, Colorless);
        assert!(academy.trainer_program.is_none() && academy.attacks == [None, None]);
        let gym = academy.stadium_ability.unwrap();
        assert_eq!(gym.named_group_bit, None);
        assert!(gym.program.is_some() && !gym.requires_opp_ko_last_turn);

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
    fn printings_and_alias_enter_a_legal_deck_under_one_name_limit() {
        let deck = parse_and_validate_standard_deck(
            "2 Marill ASC 83\n2 Marill ASC 232\n4 Slowpoke SCR 57\n\
             2 Academy at Night SFA 54\n50 Psychic Energy MEE 5",
        )
        .unwrap();
        assert_eq!(deck.total_cards(), 60);
        let over = parse_and_validate_standard_deck(
            "3 Marill ASC 83\n2 Marill ASC 232\n55 Psychic Energy MEE 5",
        );
        assert!(over.is_err());
    }

    #[test]
    fn marill_hide_shields_damage_and_effects_only_on_heads_for_one_opposing_turn() {
        let energy = [card("Psychic Energy"); 2];
        let mut slots = board("Marill", &energy[..1]);
        slots[OPP] = slot("Munkidori", &energy);
        for heads in [false, true] {
            let mut game = Game::new(&slots, &[], &[], None);
            game.act(FIRST);
            game.flip(heads);
            assert_eq!(game.damage(OPP), 0);
            assert_eq!(game.state.active_seat(), Seat::P1);
            game.act(FIRST);
            assert_eq!(game.damage(0), if heads { 0 } else { 60 });
            assert_eq!(
                game.view().board[0].as_ref().unwrap().special_conditions,
                if heads { 0 } else { COND_CONFUSED }
            );
            if heads {
                game.act(Action::EndTurn);
                game.act(FIRST);
                assert_eq!(game.damage(0), 60);
                assert_eq!(
                    game.view().board[0].as_ref().unwrap().special_conditions,
                    COND_CONFUSED
                );
            }
        }
    }

    #[test]
    fn marill_flop_needs_psychic_and_hits_for_twenty() {
        let mixed = [card("Psychic Energy"), card("Fire Energy")];
        let fires = [card("Fire Energy"); 2];
        let off_type = Game::new(&board("Marill", &fires), &[], &[], None);
        let legal = off_type.view().legal_actions;
        assert!(legal.contains(&FIRST) && !legal.contains(&SECOND));
        let mut game = Game::new(&board("Marill", &mixed), &[], &[], None);
        game.act(SECOND);
        assert_eq!(game.damage(OPP), 20);
        assert_eq!(game.state.active_seat(), Seat::P1);
    }

    #[test]
    fn slowpoke_dangle_tail_returns_exactly_one_discarded_pokemon() {
        let energy = [card("Psychic Energy")];
        let slots = board("Slowpoke", &energy);
        let discard = [card("Fire Energy"), card("Marill"), card("Slowpoke")];
        let mut game = Game::new(&slots, &[], &discard, None);
        game.act(FIRST);
        let mut legal = game.view().legal_actions;
        legal.sort_by_key(|a| format!("{a:?}"));
        let mut expected = vec![
            Action::ChooseCardDef {
                def_id: id("Marill"),
            },
            Action::ChooseCardDef {
                def_id: id("Slowpoke"),
            },
        ];
        expected.sort_by_key(|a| format!("{a:?}"));
        assert_eq!(legal, expected);
        game.act(Action::ChooseCardDef {
            def_id: id("Marill"),
        });
        assert_eq!(game.damage(OPP), 0);
        assert_eq!(game.state.active_seat(), Seat::P1);
        let view = game.view();
        assert_eq!(view.own_hand, [id("Marill")]);
        let mut left = view.own_discard.clone();
        left.sort();
        let mut want = vec![id("Fire Energy"), id("Slowpoke")];
        want.sort();
        assert_eq!(left, want);

        let mut empty = Game::new(&slots, &[], &discard[..1], None);
        empty.act(FIRST);
        assert_eq!(empty.state.active_seat(), Seat::P1);
        assert!(empty.view().own_hand.is_empty());
        assert_eq!(empty.view().own_discard, [id("Fire Energy")]);
    }

    #[test]
    fn slowpoke_tackle_hits_for_thirty() {
        let energy = [card("Psychic Energy"), card("Fire Energy")];
        let mut game = Game::new(&board("Slowpoke", &energy), &[], &[], None);
        game.act(SECOND);
        assert_eq!(game.damage(OPP), 30);
    }

    #[test]
    fn academy_at_night_tops_one_hand_card_once_per_turn_for_each_player() {
        let energy = [card("Psychic Energy")];
        let slots = board("Slowpoke", &energy);
        let use_it = Action::USE_STADIUM_ABILITY;

        let no_hand = Game::new(&slots, &[], &[], Some(("Academy at Night", Seat::P1)));
        assert!(!no_hand.view().legal_actions.contains(&use_it));

        let hand = [card("Marill"), card("Fire Energy")];
        let mut game = Game::new(&slots, &hand, &[], Some(("Academy at Night", Seat::P1)));
        let deck_before = game.view().own_deck_len;
        assert!(game.view().legal_actions.contains(&use_it));
        game.act(use_it);
        let mut legal = game.view().legal_actions;
        legal.sort_by_key(|a| format!("{a:?}"));
        let mut expected = vec![
            Action::ChooseCardDef {
                def_id: id("Marill"),
            },
            Action::ChooseCardDef {
                def_id: id("Fire Energy"),
            },
        ];
        expected.sort_by_key(|a| format!("{a:?}"));
        assert_eq!(legal, expected);
        game.act(Action::ChooseCardDef {
            def_id: id("Marill"),
        });
        let view = game.view();
        assert_eq!(view.phase, Phase::Main);
        assert_eq!(view.own_hand, [id("Fire Energy")]);
        assert_eq!(view.own_deck_len, deck_before + 1);
        assert_eq!(view.own_deck_known_top, [id("Marill")]);
        assert!(!view.legal_actions.contains(&use_it));
        // The opponent cannot see which card went on top.
        assert!(game.view_of(Seat::P1).opp_deck_known_top.is_empty());

        // The opponent may use it once during their own turn as well.
        game.act(Action::EndTurn);
        assert_eq!(game.state.active_seat(), Seat::P1);
        let opp = game.view_of(Seat::P1);
        assert_eq!(opp.own_hand.len(), 1);
        assert!(opp.legal_actions.contains(&use_it));
        game.act(use_it);
        let opp_card = game.view_of(Seat::P1).own_hand[0];
        game.act(Action::ChooseCardDef { def_id: opp_card });
        let opp = game.view_of(Seat::P1);
        assert!(opp.own_hand.is_empty());
        assert_eq!(opp.own_deck_known_top, [opp_card]);
        assert!(!opp.legal_actions.contains(&use_it));

        // Back on our turn the topped card is the one drawn.
        game.act(Action::EndTurn);
        assert_eq!(game.state.active_seat(), Seat::P0);
        let mut hand_now = game.view().own_hand;
        hand_now.sort();
        let mut want = vec![id("Fire Energy"), id("Marill")];
        want.sort();
        assert_eq!(hand_now, want);
        assert!(game.view().legal_actions.contains(&use_it));
    }
}
