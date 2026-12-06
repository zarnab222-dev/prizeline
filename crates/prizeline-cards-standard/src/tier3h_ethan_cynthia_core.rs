//! Independently verified Standard printings for the Wave 3h shard (Ethan / Cynthia Core).
//!
//! Blocked on `prizeline-core` primitives (not authored, no approximation):
//! - Ethan's Quilava (DRI/33): its ability searches for one specific Supporter by card name.
//!   That Supporter carries no trait bit, so no `CardFilter` selects it. Missing:
//!   `CardFilter::HasSpecies(u16)` (zone-card name/species match).
//! - Ethan's Typhlosion (DRI/34): its first attack scales by copies of that same Supporter in the
//!   discard pile. Missing: the same `CardFilter::HasSpecies(u16)`, used through
//!   `DamageScale::ZoneCount`. It also evolves from the blocked Quilava.
//! - Victini (SSP/21): its passive boosts attacks by the owner's Evolution creatures of one element.
//!   Missing: `PassiveEffect::DamageBoostForBoardFilter { filter, amount }`, or an element plus
//!   Evolution variant of `DamageBoostForTrait`.
//! - Cynthia's Gible (DRI/102): its attack applies Weakness but ignores Resistance. Missing: an
//!   active-damage instruction that bypasses only Resistance. `DealRawActiveDamage` drops both.
//!   Cynthia's Gabite (DRI/103) and Cynthia's Garchomp ex (DRI/104) sit on top of Gible, so their
//!   evolution bases cannot resolve.
//! - Cynthia's Spiritomb (DRI/129): its attack scales by the damage counters summed over the
//!   owner's Benched creatures with a trait, and ignores only Weakness. Missing:
//!   `DamageScale::BoardDamageCounters(RelSeat, BoardFilter)` and a Weakness-only bypass.

use crate::{
    CardProvenance, CardVerificationStatus, PrintingAlias, StandardCardEntry,
    author::{CardDraft, attack, plain_attack},
    traits::{TRAIT_CYNTHIA, TRAIT_ETHAN},
};
use prizeline_core::{CardFilter, EffectKind, Element, EnergyCost, PassiveEffect, RelSeat::Actor};
use prizeline_dsl::{
    BuildError, CardSupertype, CreatureStage, EffectCategory as Effect, ElementType, RulingRef,
};

const fn verified(source: &'static str, note: &'static str) -> CardProvenance {
    CardProvenance {
        status: CardVerificationStatus::Verified,
        ruling: RulingRef { source, note },
    }
}

#[allow(clippy::too_many_arguments)]
const fn creature(
    name: &'static str,
    set: &'static str,
    number: &'static str,
    stage: CreatureStage,
    element: ElementType,
    hp: u16,
    trait_mask: u32,
    categories: &'static [Effect],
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
        trait_mask,
        has_rule_box: false,
        is_ace_spec: false,
        is_tera: false,
        categories,
        provenance,
    }
}

pub const ENTRIES: &[StandardCardEntry] = &[
    creature(
        "Ethan's Cyndaquil",
        "DRI",
        "32",
        CreatureStage::Basic,
        ElementType::Fire,
        70,
        TRAIT_ETHAN,
        &[Effect::ActiveAttackDamage, Effect::EnergyRemoval],
        verified(
            "https://limitlesstcg.com/cards/DRI/32",
            "Ethan-trait Basic. Its single attack hits the defending Active for 30, then the attacker puts one of its own attached Energy cards in the discard pile.",
        ),
    ),
    creature(
        "Ethan's Pichu",
        "DRI",
        "71",
        CreatureStage::Basic,
        ElementType::Lightning,
        30,
        TRAIT_ETHAN,
        &[Effect::ActiveAttackDamage, Effect::DrawCards],
        verified(
            "https://limitlesstcg.com/cards/DRI/71",
            "Ethan-trait Basic with zero Retreat. Its attack costs no Energy, hits for 30, then draws one card.",
        ),
    ),
    creature(
        "Cynthia's Roselia",
        "DRI",
        "7",
        CreatureStage::Basic,
        ElementType::Grass,
        70,
        TRAIT_CYNTHIA,
        &[Effect::ActiveAttackDamage],
        verified(
            "https://limitlesstcg.com/cards/DRI/7",
            "Cynthia-trait Basic whose only attack is a one-Colorless hit for 20.",
        ),
    ),
    creature(
        "Cynthia's Roserade",
        "DRI",
        "8",
        CreatureStage::Stage1,
        ElementType::Grass,
        130,
        TRAIT_CYNTHIA,
        &[Effect::ContinuousStatModifier, Effect::ActiveAttackDamage],
        verified(
            "https://limitlesstcg.com/cards/DRI/8",
            "Evolves from Cynthia's Roselia. While it is in play and its Ability is active, attacks by the owner's Cynthia-trait creatures, itself included, add 30 against the opposing Active before Weakness and Resistance. Each copy adds its own 30. The attack hits for 80. Equivalent printing: https://limitlesstcg.com/cards/DRI/184.",
        ),
    ),
    creature(
        "Frillish",
        "WHT",
        "44",
        CreatureStage::Basic,
        ElementType::Psychic,
        80,
        0,
        &[Effect::ActiveAttackDamage, Effect::PlayRestrictionLock],
        verified(
            "https://limitlesstcg.com/cards/WHT/44",
            "Its attack hits for 20 and stops the opponent from playing Item cards from hand during their next turn. Printed Fighting resistance is -30. Equivalent printing: https://limitlesstcg.com/cards/WHT/126.",
        ),
    ),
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
    alias("DRI", "184", "DRI", "8"),
    alias("WHT", "126", "WHT", "44"),
];

pub fn author_card(entry: &StandardCardEntry) -> Option<Result<CardDraft, BuildError>> {
    use Element::{Darkness, Fighting, Fire, Grass, Psychic, Water};

    let build = || -> Result<Option<CardDraft>, BuildError> {
        let draft = match (entry.canonical_set, entry.canonical_number) {
            ("DRI", "32") => CardDraft {
                weakness: Some(Water),
                retreat: 1,
                attacks: vec![attack(EnergyCost::single(Fire, 1, 0), 30, |b| {
                    b.deal_active_damage(30).move_host_energy(
                        1,
                        1,
                        CardFilter::AnyEnergy,
                        false,
                        false,
                    );
                })?],
                ..CardDraft::default()
            },
            ("DRI", "71") => CardDraft {
                weakness: Some(Fighting),
                retreat: 0,
                attacks: vec![attack(EnergyCost::FREE, 30, |b| {
                    b.deal_active_damage(30).draw(Actor, 1);
                })?],
                ..CardDraft::default()
            },
            ("DRI", "7") => CardDraft {
                weakness: Some(Fire),
                retreat: 1,
                attacks: vec![plain_attack(EnergyCost::colorless(1), 20)?],
                ..CardDraft::default()
            },
            ("DRI", "8") => CardDraft {
                weakness: Some(Fire),
                retreat: 1,
                evolves_from: Some("Cynthia's Roselia"),
                passive: PassiveEffect::DamageBoostForTrait {
                    trait_mask: TRAIT_CYNTHIA,
                    amount: 30,
                },
                attacks: vec![plain_attack(EnergyCost::single(Grass, 1, 2), 80)?],
                ..CardDraft::default()
            },
            ("WHT", "44") => CardDraft {
                weakness: Some(Darkness),
                resistance: Some(Fighting),
                retreat: 3,
                attacks: vec![attack(EnergyCost::single(Psychic, 1, 0), 20, |b| {
                    b.deal_active_damage(20)
                        .add_seat_lock(EffectKind::ItemLock, 2);
                })?],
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
        PrintingId, all_standard_cards, compile_standard_card_pool,
        parse_and_validate_standard_deck, resolve_printing,
        worlds_2026::{card_def_id, resolved_deck_def_ids},
    };
    use prizeline_core::{
        Action, CardDefId, FormatConfig, Instr, MAX_BOARD_SLOTS, MatchSpec, MatchState, Phase,
        PlayerView, Seat, SettledBoardSlot, SettledMainSnapshot, Stage, Supertype, active_slot,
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

    struct Game {
        spec: MatchSpec,
        state: MatchState,
    }

    impl Game {
        fn new(board: &[SettledBoardSlot<'_>; MAX_BOARD_SLOTS]) -> Self {
            Self::with_zones(board, &[], &[], &[])
        }

        /// `hand` is P0's hand; `opp_hand` is P1's hand. Decks are filled with Psychic Energy
        /// after `deck_top`.
        fn with_zones(
            board: &[SettledBoardSlot<'_>; MAX_BOARD_SLOTS],
            deck_top: &[(CardDefId, i32)],
            hand: &[(CardDefId, i32)],
            opp_hand: &[(CardDefId, i32)],
        ) -> Self {
            let filler = card("Psychic Energy");
            let prize_cards = [filler; 6];
            let hands = [hand, opp_hand];
            let prizes = [&prize_cards[..], &prize_cards[..]];
            let deck = |seat: Seat, slots: &[SettledBoardSlot<'_>], top: &[(CardDefId, i32)]| {
                let seat = seat as usize;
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
                    60 - in_play.len() - prizes[seat].len() - hands[seat].len(),
                    filler,
                );
                let defs = in_play
                    .iter()
                    .chain(prizes[seat])
                    .chain(hands[seat])
                    .chain(&pile)
                    .map(|&(def, _)| def)
                    .collect::<Vec<_>>();
                (defs, pile)
            };
            let (p0, pile0) = deck(Seat::P0, &board[..OPP_ACTIVE], deck_top);
            let (p1, pile1) = deck(Seat::P1, &board[OPP_ACTIVE..], &[]);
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
                discard: [&[]; 2],
                lost: [&[]; 2],
                deck: [&pile0, &pile1],
                prizes,
            };
            let (state, _) = MatchState::from_settled_main_snapshot(&spec, &snapshot).unwrap();
            Self { spec, state }
        }

        fn view(&self) -> PlayerView {
            self.state.player_view(&self.spec, Seat::P0)
        }

        fn act(&mut self, action: Action) {
            self.state.apply_action(&self.spec, action).unwrap();
            self.state.verify_invariants().unwrap();
        }

        fn opp_active_damage(&self) -> u16 {
            self.view().board[OPP_ACTIVE].as_ref().unwrap().damage
        }
    }

    #[test]
    fn verified_printings_and_aliases_resolve_and_build_a_standard_deck() {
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
            let printing = PrintingId::new(entry.canonical_set, entry.canonical_number);
            assert_eq!(
                resolve_printing(&printing),
                Some(id(entry.canonical_name).0 as usize)
            );
        }
        for alias in PRINTING_ALIASES {
            let target = ENTRIES
                .iter()
                .find(|e| {
                    (e.canonical_set, e.canonical_number)
                        == (alias.canonical_set, alias.canonical_number)
                })
                .unwrap();
            assert_eq!(
                resolve_printing(&PrintingId::new(alias.set, alias.number)),
                Some(id(target.canonical_name).0 as usize)
            );
            assert!(target.provenance.ruling.note.contains(&format!(
                "https://limitlesstcg.com/cards/{}/{}",
                alias.set, alias.number
            )));
        }
        let deck = parse_and_validate_standard_deck(
            "2 Cynthia's Roselia DRI 7\n1 Cynthia's Roserade DRI 8\n1 Cynthia's Roserade DRI 184\n\
             2 Ethan's Cyndaquil DRI 32\n1 Ethan's Pichu DRI 71\n2 Frillish WHT 44\n2 Frillish WHT 126\n\
             49 Grass Energy MEE 9",
        )
        .unwrap();
        let ids = resolved_deck_def_ids(&deck);
        assert_eq!(
            ids.iter()
                .filter(|&&d| d == id("Cynthia's Roserade"))
                .count(),
            2
        );
        assert_eq!(ids.iter().filter(|&&d| d == id("Frillish")).count(), 4);
        let pool = compile_standard_card_pool().unwrap();
        MatchSpec::with_programs(
            FormatConfig::STANDARD_2026_02,
            pool.card_defs,
            pool.programs,
            &ids,
            &ids,
        )
        .unwrap();
    }

    #[test]
    fn blocked_cards_are_not_registered_by_this_shard() {
        for (name, set, number) in [
            ("Ethan's Quilava", "DRI", "33"),
            ("Ethan's Typhlosion", "DRI", "34"),
            ("Victini", "SSP", "21"),
            ("Cynthia's Gible", "DRI", "102"),
            ("Cynthia's Gabite", "DRI", "103"),
            ("Cynthia's Garchomp ex", "DRI", "104"),
            ("Cynthia's Spiritomb", "DRI", "129"),
        ] {
            assert!(ENTRIES.iter().all(|e| e.canonical_name != name));
            assert!(
                ENTRIES
                    .iter()
                    .all(|e| (e.canonical_set, e.canonical_number) != (set, number))
            );
        }
    }

    #[test]
    fn compiled_stats_costs_and_programs_match_the_printings() {
        use Element::{Darkness, Fighting, Fire, Grass, Lightning, Psychic, Water};

        let pool = compile_standard_card_pool().unwrap();
        let def = |name| &pool.card_defs[id(name).0 as usize];
        for (name, stage, element, hp, weakness, resistance, retreat, traits, cost, damage) in [
            (
                "Ethan's Cyndaquil",
                Stage::Basic,
                Fire,
                70,
                Water,
                None,
                1,
                TRAIT_ETHAN,
                EnergyCost::single(Fire, 1, 0),
                30,
            ),
            (
                "Ethan's Pichu",
                Stage::Basic,
                Lightning,
                30,
                Fighting,
                None,
                0,
                TRAIT_ETHAN,
                EnergyCost::FREE,
                30,
            ),
            (
                "Cynthia's Roselia",
                Stage::Basic,
                Grass,
                70,
                Fire,
                None,
                1,
                TRAIT_CYNTHIA,
                EnergyCost::colorless(1),
                20,
            ),
            (
                "Cynthia's Roserade",
                Stage::Stage1,
                Grass,
                130,
                Fire,
                None,
                1,
                TRAIT_CYNTHIA,
                EnergyCost::single(Grass, 1, 2),
                80,
            ),
            (
                "Frillish",
                Stage::Basic,
                Psychic,
                80,
                Darkness,
                Some(Fighting),
                3,
                0,
                EnergyCost::single(Psychic, 1, 0),
                20,
            ),
        ] {
            let d = def(name);
            assert_eq!(d.supertype, Supertype::Creature, "{name}");
            assert_eq!(d.stage, Some(stage), "{name}");
            assert_eq!(d.element, element, "{name}");
            assert_eq!(d.hp, hp, "{name}");
            assert_eq!(d.weakness, Some(weakness), "{name}");
            assert_eq!(d.resistance, resistance, "{name}");
            assert_eq!(d.retreat_cost, retreat, "{name}");
            assert_eq!(d.trait_mask, traits, "{name}");
            assert_eq!(d.prize_value, 1, "{name}");
            assert!(!d.has_rule_box && !d.is_tera && !d.is_ace_spec, "{name}");
            assert!(d.ability.is_none() && d.trigger.is_none(), "{name}");
            let atk = d.attacks[0].unwrap();
            assert_eq!((atk.cost, atk.base_damage), (cost, damage), "{name}");
            assert!(d.attacks[1].is_none(), "{name}");
        }
        assert_eq!(
            def("Cynthia's Roserade").evolves_from_species,
            Some(def("Cynthia's Roselia").species_id)
        );
        assert_eq!(
            def("Cynthia's Roserade").passive,
            PassiveEffect::DamageBoostForTrait {
                trait_mask: TRAIT_CYNTHIA,
                amount: 30
            }
        );
        for name in [
            "Ethan's Cyndaquil",
            "Ethan's Pichu",
            "Cynthia's Roselia",
            "Frillish",
        ] {
            assert_eq!(def(name).passive, PassiveEffect::None, "{name}");
            assert!(def(name).evolves_from_species.is_none(), "{name}");
        }
        let instrs = |name| {
            pool.programs[def(name).attacks[0].unwrap().program.unwrap().0 as usize]
                .instrs
                .clone()
        };
        assert_eq!(
            instrs("Ethan's Cyndaquil"),
            [
                Instr::DealActiveDamage { base: 30 },
                Instr::MoveHostEnergy {
                    min: 1,
                    max: 1,
                    filter: CardFilter::AnyEnergy,
                    to_hand: false,
                    to_deck: false,
                },
                Instr::Halt,
            ]
        );
        assert_eq!(
            instrs("Frillish"),
            [
                Instr::DealActiveDamage { base: 20 },
                Instr::AddSeatLock {
                    kind: EffectKind::ItemLock,
                    turns_ahead: 2,
                },
                Instr::Halt,
            ]
        );
    }

    #[test]
    fn every_entry_compiles_verifies_and_renders_without_leaking_card_names() {
        let pool = compile_standard_card_pool().unwrap();
        for entry in ENTRIES {
            let def_id = id(entry.canonical_name);
            let def = &pool.card_defs[def_id.0 as usize];
            let text = &pool.card_text[def_id.0 as usize];
            assert!(!text.trim().is_empty(), "{}", entry.canonical_name);
            for other in all_standard_cards() {
                if other.is_basic_energy() || other.canonical_name == "Switch" {
                    continue;
                }
                assert!(
                    !text.contains(other.canonical_name),
                    "{}: rendered text leaks '{}'",
                    entry.canonical_name,
                    other.canonical_name
                );
            }
            for pid in def.attacks.iter().flatten().map(|a| a.program.unwrap()) {
                let program = &pool.programs[pid.0 as usize];
                verify_program(program).unwrap();
                assert!(!render_program_text(program).trim().is_empty());
            }
        }
    }

    #[test]
    fn ember_hits_for_30_and_discards_exactly_one_attached_energy() {
        let fire = Action::ChooseCardDef {
            def_id: id("Fire Energy"),
        };
        let psychic = Action::ChooseCardDef {
            def_id: id("Psychic Energy"),
        };
        let one = [card("Fire Energy")];
        let mut board = [SettledBoardSlot::default(); MAX_BOARD_SLOTS];
        board[0] = SettledBoardSlot {
            attached_energy: &one,
            ..basic("Ethan's Cyndaquil")
        };
        board[OPP_ACTIVE] = basic("Mega Kangaskhan ex");
        let mut game = Game::new(&board);
        game.act(Action::Attack { attack_idx: 0 });
        assert_eq!(game.opp_active_damage(), 30);
        // The discard is mandatory: the only answer is the attached card, never `Done`.
        assert_eq!(game.view().phase, Phase::AwaitPrompt);
        assert_eq!(game.view().legal_actions, [fire]);
        game.act(fire);
        let view = game.view();
        assert!(view.board[0].as_ref().unwrap().attached_energy.is_empty());
        assert_eq!(view.own_discard, [id("Fire Energy")]);
        assert_eq!(view.active_seat, Seat::P1);

        // With two distinct attached Energy the attacker picks which single card goes.
        let mixed = [card("Fire Energy"), card("Psychic Energy")];
        board[0].attached_energy = &mixed;
        let mut game = Game::new(&board);
        game.act(Action::Attack { attack_idx: 0 });
        let legal = game.view().legal_actions;
        assert_eq!(legal.len(), 2);
        assert!(legal.contains(&fire) && legal.contains(&psychic));
        game.act(psychic);
        let view = game.view();
        assert_eq!(
            view.board[0].as_ref().unwrap().attached_energy,
            [id("Fire Energy")]
        );
        assert_eq!(view.own_discard, [id("Psychic Energy")]);
        assert_eq!(view.board[OPP_ACTIVE].as_ref().unwrap().damage, 30);
        assert_eq!(view.active_seat, Seat::P1);

        // Two copies of the same Energy: still only one leaves.
        let double = [card("Fire Energy"); 2];
        board[0].attached_energy = &double;
        let mut game = Game::new(&board);
        game.act(Action::Attack { attack_idx: 0 });
        assert_eq!(game.view().legal_actions, [fire]);
        game.act(fire);
        let view = game.view();
        assert_eq!(
            view.board[0].as_ref().unwrap().attached_energy,
            [id("Fire Energy")]
        );
        assert_eq!(view.own_discard, [id("Fire Energy")]);
        assert_eq!(view.active_seat, Seat::P1);

        // No Energy attached: the attack is not legal.
        board[0].attached_energy = &[];
        let game = Game::new(&board);
        assert!(
            !game
                .view()
                .legal_actions
                .contains(&Action::Attack { attack_idx: 0 })
        );
    }

    #[test]
    fn zapping_draw_is_free_hits_for_30_and_draws_one() {
        let mut board = [SettledBoardSlot::default(); MAX_BOARD_SLOTS];
        board[0] = basic("Ethan's Pichu");
        board[OPP_ACTIVE] = basic("Mega Kangaskhan ex");
        let top = [card("Fire Energy"), card("Water Energy")];
        let mut game = Game::with_zones(&board, &top, &[], &[]);
        let deck = game.view().own_deck_len;
        assert!(
            game.view()
                .legal_actions
                .contains(&Action::Attack { attack_idx: 0 })
        );
        game.act(Action::Attack { attack_idx: 0 });
        assert_eq!(game.opp_active_damage(), 30);
        let view = game.view();
        assert_eq!(view.own_hand, [id("Fire Energy")]);
        assert_eq!(view.own_deck_len, deck - 1);
    }

    #[test]
    fn roselia_spike_sting_needs_one_energy_and_hits_for_20() {
        let mut board = [SettledBoardSlot::default(); MAX_BOARD_SLOTS];
        board[0] = basic("Cynthia's Roselia");
        board[OPP_ACTIVE] = basic("Mega Kangaskhan ex");
        let game = Game::new(&board);
        assert!(
            !game
                .view()
                .legal_actions
                .contains(&Action::Attack { attack_idx: 0 })
        );
        let energy = [card("Psychic Energy")];
        board[0].attached_energy = &energy;
        let mut game = Game::new(&board);
        game.act(Action::Attack { attack_idx: 0 });
        assert_eq!(game.opp_active_damage(), 20);
    }

    #[test]
    fn roserade_boosts_each_cynthia_attacker_per_copy_before_weakness() {
        let energy = [card("Psychic Energy")];
        let mut board = [SettledBoardSlot::default(); MAX_BOARD_SLOTS];
        board[0] = SettledBoardSlot {
            attached_energy: &energy,
            ..basic("Cynthia's Roselia")
        };
        board[OPP_ACTIVE] = basic("Mega Kangaskhan ex");
        let roselia = [card("Cynthia's Roselia")];
        let roserade = SettledBoardSlot {
            under_evolutions: &roselia,
            ..basic("Cynthia's Roserade")
        };
        for (copies, expected) in [(0, 20), (1, 50), (2, 80)] {
            board[1..=2].fill(SettledBoardSlot::default());
            board[1..=copies].fill(roserade);
            let mut game = Game::new(&board);
            game.act(Action::Attack { attack_idx: 0 });
            assert_eq!(game.opp_active_damage(), expected, "{copies} Roserade");
        }

        // The bonus is applied before Weakness: Grass into a Grass-weak defender doubles 20 + 30.
        board[1] = roserade;
        board[2] = SettledBoardSlot::default();
        board[OPP_ACTIVE] = basic("Mega Sharpedo ex");
        board[OPP_ACTIVE + 1] = basic("Carvanha");
        let mut game = Game::new(&board);
        game.act(Action::Attack { attack_idx: 0 });
        assert_eq!(game.opp_active_damage(), (20 + 30) * 2);

        // Non-Cynthia attackers gain nothing.
        let fire = [card("Fire Energy")];
        board[0] = SettledBoardSlot {
            attached_energy: &fire,
            ..basic("Ethan's Cyndaquil")
        };
        board[OPP_ACTIVE] = basic("Mega Kangaskhan ex");
        board[OPP_ACTIVE + 1] = SettledBoardSlot::default();
        let mut game = Game::new(&board);
        game.act(Action::Attack { attack_idx: 0 });
        assert_eq!(game.opp_active_damage(), 30);
    }

    #[test]
    fn roserade_evolves_from_roselia_boosts_itself_and_yields_to_ability_lock() {
        let energy = [
            card("Grass Energy"),
            card("Psychic Energy"),
            card("Psychic Energy"),
        ];
        let hand = [card("Cynthia's Roserade")];
        let mut board = [SettledBoardSlot::default(); MAX_BOARD_SLOTS];
        board[0] = SettledBoardSlot {
            attached_energy: &energy,
            ..basic("Cynthia's Roselia")
        };
        board[1] = basic("Ethan's Cyndaquil");
        board[OPP_ACTIVE] = basic("Mega Kangaskhan ex");
        let mut game = Game::with_zones(&board, &[], &hand, &[]);
        let legal = game.view().legal_actions;
        assert!(!legal.contains(&Action::Evolve {
            def_id: id("Cynthia's Roserade"),
            slot: 1
        }));
        game.act(Action::Evolve {
            def_id: id("Cynthia's Roserade"),
            slot: 0,
        });
        let active = game.view().board[0].clone().unwrap();
        assert_eq!(active.root_def, Some(id("Cynthia's Roserade")));
        assert_eq!(active.under_evolutions, [id("Cynthia's Roselia")]);
        game.act(Action::Attack { attack_idx: 0 });
        assert_eq!(game.opp_active_damage(), 80 + 30);

        // Leaf Step needs a Grass Energy among its three.
        let off_color = [card("Psychic Energy"); 3];
        let evolved = SettledBoardSlot {
            attached_energy: &off_color,
            under_evolutions: &[(id("Cynthia's Roselia"), 0)],
            ..basic("Cynthia's Roserade")
        };
        board[0] = evolved;
        let game = Game::new(&board);
        assert!(
            !game
                .view()
                .legal_actions
                .contains(&Action::Attack { attack_idx: 0 })
        );

        // An opposing Active that strips the attacker's Abilities removes its self-boost.
        board[0] = SettledBoardSlot {
            attached_energy: &energy,
            ..evolved
        };
        board[OPP_ACTIVE] = basic("Flutter Mane");
        board[OPP_ACTIVE + 1] = basic("Carvanha");
        let mut game = Game::new(&board);
        assert_eq!(game.spec.card_defs[id("Flutter Mane").0 as usize].hp, 90);
        game.act(Action::Attack { attack_idx: 0 });
        // 80 + 30 would Knock Out the 90-HP defender; locked, only the printed 80 lands.
        assert_eq!(game.opp_active_damage(), 80);

        // Control: a Benched Roserade is outside the lock and still adds its 30.
        board[1] = SettledBoardSlot {
            attached_energy: &[],
            ..evolved
        };
        let mut game = Game::new(&board);
        game.act(Action::Attack { attack_idx: 0 });
        let view = game.view();
        assert_eq!(view.own_prizes_len, 5);
        assert!(view.opp_discard.contains(&id("Flutter Mane")));
    }

    #[test]
    fn oceanic_gloom_hits_for_20_and_item_locks_the_opponents_next_turn() {
        let energy = [card("Psychic Energy")];
        let mut board = [SettledBoardSlot::default(); MAX_BOARD_SLOTS];
        board[0] = SettledBoardSlot {
            attached_energy: &energy,
            ..basic("Frillish")
        };
        board[OPP_ACTIVE] = basic("Mega Kangaskhan ex");
        let opp_hand = [
            card("Tool Scrapper"),
            card("Ultra Ball"),
            card("Psychic Energy"),
        ];
        let mochi = [card("Binding Mochi")];
        board[1] = SettledBoardSlot {
            attached_tools: &mochi,
            ..basic("Cynthia's Roselia")
        };
        let mut game = Game::with_zones(&board, &[], &[], &opp_hand);
        game.act(Action::Attack { attack_idx: 0 });
        assert_eq!(
            game.state.player_view(&game.spec, Seat::P0).board[OPP_ACTIVE]
                .as_ref()
                .unwrap()
                .damage,
            20
        );
        while game.state.phase() == Phase::AwaitChance {
            game.state.apply_chance(&game.spec, 0).unwrap();
        }
        let opp = game.state.player_view(&game.spec, Seat::P1);
        assert_eq!(opp.active_seat, Seat::P1);
        assert_eq!(opp.phase, Phase::Main);
        for item in ["Tool Scrapper", "Ultra Ball"] {
            assert!(
                !opp.legal_actions
                    .contains(&Action::PlayTrainer { def_id: id(item) }),
                "{item} must be locked"
            );
        }
        // Only Items are locked: the Energy in hand can still be attached.
        assert!(opp.legal_actions.iter().any(
            |a| matches!(a, Action::AttachEnergy { def_id, .. } if *def_id == id("Psychic Energy"))
        ));

        // Control: without the attack the same Item is playable on that turn.
        let mut control = Game::with_zones(&board, &[], &[], &opp_hand);
        control.act(Action::EndTurn);
        while control.state.phase() == Phase::AwaitChance {
            control.state.apply_chance(&control.spec, 0).unwrap();
        }
        let opp = control.state.player_view(&control.spec, Seat::P1);
        assert!(opp.legal_actions.contains(&Action::PlayTrainer {
            def_id: id("Tool Scrapper")
        }));
    }
}
