//! Verified Team Rocket printings from Destined Rivals and Ascended Heroes.

use crate::{
    CardProvenance, CardVerificationStatus, PrintingAlias, StandardCardEntry,
    author::{CardDraft, ability, attack, pick},
    traits::TRAIT_TEAM_ROCKET,
};
use prizeline_core::{
    BoardFilter, CardFilter, Condition, Element, EnergyCost, PickDest, PickZone, RelSeat,
    bytecode::DamageScale,
};
use prizeline_dsl::{
    BuildError, CardSupertype, CreatureStage, EffectCategory, ElementType, RulingRef,
};

const TAROUNTULA: &str = "Team Rocket's Tarountula";
const SPIDOPS: &str = "Team Rocket's Spidops";

const fn grass_pokemon(
    name: &'static str,
    number: &'static str,
    stage: CreatureStage,
    hp: u16,
    categories: &'static [EffectCategory],
    ruling: RulingRef,
) -> StandardCardEntry {
    StandardCardEntry {
        canonical_name: name,
        canonical_set: "DRI",
        canonical_number: number,
        supertype: CardSupertype::Creature,
        stage: Some(stage),
        trainer_kind: None,
        energy_kind: None,
        element: Some(ElementType::Grass),
        hp,
        prize_value: 1,
        trait_mask: TRAIT_TEAM_ROCKET,
        has_rule_box: false,
        is_ace_spec: false,
        is_tera: false,
        categories,
        provenance: CardProvenance {
            status: CardVerificationStatus::Verified,
            ruling,
        },
    }
}

pub const ENTRIES: &[StandardCardEntry] = &[
    grass_pokemon(
        TAROUNTULA,
        "19",
        CreatureStage::Basic,
        50,
        &[EffectCategory::ActiveAttackDamage],
        RulingRef {
            source: "https://limitlesstcg.com/cards/DRI/19",
            note: "Take Down hits the defender for 30 before type modifiers and the attacker for 10 recoil.",
        },
    ),
    grass_pokemon(
        SPIDOPS,
        "20",
        CreatureStage::Stage1,
        130,
        &[
            EffectCategory::DiscardRecovery,
            EffectCategory::ActiveAttackDamage,
        ],
        RulingRef {
            source: "https://limitlesstcg.com/cards/DRI/20",
            note: "Each copy can recover one Basic Energy onto itself per turn. Rocket Rush counts friendly Team Rocket creatures, including the attacker, at 30 damage apiece.",
        },
    ),
];

pub const PRINTING_ALIASES: &[PrintingAlias] = &[
    PrintingAlias {
        set: "ASC",
        number: "18",
        canonical_set: "DRI",
        canonical_number: "19",
    },
    PrintingAlias {
        set: "ASC",
        number: "19",
        canonical_set: "DRI",
        canonical_number: "20",
    },
    PrintingAlias {
        set: "DRI",
        number: "187",
        canonical_set: "DRI",
        canonical_number: "20",
    },
];

pub fn author_card(entry: &StandardCardEntry) -> Option<Result<CardDraft, BuildError>> {
    let build = || -> Result<Option<CardDraft>, BuildError> {
        let mut card = CardDraft {
            weakness: Some(Element::Fire),
            ..CardDraft::default()
        };
        match (entry.canonical_set, entry.canonical_number) {
            ("DRI", "19") => {
                card.retreat = 1;
                card.attacks
                    .push(attack(EnergyCost::single(Element::Grass, 1, 0), 30, |b| {
                        b.deal_active_damage(30).self_attack_damage(10);
                    })?);
            }
            ("DRI", "20") => {
                card.retreat = 2;
                card.evolves_from = Some(TAROUNTULA);
                card.ability = Some(ability(None, false, |b| {
                    b.precondition(Condition::HasZoneMatching {
                        seat: RelSeat::Actor,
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
                })?);
                card.attacks
                    .push(attack(EnergyCost::single(Element::Grass, 1, 1), 0, |b| {
                        b.deal_scaled_damage(
                            0,
                            30,
                            DamageScale::BoardCount(
                                RelSeat::Actor,
                                BoardFilter::HasTrait(TRAIT_TEAM_ROCKET),
                            ),
                            false,
                        );
                    })?);
            }
            _ => return Ok(None),
        }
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
        Action, CardDefId, FormatConfig, MAX_BOARD_SLOTS, MatchSpec, MatchState, PlayerView, Seat,
        SettledBoardSlot, SettledMainSnapshot, Stage, active_slot,
    };
    use prizeline_dsl::{verify_program, verify_ruling_ref};

    const OPP: usize = active_slot(Seat::P1);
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
            let filler = card("Psychic Energy");
            let prizes = [filler; 6];
            let hands = [hand, &[]];
            let discards = [discard, &[]];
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
                piles[seat].resize(60 - deck.len(), filler);
                deck.resize(60, filler.0);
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
                run_seed: 17,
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
                discard: discards,
                lost: [&[]; 2],
                deck: [&piles[0], &piles[1]],
                prizes: [&prizes; 2],
            };
            let (state, _) = MatchState::from_settled_main_snapshot(&spec, &snapshot).unwrap();
            Self { spec, state }
        }

        fn act(&mut self, action: Action) {
            self.state.apply_action(&self.spec, action).unwrap();
            self.state.verify_invariants().unwrap();
        }

        fn view(&self) -> PlayerView {
            self.state.player_view(&self.spec, Seat::P0)
        }
    }

    #[test]
    fn printings_compile_verify_and_render() {
        let pool = compile_standard_card_pool().unwrap();
        for (entry, stage, hp, retreat, extra_colorless) in [
            (&ENTRIES[0], Stage::Basic, 50, 1, 0),
            (&ENTRIES[1], Stage::Stage1, 130, 2, 1),
        ] {
            assert_eq!(entry.provenance.status, CardVerificationStatus::Verified);
            verify_ruling_ref(&entry.provenance.ruling).unwrap();
            let number = entry.canonical_number;
            assert_eq!(
                entry.provenance.ruling.source,
                format!("https://limitlesstcg.com/cards/DRI/{number}")
            );
            let idx = resolve_printing(&PrintingId::new("DRI", number)).unwrap();
            assert_eq!(idx, id(entry.canonical_name).0 as usize);
            let def = &pool.card_defs[idx];
            assert_eq!(
                (def.stage, def.element, def.hp),
                (Some(stage), Element::Grass, hp)
            );
            assert_eq!(
                (def.weakness, def.resistance, def.retreat_cost),
                (Some(Element::Fire), None, retreat)
            );
            assert_eq!(def.trait_mask, TRAIT_TEAM_ROCKET);
            assert_eq!(def.prize_value, 1);
            let atk = def.attacks[0].unwrap();
            assert!(def.attacks[1].is_none());
            assert_eq!(
                atk.cost,
                EnergyCost::single(Element::Grass, 1, extra_colorless)
            );
            verify_program(&pool.programs[atk.program.unwrap().0 as usize]).unwrap();
            let rendered = &pool.card_text[idx];
            match stage {
                Stage::Basic => {
                    assert!(def.ability.is_none());
                    assert!(rendered.contains("Deal 10 damage to this creature"));
                }
                _ => {
                    let ability = def.ability.unwrap();
                    assert_eq!(ability.named_group_bit, None);
                    verify_program(&pool.programs[ability.program.unwrap().0 as usize]).unwrap();
                    assert!(rendered.contains("attach it to this creature"));
                    assert!(rendered.contains("30 per creature with a trait"));
                }
            }
        }
        for (set, num, expected) in [
            ("ASC", "18", TAROUNTULA),
            ("ASC", "19", SPIDOPS),
            ("DRI", "187", SPIDOPS),
        ] {
            assert_eq!(
                resolve_printing(&PrintingId::new(set, num)),
                Some(id(expected).0 as usize)
            );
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
        let choose = |name| Action::ChooseCardDef { def_id: id(name) };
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
}
