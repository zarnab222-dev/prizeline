//! Independently verified Standard printings for the Wave 3f shard (Beedrill / Marnie's Grimmsnarl / Support).
//!
//! Kakuna (CRI/2), Beedrill ex (CRI/3) and Marnie's Grimmsnarl ex (DRI/136) are not authored:
//! Kakuna needs an unconditional "host takes N less attack damage" passive, Beedrill ex needs
//! Kakuna as its evolution base (and a two-species board count), and Grimmsnarl ex needs attack
//! damage restricted to the opponent's Benched slots. None of those primitives exist in core.

use crate::{
    CardProvenance, CardVerificationStatus, PrintingAlias, StandardCardEntry,
    author::{CardDraft, ability, attack, cost_c, pick, plain_attack, prog},
    traits::TRAIT_MARNIE,
};
use prizeline_core::{
    CardFilter, Condition, Element, EnergyCost, PickDest, PickZone, RelSeat::Actor,
    bytecode::HostLockKind,
};
use prizeline_dsl::{
    BuildError, CardSupertype, CreatureStage, EffectCategory as Effect, ElementType, RulingRef,
    TrainerKind,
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

const fn trainer(
    name: &'static str,
    set: &'static str,
    number: &'static str,
    kind: TrainerKind,
    is_ace_spec: bool,
    categories: &'static [Effect],
    provenance: CardProvenance,
) -> StandardCardEntry {
    StandardCardEntry {
        canonical_name: name,
        canonical_set: set,
        canonical_number: number,
        supertype: CardSupertype::Trainer,
        stage: None,
        trainer_kind: Some(kind),
        energy_kind: None,
        element: None,
        hp: 0,
        prize_value: 1,
        trait_mask: 0,
        has_rule_box: false,
        is_ace_spec,
        is_tera: false,
        categories,
        provenance,
    }
}

pub const ENTRIES: &[StandardCardEntry] = &[
    creature(
        "Weedle",
        "CRI",
        "1",
        CreatureStage::Basic,
        ElementType::Grass,
        50,
        0,
        &[Effect::CoinFlipChance, Effect::ActiveAttackDamage],
        verified(
            "https://limitlesstcg.com/cards/CRI/1",
            "Basic Grass, 50 HP, Fire Weakness, retreat 1. Its single-Grass attack flips one coin and deals 30 only on heads; tails deals nothing.",
        ),
    ),
    trainer(
        "Max Rod",
        "PRE",
        "116",
        TrainerKind::Item,
        true,
        &[Effect::DiscardRecovery],
        verified(
            "https://limitlesstcg.com/cards/PRE/116",
            "ACE SPEC Item (rarity line on the official database entry https://www.pokemon.com/us/pokemon-tcg/pokemon-cards/series/sv8pt5/116/). Return one to five cards from your discard pile to hand, each a Pokémon or a Basic Energy in any mix; unplayable without at least one such card.",
        ),
    ),
    creature(
        "Marnie's Impidimp",
        "DRI",
        "134",
        CreatureStage::Basic,
        ElementType::Darkness,
        70,
        TRAIT_MARNIE,
        &[Effect::DrawCards, Effect::ActiveAttackDamage],
        verified(
            "https://limitlesstcg.com/cards/DRI/134",
            "Basic Darkness with the Marnie trait, 70 HP, Grass Weakness, retreat 1. A one-Colorless attack draws one card with no damage; a one-Darkness attack deals 10.",
        ),
    ),
    creature(
        "Marnie's Morgrem",
        "DRI",
        "135",
        CreatureStage::Stage1,
        ElementType::Darkness,
        100,
        TRAIT_MARNIE,
        &[Effect::ActiveAttackDamage],
        verified(
            "https://limitlesstcg.com/cards/DRI/135",
            "Stage 1 from the Marnie-trait Impidimp, Darkness with the Marnie trait, 100 HP, Grass Weakness, retreat 1. Its two-Darkness attack deals a flat 60.",
        ),
    ),
    trainer(
        "Spikemuth Gym",
        "DRI",
        "169",
        TrainerKind::Stadium,
        false,
        &[Effect::DeckSearchAndShuffle],
        verified(
            "https://limitlesstcg.com/cards/DRI/169",
            "Stadium usable by whichever player is taking the turn, once in each of their turns: find up to one Marnie-trait Pokémon in the deck, show it, take it into hand, and randomize the deck.",
        ),
    ),
    creature(
        "Bulbasaur",
        "MEG",
        "1",
        CreatureStage::Basic,
        ElementType::Grass,
        80,
        0,
        &[Effect::ActiveAttackDamage, Effect::PlayRestrictionLock],
        verified(
            "https://limitlesstcg.com/cards/MEG/1",
            "Basic Grass, 80 HP, Fire Weakness, retreat 2. Its single-Grass attack deals 10 and stops the damaged defending Active from retreating through the opponent's following turn. Equivalent printing: https://limitlesstcg.com/cards/MEG/133.",
        ),
    ),
    creature(
        "Ivysaur",
        "MEG",
        "2",
        CreatureStage::Stage1,
        ElementType::Grass,
        110,
        0,
        &[Effect::ActiveAttackDamage],
        verified(
            "https://limitlesstcg.com/cards/MEG/2",
            "Stage 1 from Bulbasaur, Grass, 110 HP, Fire Weakness, retreat 3. Its two-Grass attack deals a flat 60. Equivalent printing: https://limitlesstcg.com/cards/MEG/134.",
        ),
    ),
    trainer(
        "Energy Search",
        "POR",
        "72",
        TrainerKind::Item,
        false,
        &[Effect::DeckSearchAndShuffle],
        verified(
            "https://limitlesstcg.com/cards/POR/72",
            "Item: find up to one Basic Energy in the deck, show it, take it into hand, then randomize the deck. Equivalent printing: https://limitlesstcg.com/cards/SVI/172.",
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
    alias("MEG", "133", "MEG", "1"),
    alias("MEG", "134", "MEG", "2"),
    alias("SVI", "172", "POR", "72"),
];

pub fn author_card(entry: &StandardCardEntry) -> Option<Result<CardDraft, BuildError>> {
    use Element::{Darkness, Fire, Grass};

    let build = || -> Result<Option<CardDraft>, BuildError> {
        let draft = match (entry.canonical_set, entry.canonical_number) {
            ("CRI", "1") => CardDraft {
                weakness: Some(Fire),
                retreat: 1,
                attacks: vec![attack(EnergyCost::single(Grass, 1, 0), 30, |b| {
                    b.on_heads(|b| {
                        b.deal_active_damage(30);
                    });
                })?],
                ..CardDraft::default()
            },
            ("PRE", "116") => CardDraft {
                trainer: Some(prog(|b| {
                    b.precondition(Condition::HasZoneMatching {
                        seat: Actor,
                        zone: PickZone::Discard,
                        filter: CardFilter::CreatureOrBasicEnergy,
                        min: 1,
                    });
                    pick(
                        b,
                        PickZone::Discard,
                        CardFilter::CreatureOrBasicEnergy,
                        1,
                        5,
                        PickDest::ActorHand,
                        true,
                    );
                })?),
                ..CardDraft::default()
            },
            ("DRI", "134") => CardDraft {
                weakness: Some(Grass),
                retreat: 1,
                attacks: vec![
                    attack(cost_c(1), 0, |b| {
                        b.draw(Actor, 1);
                    })?,
                    plain_attack(EnergyCost::single(Darkness, 1, 0), 10)?,
                ],
                ..CardDraft::default()
            },
            ("DRI", "135") => CardDraft {
                weakness: Some(Grass),
                retreat: 1,
                evolves_from: Some("Marnie's Impidimp"),
                attacks: vec![plain_attack(EnergyCost::single(Darkness, 2, 0), 60)?],
                ..CardDraft::default()
            },
            ("DRI", "169") => CardDraft {
                stadium_ability: Some(ability(None, false, |b| {
                    b.precondition(Condition::DeckNonEmpty(Actor));
                    pick(
                        b,
                        PickZone::Deck,
                        CardFilter::HasTrait(TRAIT_MARNIE),
                        0,
                        1,
                        PickDest::ActorHand,
                        true,
                    );
                    b.shuffle_deck(Actor);
                })?),
                ..CardDraft::default()
            },
            ("MEG", "1") => CardDraft {
                weakness: Some(Fire),
                retreat: 2,
                attacks: vec![attack(EnergyCost::single(Grass, 1, 0), 10, |b| {
                    b.deal_active_damage(10)
                        .apply_host_lock(HostLockKind::CantRetreatOppActive, 2);
                })?],
                ..CardDraft::default()
            },
            ("MEG", "2") => CardDraft {
                weakness: Some(Fire),
                retreat: 3,
                evolves_from: Some("Bulbasaur"),
                attacks: vec![plain_attack(EnergyCost::single(Grass, 2, 0), 60)?],
                ..CardDraft::default()
            },
            ("POR", "72") => CardDraft {
                trainer: Some(prog(|b| {
                    b.precondition(Condition::DeckNonEmpty(Actor));
                    pick(
                        b,
                        PickZone::Deck,
                        CardFilter::BasicEnergy,
                        0,
                        1,
                        PickDest::ActorHand,
                        true,
                    );
                    b.shuffle_deck(Actor);
                })?),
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
        DecklistError, PrintingId, all_standard_cards, compile_standard_card_pool,
        parse_and_validate_standard_deck, resolve_printing,
        worlds_2026::{card_def_id, render_card_text, resolved_deck_def_ids},
    };
    use prizeline_core::{
        Action, CardDefId, FormatConfig, MAX_BOARD_SLOTS, MatchSpec, MatchState, Phase, PlayerView,
        PublicEvent, Seat, SettledBoardSlot, SettledMainSnapshot, Stage, Supertype,
        TrainerKind as CoreTrainerKind, active_slot,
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

    fn choose(name: &str) -> Action {
        Action::ChooseCardDef { def_id: id(name) }
    }

    fn play(name: &str) -> Action {
        Action::PlayTrainer { def_id: id(name) }
    }

    const OPP_ACTIVE: usize = active_slot(Seat::P1);

    #[derive(Default)]
    struct Setup<'a> {
        deck_top: &'a [(CardDefId, i32)],
        hand: &'a [(CardDefId, i32)],
        discard: &'a [(CardDefId, i32)],
        stadium: Option<(&'a str, Seat)>,
    }

    struct Game {
        spec: MatchSpec,
        state: MatchState,
    }

    impl Game {
        fn new(board: &[SettledBoardSlot<'_>; MAX_BOARD_SLOTS], setup: Setup<'_>) -> Self {
            let filler = card("Darkness Energy");
            let prize_cards = [filler; 6];
            let stadium = setup.stadium.map(|(name, seat)| (id(name), 0, seat));
            let hands = [setup.hand, &[]];
            let discards = [setup.discard, &[]];
            let deck = |seat: Seat, slots: &[SettledBoardSlot<'_>], top: &[(CardDefId, i32)]| {
                let idx = seat as usize;
                let mut fixed = slots
                    .iter()
                    .flat_map(|slot| {
                        slot.root
                            .iter()
                            .chain(slot.under_evolutions)
                            .chain(slot.attached_energy)
                            .chain(slot.attached_tools)
                    })
                    .chain(&prize_cards)
                    .chain(hands[idx])
                    .chain(discards[idx])
                    .map(|&(def, _)| def)
                    .collect::<Vec<_>>();
                if let Some((def, _, owner)) = stadium
                    && owner == seat
                {
                    fixed.push(def);
                }
                let mut pile = top.to_vec();
                pile.resize(60 - fixed.len(), filler);
                fixed.extend(pile.iter().map(|&(def, _)| def));
                (fixed, pile)
            };
            let (p0, pile0) = deck(Seat::P0, &board[..OPP_ACTIVE], setup.deck_top);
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
                run_seed: 23,
                episode_id: 0,
                turn: 3,
                first_seat: Seat::P0,
                active_seat: Seat::P0,
                flags: [0; 2],
                bench_limit: [5; 2],
                ability_group_used: [0; 2],
                effects: &[],
                stadium,
                stadium_partner: None,
                second_attack_only: false,
                board_slots: board,
                hand: hands,
                discard: discards,
                lost: [&[]; 2],
                deck: [&pile0, &pile1],
                prizes: [&prize_cards; 2],
            };
            let (state, _) = MatchState::from_settled_main_snapshot(&spec, &snapshot).unwrap();
            Self { spec, state }
        }

        fn view(&self) -> PlayerView {
            self.state.player_view(&self.spec, Seat::P0)
        }

        fn opp_view(&self) -> PlayerView {
            self.state.player_view(&self.spec, Seat::P1)
        }

        fn legal(&self) -> Vec<Action> {
            self.view().legal_actions
        }

        fn act(&mut self, action: Action) {
            self.state.apply_action(&self.spec, action).unwrap();
            self.state.verify_invariants().unwrap();
        }

        fn act_p1(&mut self, action: Action) {
            assert_eq!(
                self.state.player_view(&self.spec, Seat::P1).chooser,
                Seat::P1
            );
            self.act(action);
        }

        fn chance(&mut self, outcome: u16) {
            assert_eq!(self.state.phase(), Phase::AwaitChance);
            self.state.apply_chance(&self.spec, outcome).unwrap();
            self.state.verify_invariants().unwrap();
        }

        fn fork(&self) -> Self {
            Self {
                spec: self.spec.clone(),
                state: self.state.snapshot(),
            }
        }

        fn opp_damage(&self) -> u16 {
            self.view().board[OPP_ACTIVE].as_ref().unwrap().damage
        }
    }

    fn board_with<'a>(
        active: SettledBoardSlot<'a>,
        opp: &str,
    ) -> [SettledBoardSlot<'a>; MAX_BOARD_SLOTS] {
        let mut board = [SettledBoardSlot::default(); MAX_BOARD_SLOTS];
        board[0] = active;
        board[OPP_ACTIVE] = basic(opp);
        board
    }

    #[test]
    fn shard_entries_are_verified_compile_and_render_without_real_names() {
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
            assert_eq!(
                all_standard_cards()[idx].canonical_name,
                entry.canonical_name
            );
            let def = &pool.card_defs[idx];
            let text = render_card_text(entry, def, &pool.programs);
            assert_eq!(text, pool.card_text[idx]);
            assert!(!text.trim().is_empty() && !text.contains("No effect."));
            assert!(
                ENTRIES.iter().all(|e| !text.contains(e.canonical_name)),
                "{text}"
            );
            let programs: Vec<_> = def
                .attacks
                .iter()
                .flatten()
                .map(|a| a.program.unwrap())
                .chain(def.stadium_ability.and_then(|a| a.program))
                .chain(def.trainer_program)
                .collect();
            assert!(!programs.is_empty(), "{}", entry.canonical_name);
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
            let entry = &all_standard_cards()[canonical];
            assert!(entry.provenance.ruling.note.contains(&format!(
                "https://limitlesstcg.com/cards/{}/{}",
                a.set, a.number
            )));
        }
    }

    #[test]
    fn compiled_creature_stats_and_attack_costs_match_the_printings() {
        use Element::{Darkness, Fire, Grass};
        let pool = compile_standard_card_pool().unwrap();
        let def = |name| &pool.card_defs[id(name).0 as usize];
        let g = |n| EnergyCost::single(Grass, n, 0);
        let d = |n| EnergyCost::single(Darkness, n, 0);
        for (name, stage, element, hp, weakness, retreat, traits, base, attacks) in [
            (
                "Weedle",
                Stage::Basic,
                Grass,
                50,
                Fire,
                1,
                0,
                None,
                [Some((g(1), 30)), None],
            ),
            (
                "Marnie's Impidimp",
                Stage::Basic,
                Darkness,
                70,
                Grass,
                1,
                TRAIT_MARNIE,
                None,
                [Some((cost_c(1), 0)), Some((d(1), 10))],
            ),
            (
                "Marnie's Morgrem",
                Stage::Stage1,
                Darkness,
                100,
                Grass,
                1,
                TRAIT_MARNIE,
                Some("Marnie's Impidimp"),
                [Some((d(2), 60)), None],
            ),
            (
                "Bulbasaur",
                Stage::Basic,
                Grass,
                80,
                Fire,
                2,
                0,
                None,
                [Some((g(1), 10)), None],
            ),
            (
                "Ivysaur",
                Stage::Stage1,
                Grass,
                110,
                Fire,
                3,
                0,
                Some("Bulbasaur"),
                [Some((g(2), 60)), None],
            ),
        ] {
            let def = def(name);
            assert_eq!(def.supertype, Supertype::Creature, "{name}");
            assert_eq!(def.stage, Some(stage), "{name}");
            assert_eq!(def.element, element, "{name}");
            assert_eq!(def.hp, hp, "{name}");
            assert_eq!(def.weakness, Some(weakness), "{name}");
            assert_eq!(def.resistance, None, "{name}");
            assert_eq!(def.retreat_cost, retreat, "{name}");
            assert_eq!(def.trait_mask, traits, "{name}");
            assert_eq!(def.prize_value, 1);
            assert!(!def.has_rule_box && !def.is_tera && !def.is_ace_spec);
            assert!(def.ability.is_none() && def.trigger.is_none());
            assert_eq!(
                def.evolves_from_species,
                base.map(|b| pool.card_defs[id(b).0 as usize].species_id),
                "{name}"
            );
            assert_eq!(
                def.attacks.map(|a| a.map(|a| (a.cost, a.base_damage))),
                attacks,
                "{name}"
            );
        }
        for (name, kind, ace) in [
            ("Max Rod", CoreTrainerKind::Item, true),
            ("Spikemuth Gym", CoreTrainerKind::Stadium, false),
            ("Energy Search", CoreTrainerKind::Item, false),
        ] {
            let def = def(name);
            assert_eq!(def.supertype, Supertype::Trainer);
            assert_eq!(def.trainer_kind, Some(kind), "{name}");
            assert_eq!(def.is_ace_spec, ace, "{name}");
            assert_eq!(
                def.trainer_program.is_some(),
                kind != CoreTrainerKind::Stadium,
                "{name}"
            );
        }
        let gym = def("Spikemuth Gym").stadium_ability.unwrap();
        assert_eq!(gym.named_group_bit, None);
        assert!(gym.program.is_some() && !gym.requires_opp_ko_last_turn);
    }

    #[test]
    fn printings_and_aliases_enter_a_deck_and_max_rod_counts_as_an_ace_spec() {
        let deck = parse_and_validate_standard_deck(
            "2 Bulbasaur MEG 1\n2 Bulbasaur MEG 133\n1 Ivysaur MEG 134\n\
             2 Energy Search SVI 172\n1 Energy Search POR 72\n1 Max Rod PRE 116\n51 Grass Energy MEE 9",
        )
        .unwrap();
        let ids = resolved_deck_def_ids(&deck);
        assert_eq!(
            ids[..9],
            [
                id("Bulbasaur"),
                id("Bulbasaur"),
                id("Bulbasaur"),
                id("Bulbasaur"),
                id("Ivysaur"),
                id("Energy Search"),
                id("Energy Search"),
                id("Energy Search"),
                id("Max Rod"),
            ]
        );
        assert_eq!(
            parse_and_validate_standard_deck(
                "4 Weedle CRI 1\n1 Max Rod PRE 116\n1 Unfair Stamp TWM 165\n54 Grass Energy MEE 9",
            ),
            Err(DecklistError::TooManyAceSpecs { count: 2 })
        );
        assert_eq!(
            parse_and_validate_standard_deck(
                "3 Bulbasaur MEG 1\n2 Bulbasaur MEG 133\n55 Grass Energy MEE 9",
            ),
            Err(DecklistError::TooManyCopies {
                card_name: "Bulbasaur".into(),
                count: 5,
            })
        );
    }

    #[test]
    fn only_creatures_carry_the_marnie_trait_so_the_gym_search_is_creature_only() {
        let marnie: Vec<_> = all_standard_cards()
            .iter()
            .filter(|e| e.trait_mask & TRAIT_MARNIE != 0)
            .collect();
        assert!(marnie.len() >= 2);
        assert!(
            marnie
                .iter()
                .all(|e| e.supertype == CardSupertype::Creature)
        );
    }

    #[test]
    fn weedle_deals_thirty_only_on_heads() {
        let energy = [card("Grass Energy")];
        let board = board_with(
            SettledBoardSlot {
                attached_energy: &energy,
                ..basic("Weedle")
            },
            "Bulbasaur",
        );
        for (outcome, expected) in [(1, 30), (0, 0)] {
            let mut game = Game::new(&board, Setup::default());
            game.act(Action::Attack { attack_idx: 0 });
            game.chance(outcome);
            assert_eq!(game.opp_damage(), expected);
            assert_eq!(game.view().active_seat, Seat::P1);
        }
    }

    #[test]
    fn impidimp_draws_one_and_punches_for_ten_and_morgrem_evolves_from_it() {
        let dark = [card("Darkness Energy")];
        let board = board_with(
            SettledBoardSlot {
                attached_energy: &dark,
                ..basic("Marnie's Impidimp")
            },
            "Weedle",
        );
        let top = [card("Max Rod"), card("Weedle")];
        let mut game = Game::new(
            &board,
            Setup {
                deck_top: &top,
                ..Setup::default()
            },
        );
        let deck = game.view().own_deck_len;
        game.act(Action::Attack { attack_idx: 0 });
        let view = game.view();
        assert_eq!(view.own_hand, [id("Max Rod")]);
        assert_eq!(view.own_deck_len, deck - 1);
        assert_eq!(game.opp_damage(), 0);

        let mut game = Game::new(&board, Setup::default());
        game.act(Action::Attack { attack_idx: 1 });
        assert_eq!(game.opp_damage(), 10);

        let dark2 = [card("Darkness Energy"); 2];
        let hand = [card("Marnie's Morgrem")];
        let mut board = board_with(
            SettledBoardSlot {
                attached_energy: &dark2,
                ..basic("Marnie's Impidimp")
            },
            "Bulbasaur",
        );
        board[1] = basic("Weedle");
        let mut game = Game::new(
            &board,
            Setup {
                hand: &hand,
                ..Setup::default()
            },
        );
        let legal = game.legal();
        let evolve = Action::Evolve {
            def_id: id("Marnie's Morgrem"),
            slot: 0,
        };
        assert!(legal.contains(&evolve));
        assert!(!legal.contains(&Action::Evolve {
            def_id: id("Marnie's Morgrem"),
            slot: 1
        }));
        game.act(evolve);
        let active = game.view().board[0].clone().unwrap();
        assert_eq!(active.root_def, Some(id("Marnie's Morgrem")));
        assert_eq!(active.under_evolutions, [id("Marnie's Impidimp")]);
        game.act(Action::Attack { attack_idx: 0 });
        assert_eq!(game.opp_damage(), 60);
    }

    #[test]
    fn bulbasaur_locks_the_defending_active_out_of_retreat_for_one_opponent_turn() {
        let grass = [card("Grass Energy")];
        let dark = [card("Darkness Energy")];
        let mut board = board_with(
            SettledBoardSlot {
                attached_energy: &grass,
                ..basic("Bulbasaur")
            },
            "Marnie's Impidimp",
        );
        board[1] = basic("Weedle");
        board[OPP_ACTIVE].attached_energy = &dark;
        board[OPP_ACTIVE + 1] = basic("Weedle");
        let retreat = Action::Retreat {
            bench_slot: (OPP_ACTIVE + 1) as u8,
        };

        let mut control = Game::new(&board, Setup::default());
        control.act(Action::EndTurn);
        assert!(control.opp_view().legal_actions.contains(&retreat));

        let mut game = Game::new(&board, Setup::default());
        game.act(Action::Attack { attack_idx: 0 });
        // Grass Weakness doubles Bind Down's 10.
        assert_eq!(game.opp_damage(), 20);
        let opp = game.opp_view();
        assert_eq!(opp.active_seat, Seat::P1);
        assert_eq!(opp.phase, Phase::Main);
        assert!(!opp.legal_actions.contains(&retreat));
        assert!(opp.legal_actions.contains(&Action::EndTurn));
        game.act_p1(Action::EndTurn);
        game.act(Action::EndTurn);
        assert!(game.opp_view().legal_actions.contains(&retreat));
    }

    #[test]
    fn ivysaur_evolves_only_from_bulbasaur_and_hits_for_sixty() {
        let grass = [card("Grass Energy"); 2];
        let hand = [card("Ivysaur")];
        let mut board = board_with(
            SettledBoardSlot {
                attached_energy: &grass,
                ..basic("Bulbasaur")
            },
            "Bulbasaur",
        );
        board[1] = basic("Weedle");
        let mut game = Game::new(
            &board,
            Setup {
                hand: &hand,
                ..Setup::default()
            },
        );
        let evolve = Action::Evolve {
            def_id: id("Ivysaur"),
            slot: 0,
        };
        assert!(!game.legal().contains(&Action::Evolve {
            def_id: id("Ivysaur"),
            slot: 1
        }));
        game.act(evolve);
        let active = game.view().board[0].clone().unwrap();
        assert_eq!(active.root_def, Some(id("Ivysaur")));
        assert_eq!(active.under_evolutions, [id("Bulbasaur")]);
        game.act(Action::Attack { attack_idx: 0 });
        // Fire-weak Grass defender: no Weakness or Resistance applies.
        assert_eq!(game.opp_damage(), 60);
    }

    #[test]
    fn max_rod_returns_one_to_five_pokemon_or_basic_energy_from_discard() {
        let hand = [card("Max Rod")];
        let board = board_with(basic("Weedle"), "Bulbasaur");
        let blocked = [card("Energy Search"), card("Ignition Energy")];
        let game = Game::new(
            &board,
            Setup {
                hand: &hand,
                discard: &blocked,
                ..Setup::default()
            },
        );
        assert!(!game.legal().contains(&play("Max Rod")));

        let discard = [
            card("Energy Search"),
            card("Ignition Energy"),
            card("Weedle"),
            card("Marnie's Morgrem"),
            card("Grass Energy"),
            card("Grass Energy"),
            card("Bulbasaur"),
            card("Ivysaur"),
        ];
        let mut game = Game::new(
            &board,
            Setup {
                hand: &hand,
                discard: &discard,
                ..Setup::default()
            },
        );
        game.act(play("Max Rod"));
        let legal = game.legal();
        assert!(!legal.contains(&Action::Done));
        for name in [
            "Weedle",
            "Marnie's Morgrem",
            "Grass Energy",
            "Bulbasaur",
            "Ivysaur",
        ] {
            assert!(legal.contains(&choose(name)), "{name}");
        }
        assert!(!legal.contains(&choose("Energy Search")));
        assert!(!legal.contains(&choose("Ignition Energy")));

        let mut stop_after_one = game.fork();
        stop_after_one.act(choose("Grass Energy"));
        assert!(stop_after_one.legal().contains(&Action::Done));
        stop_after_one.act(Action::Done);
        let view = stop_after_one.view();
        assert_eq!(view.phase, Phase::Main);
        assert_eq!(view.own_hand, [id("Grass Energy")]);

        for name in [
            "Weedle",
            "Grass Energy",
            "Grass Energy",
            "Bulbasaur",
            "Ivysaur",
        ] {
            game.act(choose(name));
        }
        let view = game.view();
        assert_eq!(view.phase, Phase::Main);
        assert_eq!(view.own_hand.len(), 5);
        let mut left = view.own_discard.clone();
        left.sort();
        let mut expected = vec![
            id("Energy Search"),
            id("Ignition Energy"),
            id("Marnie's Morgrem"),
            id("Max Rod"),
        ];
        expected.sort();
        assert_eq!(left, expected);
        assert_eq!(game.opp_view().opp_revealed_hand.len(), 5);
    }

    #[test]
    fn energy_search_finds_only_a_basic_energy_and_reveals_it() {
        let hand = [card("Energy Search")];
        let top = [
            card("Ignition Energy"),
            card("Weedle"),
            card("Grass Energy"),
        ];
        let board = board_with(basic("Weedle"), "Bulbasaur");
        let mut game = Game::new(
            &board,
            Setup {
                hand: &hand,
                deck_top: &top,
                ..Setup::default()
            },
        );
        let deck = game.view().own_deck_len;
        game.act(play("Energy Search"));
        let legal = game.legal();
        assert!(legal.contains(&Action::Done));
        assert!(
            legal.contains(&choose("Grass Energy")) && legal.contains(&choose("Darkness Energy"))
        );
        assert!(!legal.contains(&choose("Ignition Energy")) && !legal.contains(&choose("Weedle")));

        let mut miss = game.fork();
        miss.act(Action::Done);
        miss.chance(0);
        assert!(miss.view().own_hand.is_empty());
        assert_eq!(miss.view().own_deck_len, deck);

        game.act(choose("Grass Energy"));
        game.chance(0);
        let view = game.view();
        assert_eq!(view.own_hand, [id("Grass Energy")]);
        assert_eq!(view.own_deck_len, deck - 1);
        assert_eq!(
            game.opp_view().public_events,
            [PublicEvent::SearchReveal {
                seat: Seat::P0,
                def_id: id("Grass Energy")
            }]
        );
    }

    #[test]
    fn spikemuth_gym_lets_each_player_search_a_marnie_pokemon_once_per_turn() {
        let top = [
            card("Weedle"),
            card("Marnie's Morgrem"),
            card("Marnie's Impidimp"),
            card("Max Rod"),
        ];
        let board = board_with(basic("Weedle"), "Bulbasaur");
        for owner in [Seat::P0, Seat::P1] {
            let mut game = Game::new(
                &board,
                Setup {
                    deck_top: &top,
                    stadium: Some(("Spikemuth Gym", owner)),
                    ..Setup::default()
                },
            );
            let deck = game.view().own_deck_len;
            assert!(game.legal().contains(&Action::USE_STADIUM_ABILITY));
            game.act(Action::USE_STADIUM_ABILITY);
            assert_eq!(
                game.legal(),
                [
                    Action::Done,
                    choose("Marnie's Impidimp"),
                    choose("Marnie's Morgrem"),
                ]
            );
            game.act(choose("Marnie's Morgrem"));
            game.chance(0);
            let view = game.view();
            assert_eq!(view.own_hand, [id("Marnie's Morgrem")]);
            assert_eq!(view.own_deck_len, deck - 1);
            assert!(!view.legal_actions.contains(&Action::USE_STADIUM_ABILITY));
            assert_eq!(
                game.opp_view().public_events,
                [PublicEvent::SearchReveal {
                    seat: Seat::P0,
                    def_id: id("Marnie's Morgrem")
                }]
            );
            // The opponent gets its own use on its turn.
            game.act(Action::EndTurn);
            assert!(
                game.opp_view()
                    .legal_actions
                    .contains(&Action::USE_STADIUM_ABILITY)
            );
        }
    }
}
