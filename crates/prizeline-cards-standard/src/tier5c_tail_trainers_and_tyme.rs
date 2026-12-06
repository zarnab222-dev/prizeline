//! Independently verified Standard printings for Wave 6c (tail Trainers, Tyme, Fan Rotom, Mystery Garden).
//!
//! "Pokémon ex" maps to `BoardFilter::RuleBox`: every Rule Box creature in the 2026-02
//! Standard pool is an ex (pinned by `tier4b`'s `every_rule_box_creature_in_the_pool_is_an_ex`
//! and re-checked here).

use crate::author::{AbilityDraft, CardDraft, attack, prog, trigger};
use crate::{CardProvenance, PrintingAlias, StandardCardEntry, alias, verified};
use prizeline_core::bytecode::{Comparison, HostLockKind, SlotTarget};
use prizeline_core::predicates::{CardPred, Predicates};
use prizeline_core::{
    BoardFilter, CardFilter, Condition, Element, EnergyCost, PassiveEffect, PickDest, PickZone,
    RelSeat::{Actor, Opponent},
    Supertype, TriggerKind,
};
use prizeline_dsl::{
    BuildError, CardSupertype, CreatureStage, EffectCategory as Effect, ElementType,
    ProgramBuilder, TrainerKind, VerifyError,
};

/// Global named once-per-turn group for every "Fan Call" Ability (bits 0, 1, 4, 9, 10 are taken).
const FAN_CALL_GROUP_BIT: u8 = 11;
/// Lock lifetime covering exactly the opponent's next turn.
const THROUGH_NEXT_OPPOSING_TURN: u8 = 2;
/// Every Rule Box creature in the 2026-02 Standard pool is an ex.
const EX: BoardFilter = BoardFilter::RuleBox;
const HAND_TRIMMER_SIZE: u8 = 5;
const TYME_DRAW: u8 = 4;
const FAN_CALL_MAX: u8 = 3;
const FAN_CALL_MAX_HP: u16 = 100;
const ASSAULT_LANDING: u16 = 70;

const fn trainer(
    canonical_name: &'static str,
    canonical_set: &'static str,
    canonical_number: &'static str,
    kind: TrainerKind,
    categories: &'static [Effect],
    provenance: CardProvenance,
) -> StandardCardEntry {
    StandardCardEntry {
        canonical_name,
        canonical_set,
        canonical_number,
        supertype: CardSupertype::Trainer,
        stage: None,
        trainer_kind: Some(kind),
        energy_kind: None,
        element: None,
        hp: 0,
        prize_value: 1,
        trait_mask: 0,
        has_rule_box: false,
        is_ace_spec: false,
        is_tera: false,
        categories,
        provenance,
    }
}

pub const ENTRIES: &[StandardCardEntry] = &[
    trainer(
        "Acerola's Mischief",
        "MEG",
        "113",
        TrainerKind::Supporter,
        &[Effect::ContinuousStatModifier],
        verified(
            "https://limitlesstcg.com/cards/MEG/113",
            "Playable only while the opponent has at most two Prize cards left. Pick one friendly creature in play; throughout the opponent's next turn, attacks from opposing ex creatures neither damage nor affect it.",
        ),
    ),
    StandardCardEntry {
        is_ace_spec: true,
        ..trainer(
            "Amulet of Hope",
            "SSP",
            "162",
            TrainerKind::Tool,
            &[Effect::ReactiveTrigger, Effect::DeckSearchAndShuffle],
            verified(
                "https://limitlesstcg.com/cards/SSP/162",
                "ACE SPEC Tool. When the holder is Knocked Out by damage from an opposing attack, its owner takes up to three cards of their choice from the deck into hand, then randomizes the deck.",
            ),
        )
    },
    trainer(
        "Lively Stadium",
        "SSP",
        "180",
        TrainerKind::Stadium,
        &[Effect::ContinuousStatModifier],
        verified(
            "https://limitlesstcg.com/cards/SSP/180",
            "While in play, every Basic creature on both sides has 30 more maximum HP.",
        ),
    ),
    trainer(
        "Hand Trimmer",
        "TEF",
        "150",
        TrainerKind::Item,
        &[Effect::OpponentHandRevealDiscard],
        verified(
            "https://limitlesstcg.com/cards/TEF/150",
            "Each player with more than five cards in hand chooses and discards down to five, the opponent first. Unplayable when neither hand exceeds five (the played Item excluded).",
        ),
    ),
    trainer(
        "Community Center",
        "TWM",
        "146",
        TrainerKind::Stadium,
        &[Effect::ContinuousStatModifier],
        verified(
            "https://limitlesstcg.com/cards/TWM/146",
            "Once per player's turn, after that player has played a Supporter from hand this turn, they may remove 10 damage from each of their creatures. Unusable when none of their creatures is damaged.",
        ),
    ),
    trainer(
        "Tyme",
        "SSP",
        "190",
        TrainerKind::Supporter,
        &[Effect::DrawCards],
        verified(
            "https://limitlesstcg.com/cards/SSP/190",
            "Needs a creature card in hand. The user secretly sets one aside and names it; the opponent guesses its printed HP, then it is shown and kept in hand. A right guess lets the opponent draw four, a wrong one lets the user draw four.",
        ),
    ),
    StandardCardEntry {
        canonical_name: "Fan Rotom",
        canonical_set: "SCR",
        canonical_number: "118",
        supertype: CardSupertype::Creature,
        stage: Some(CreatureStage::Basic),
        trainer_kind: None,
        energy_kind: None,
        element: Some(ElementType::Colorless),
        hp: 70,
        prize_value: 1,
        trait_mask: 0,
        has_rule_box: false,
        is_ace_spec: false,
        is_tera: false,
        categories: &[Effect::DeckSearchAndShuffle, Effect::ActiveAttackDamage],
        provenance: verified(
            "https://limitlesstcg.com/cards/SCR/118",
            "Basic Colorless, 70 HP, Lightning weakness, Fighting resistance, retreat 1. On its owner's first turn only, an Ability finds up to three Colorless creatures of any Stage with printed HP of 100 or less, shows them, takes them, and randomizes the deck; one such Ability per turn across copies. One Colorless deals 70, but only while a Stadium is in play.",
        ),
    },
    trainer(
        "Mystery Garden",
        "MEG",
        "122",
        TrainerKind::Stadium,
        &[Effect::DrawCards],
        verified(
            "https://limitlesstcg.com/cards/MEG/122",
            "Stadium usable once during each player's own turn: discard one Energy card from hand in order to draw until your hand holds as many cards as you have Psychic creatures in play. Unusable unless your deck is nonempty and you would draw at least one card after the discard.",
        ),
    ),
];

pub const PRINTING_ALIASES: &[PrintingAlias] = &[
    alias("MEG", "165", "MEG", "113"),
    alias("MEG", "183", "MEG", "113"),
    alias("ASC", "180", "MEG", "113"),
    alias("MEG", "172", "MEG", "122"),
    alias("PRE", "143", "SSP", "190"),
    alias("PRE", "85", "SCR", "118"),
    alias("ASC", "171", "SCR", "118"),
    alias("ASC", "250", "SCR", "118"),
];

fn trainer_draft(f: impl FnOnce(&mut ProgramBuilder)) -> Result<CardDraft, BuildError> {
    Ok(CardDraft {
        trainer: Some(prog(f)?),
        ..CardDraft::default()
    })
}

fn stadium_draft(f: impl FnOnce(&mut ProgramBuilder)) -> Result<CardDraft, BuildError> {
    Ok(CardDraft {
        stadium_ability: Some(AbilityDraft {
            named_group_bit: None,
            unlimited_per_turn: false,
            requires_opp_ko_last_turn: false,
            program: prog(f)?,
        }),
        ..CardDraft::default()
    })
}

/// Colorless creature card of any Stage with printed HP at most 100.
fn fan_call_targets(predicates: &mut Predicates) -> Result<CardFilter, BuildError> {
    predicates
        .card(CardPred {
            supertype_mask: 1 << Supertype::Creature as u8,
            element: Some(Element::Colorless),
            max_hp: Some(FAN_CALL_MAX_HP),
            ..CardPred::default()
        })
        .map_err(|e| BuildError::Verify(VerifyError::InvalidPredicate(e)))
}

fn fan_rotom_ability(
    mut draft: CardDraft,
    predicates: &mut Predicates,
) -> Result<CardDraft, BuildError> {
    let targets = fan_call_targets(predicates)?;
    let mut b = ProgramBuilder::new();
    b.preconditions([Condition::FirstTurnOnly, Condition::DeckNonEmpty(Actor)])
        .pick_from_zone(
            Actor,
            PickZone::Deck,
            targets,
            0,
            FAN_CALL_MAX,
            false,
            PickDest::ActorHand,
            true,
        )
        .shuffle_deck(Actor);
    draft.ability = Some(AbilityDraft {
        named_group_bit: Some(FAN_CALL_GROUP_BIT),
        unlimited_per_turn: false,
        requires_opp_ko_last_turn: false,
        program: b.build_with_predicates(predicates)?,
    });
    Ok(draft)
}

pub fn author_card(entry: &StandardCardEntry) -> Option<Result<CardDraft, BuildError>> {
    let build = || -> Result<Option<CardDraft>, BuildError> {
        let draft = match (entry.canonical_set, entry.canonical_number) {
            ("MEG", "113") => trainer_draft(|b| {
                b.precondition(Condition::OppPrizesAtMost(2))
                    .choose_board_slot(Actor, BoardFilter::Any)
                    .apply_slot_lock(
                        SlotTarget::Selected,
                        HostLockKind::PreventDamageAndEffectsFromFilter(EX),
                        THROUGH_NEXT_OPPOSING_TURN,
                    );
            })?,
            ("SSP", "162") => CardDraft {
                trigger: Some(trigger(
                    TriggerKind::OnHostKnockedOutByOppAttack,
                    false,
                    None,
                    |b| {
                        b.pick_from_zone(
                            Actor,
                            PickZone::Deck,
                            CardFilter::Any,
                            1,
                            3,
                            false,
                            PickDest::ActorHand,
                            false,
                        )
                        .shuffle_deck(Actor);
                    },
                )?),
                ..CardDraft::default()
            },
            ("MEG", "122") => stadium_draft(|b| {
                b.preconditions([
                    Condition::DeckNonEmpty(Actor),
                    Condition::HasZoneMatching {
                        seat: Actor,
                        zone: PickZone::Hand,
                        filter: CardFilter::AnyEnergy,
                        min: 1,
                    },
                    Condition::HandAtMostBoardMatching {
                        seat: Actor,
                        filter: BoardFilter::HasElement(Element::Psychic),
                    },
                ])
                .pick_from_zone(
                    Actor,
                    PickZone::Hand,
                    CardFilter::AnyEnergy,
                    1,
                    1,
                    false,
                    PickDest::ActorDiscard,
                    true,
                )
                .draw_until_board_count(Actor, BoardFilter::HasElement(Element::Psychic));
            })?,
            ("SSP", "180") => CardDraft {
                passive: PassiveEffect::MaxHpModifierStadium {
                    filter: BoardFilter::Basic,
                    delta: 30,
                },
                ..CardDraft::default()
            },
            // `HandSize` counts the played Item while legality is checked, hence `> 6` for the
            // user's own hand; the program runs after the Item has left the hand.
            ("TEF", "150") => trainer_draft(|b| {
                b.any_preconditions([
                    Condition::HandSize {
                        seat: Opponent,
                        cmp: Comparison::Gt,
                        n: HAND_TRIMMER_SIZE,
                    },
                    Condition::HandSize {
                        seat: Actor,
                        cmp: Comparison::Gt,
                        n: HAND_TRIMMER_SIZE + 1,
                    },
                ])
                .discard_hand_down_to(Opponent, HAND_TRIMMER_SIZE)
                .discard_hand_down_to(Actor, HAND_TRIMMER_SIZE);
            })?,
            ("TWM", "146") => stadium_draft(|b| {
                b.preconditions([
                    Condition::SupporterPlayedThisTurn { trait_mask: 0 },
                    Condition::HasBoardMatching {
                        seat: Actor,
                        filter: BoardFilter::Damaged,
                    },
                ])
                .heal_board(Actor, 10);
            })?,
            // Official ruling: Tyme needs at least one creature card in hand.
            ("SSP", "190") => trainer_draft(|b| {
                b.precondition(Condition::HasZoneMatching {
                    seat: Actor,
                    zone: PickZone::Hand,
                    filter: CardFilter::AnyCreature,
                    min: 1,
                })
                .guess_hidden_stat()
                .if_else(
                    Condition::LastCountPositive,
                    |b| {
                        b.draw(Opponent, TYME_DRAW);
                    },
                    |b| {
                        b.draw(Actor, TYME_DRAW);
                    },
                );
            })?,
            ("SCR", "118") => CardDraft {
                with_predicates: Some(fan_rotom_ability),
                weakness: Some(Element::Lightning),
                resistance: Some(Element::Fighting),
                retreat: 1,
                attacks: vec![attack(EnergyCost::colorless(1), ASSAULT_LANDING, |b| {
                    b.when(Condition::StadiumInPlay, |b| {
                        b.deal_active_damage(ASSAULT_LANDING);
                    });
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
    use crate::test_harness::*;
    use crate::{
        DecklistError, all_standard_cards, compile_standard_card_pool,
        parse_and_validate_standard_deck,
    };
    use prizeline_core::{
        Action, CardDefId, Phase, Seat, Stage, TrainerKind as CoreTrainerKind,
        state::SEAT_FLAG_SUPPORTER_PLAYED,
    };

    /// The ex attacker's damage: 60 plus 20 for its single Benched creature.
    const KOKO_HIT: u16 = 80;
    const AMULET_DECK_TOP: [&str; 4] = ["Rellor", "Ultra Ball", "Hassel", "Lucian"];

    fn count(hand: &[CardDefId], name: &str) -> usize {
        hand.iter().filter(|&&d| d == id(name)).count()
    }

    fn ability(slot: usize) -> Action {
        Action::UseAbility { slot: slot as u8 }
    }

    /// Turn-3 Main for P0 with explicit hands for both seats.
    fn position<'a>(board: Board<'a>, own_hand: &[&str], opp_hand: &[&str]) -> Position<'a> {
        let mut pos = Position::on(board);
        pos.run_seed = 23;
        pos.hand = [cards(own_hand), cards(opp_hand)];
        pos
    }

    #[test]
    fn shard_is_verified_and_aliases_resolve() {
        assert_shard_verified(ENTRIES, PRINTING_ALIASES);
        assert_eq!(ENTRIES.len(), 8);
        assert_eq!(PRINTING_ALIASES.len(), 8);
        for entry in ENTRIES {
            assert_eq!(
                entry.provenance.ruling.source,
                format!(
                    "https://limitlesstcg.com/cards/{}/{}",
                    entry.canonical_set, entry.canonical_number
                )
            );
        }
        for (set, number, name) in [
            ("MEG", "165", "Acerola's Mischief"),
            ("MEG", "183", "Acerola's Mischief"),
            ("ASC", "180", "Acerola's Mischief"),
            ("MEG", "172", "Mystery Garden"),
            ("PRE", "143", "Tyme"),
            ("PRE", "85", "Fan Rotom"),
            ("ASC", "171", "Fan Rotom"),
            ("ASC", "250", "Fan Rotom"),
        ] {
            assert_eq!(pid(set, number), id(name), "{set}-{number}");
        }
        let deck = parse_and_validate_standard_deck(
            "1 Fan Rotom SCR 118\n1 Fan Rotom PRE 85\n1 Fan Rotom ASC 171\n1 Fan Rotom ASC 250\n2 Tyme SSP 190\n2 Tyme PRE 143\n1 Acerola's Mischief MEG 113\n1 Acerola's Mischief MEG 165\n1 Acerola's Mischief MEG 183\n1 Acerola's Mischief ASC 180\n1 Amulet of Hope SSP 162\n1 Lively Stadium SSP 180\n1 Hand Trimmer TEF 150\n1 Community Center TWM 146\n44 Psychic Energy SVE 5",
        );
        assert!(deck.is_ok(), "{deck:?}");
    }

    #[test]
    fn compiled_faces_match_the_printings() {
        let pool = compile_standard_card_pool().unwrap();
        let def = |name: &str| &pool.card_defs[id(name).0 as usize];
        for (name, kind) in [
            ("Acerola's Mischief", CoreTrainerKind::Supporter),
            ("Amulet of Hope", CoreTrainerKind::Tool),
            ("Lively Stadium", CoreTrainerKind::Stadium),
            ("Hand Trimmer", CoreTrainerKind::Item),
            ("Community Center", CoreTrainerKind::Stadium),
            ("Tyme", CoreTrainerKind::Supporter),
        ] {
            assert_eq!(def(name).supertype, Supertype::Trainer, "{name}");
            assert_eq!(def(name).trainer_kind, Some(kind), "{name}");
            assert!(!def(name).has_rule_box, "{name}");
            assert_eq!(def(name).is_ace_spec, name == "Amulet of Hope", "{name}");
        }
        let amulet = def("Amulet of Hope").trigger.unwrap();
        assert_eq!(
            (amulet.kind, amulet.optional, amulet.named_group_bit),
            (TriggerKind::OnHostKnockedOutByOppAttack, false, None)
        );
        assert_eq!(
            def("Lively Stadium").passive,
            PassiveEffect::MaxHpModifierStadium {
                filter: BoardFilter::Basic,
                delta: 30
            }
        );
        assert!(def("Community Center").stadium_ability.is_some());

        let rotom = def("Fan Rotom");
        assert_eq!(rotom.supertype, Supertype::Creature);
        assert_eq!(rotom.stage, Some(Stage::Basic));
        assert_eq!(
            (rotom.element, rotom.hp, rotom.prize_value),
            (Element::Colorless, 70, 1)
        );
        assert_eq!(
            (rotom.weakness, rotom.resistance, rotom.retreat_cost),
            (Some(Element::Lightning), Some(Element::Fighting), 1)
        );
        assert!(!rotom.has_rule_box && !rotom.is_tera);
        assert_eq!(
            rotom.ability.unwrap().named_group_bit,
            Some(FAN_CALL_GROUP_BIT)
        );
        let atk = rotom.attacks[0].unwrap();
        assert_eq!((atk.cost, atk.base_damage), (EnergyCost::colorless(1), 70));
        assert!(rotom.attacks[1].is_none());
        // The Fan Call group bit is not shared with any other named ability or trigger.
        for (i, d) in pool.card_defs.iter().enumerate() {
            if i == id("Fan Rotom").0 as usize {
                continue;
            }
            let bits = [
                d.ability.and_then(|a| a.named_group_bit),
                d.stadium_ability.and_then(|a| a.named_group_bit),
                d.trigger.and_then(|t| t.named_group_bit),
            ];
            assert!(
                !bits.contains(&Some(FAN_CALL_GROUP_BIT)),
                "{}",
                all_standard_cards()[i].canonical_name
            );
        }
    }

    #[test]
    fn every_rule_box_creature_is_an_ex_so_the_ex_filter_is_exact() {
        for entry in all_standard_cards().iter().filter(|e| e.has_rule_box) {
            assert!(
                entry.canonical_name.ends_with(" ex"),
                "{}",
                entry.canonical_name
            );
        }
    }

    #[test]
    fn amulet_of_hope_is_an_ace_spec_for_deck_building() {
        let base = "4 Fan Rotom SCR 118\n1 Amulet of Hope SSP 162\n";
        assert!(
            parse_and_validate_standard_deck(&format!("{base}55 Psychic Energy SVE 5")).is_ok()
        );
        assert_eq!(
            parse_and_validate_standard_deck(&format!(
                "{base}1 Grand Tree SCR 136\n54 Psychic Energy SVE 5"
            )),
            Err(DecklistError::TooManyAceSpecs { count: 2 })
        );
    }

    // ---- Acerola's Mischief -------------------------------------------------------------

    fn acerola_board(opp_attacker: &'static str) -> Board<'static> {
        let mut board = board_with("Iron Leaves ex", opp_attacker);
        board[OWN_BENCH] = basic("Hoothoot");
        board
    }

    fn acerola_game(
        opp_attacker: &'static str,
        opp_energy: &'static [Card],
        prizes: usize,
    ) -> Game {
        let mut board = acerola_board(opp_attacker);
        board[OPP].attached_energy = opp_energy;
        board[OPP_BENCH] = basic("Hoothoot");
        let mut pos = position(board, &["Acerola's Mischief"], &[]);
        pos.prizes[1].truncate(prizes);
        pos.game()
    }

    fn koko_energy() -> &'static [Card] {
        static E: std::sync::OnceLock<Vec<Card>> = std::sync::OnceLock::new();
        E.get_or_init(|| cards(&["Lightning Energy", "Lightning Energy"]))
    }

    fn noctowl_energy() -> &'static [Card] {
        static E: std::sync::OnceLock<Vec<Card>> = std::sync::OnceLock::new();
        E.get_or_init(|| cards(&["Psychic Energy", "Psychic Energy"]))
    }

    /// End P0's turn and let P1 use its first attack; returns damage on P0's Active.
    fn opp_attacks(g: &mut Game) -> u16 {
        g.act(Action::EndTurn);
        g.settle();
        assert_eq!(g.state.chooser(), Seat::P1);
        g.act_p1(ATTACK_0);
        g.settle();
        g.damage(0)
    }

    #[test]
    fn acerolas_mischief_needs_the_opponent_at_two_prizes_or_fewer() {
        assert!(!acerola_game("Tapu Koko ex", koko_energy(), 3).legal(play("Acerola's Mischief")));
        for prizes in [1, 2] {
            assert!(
                acerola_game("Tapu Koko ex", koko_energy(), prizes)
                    .legal(play("Acerola's Mischief"))
            );
        }
    }

    #[test]
    fn acerolas_mischief_shields_the_chosen_creature_from_ex_attacks_only() {
        // Baseline: without the Supporter, the ex attacker hits for 60 plus 20 for its one Benched creature.
        let mut g = acerola_game("Tapu Koko ex", koko_energy(), 2);
        assert_eq!(opp_attacks(&mut g), KOKO_HIT);

        let mut g = acerola_game("Tapu Koko ex", koko_energy(), 2);
        g.act(play("Acerola's Mischief"));
        assert_eq!(g.legal_actions(), [target(0), target(OWN_BENCH)]);
        g.act(target(0));
        assert_eq!(g.view().phase, Phase::Main);
        assert_eq!(opp_attacks(&mut g), 0);

        // A non-ex attacker is unaffected by the shield.
        let mut g = acerola_game("Noctowl", noctowl_energy(), 2);
        g.act(play("Acerola's Mischief"));
        g.act(target(0));
        assert_eq!(opp_attacks(&mut g), 60);

        // Shielding a different creature leaves the Active exposed.
        let mut g = acerola_game("Tapu Koko ex", koko_energy(), 2);
        g.act(play("Acerola's Mischief"));
        g.act(target(OWN_BENCH));
        assert_eq!(opp_attacks(&mut g), KOKO_HIT);
    }

    #[test]
    fn acerolas_mischief_lasts_only_through_the_opponents_next_turn() {
        let mut g = acerola_game("Tapu Koko ex", koko_energy(), 2);
        g.act(play("Acerola's Mischief"));
        g.act(target(0));
        assert_eq!(opp_attacks(&mut g), 0);
        assert_eq!(g.state.chooser(), Seat::P0);
        // The following opposing turn is no longer covered.
        assert_eq!(opp_attacks(&mut g), KOKO_HIT);
    }

    // ---- Amulet of Hope / Lively Stadium -----------------------------------------------

    fn amulet_position(opp_damage: u16, stadium: &str) -> Position<'static> {
        static ROTOM_ENERGY: std::sync::OnceLock<Vec<Card>> = std::sync::OnceLock::new();
        static AMULET: std::sync::OnceLock<Vec<Card>> = std::sync::OnceLock::new();
        let mut board = empty_board();
        board[0] = slot(
            "Fan Rotom",
            ROTOM_ENERGY.get_or_init(|| cards(&["Psychic Energy"])),
        );
        board[OPP] = basic("Hoothoot");
        board[OPP].attached_tools = AMULET.get_or_init(|| cards(&["Amulet of Hope"]));
        board[OPP].damage = opp_damage;
        board[OPP_BENCH] = basic("Rellor");
        let mut pos = position(board, &[], &[]);
        pos.deck[1] = cards(&AMULET_DECK_TOP);
        pos.stadium = Some((card(stadium), Seat::P0));
        pos
    }

    #[test]
    fn amulet_of_hope_searches_up_to_three_when_its_holder_is_knocked_out_by_an_attack() {
        let mut g = amulet_position(0, "Community Center").game();
        let opp_deck = g.opp_view().own_deck_len;
        g.act(ATTACK_0);
        g.settle();
        // The trigger resolves before the prize is taken or the promotion is chosen.
        assert_eq!(g.state.chooser(), Seat::P1);
        assert!(g.legal(choose("Rellor")) && g.legal(choose("Ultra Ball")));
        g.act_p1(choose("Rellor"));
        g.act_p1(choose("Ultra Ball"));
        g.act_p1(choose("Hassel"));
        g.settle();
        let ov = g.opp_view();
        assert_eq!(
            sorted(ov.own_hand.clone()),
            sorted(vec![id("Rellor"), id("Ultra Ball"), id("Hassel")])
        );
        assert_eq!(ov.own_deck_len, opp_deck - 3);
        assert!(ov.own_discard.contains(&id("Amulet of Hope")));
    }

    #[test]
    fn amulet_of_hope_may_take_fewer_cards() {
        let mut g = amulet_position(0, "Community Center").game();
        let opp_deck = g.opp_view().own_deck_len;
        g.act(ATTACK_0);
        g.settle();
        g.act_p1(choose("Lucian"));
        assert!(g.legal(Action::Done));
        g.act_p1(Action::Done);
        g.settle();
        let ov = g.opp_view();
        assert_eq!(ov.own_hand, [id("Lucian")]);
        assert_eq!(ov.own_deck_len, opp_deck - 1);
    }

    #[test]
    fn amulet_of_hope_stays_silent_without_a_knock_out_and_lively_stadium_adds_basic_hp() {
        let pos = amulet_position(0, "Lively Stadium");
        let mut g = pos.game();
        // +30 to every Basic on both sides.
        assert_eq!(g.state.effective_hp(&g.spec, 0), 100);
        assert_eq!(g.state.effective_hp(&g.spec, OPP), 100);
        assert_eq!(
            g.state.effective_hp(&g.spec, OPP_BENCH),
            30 + g.spec.def(id("Rellor")).hp
        );
        let opp_deck = g.opp_view().own_deck_len;
        g.act(ATTACK_0);
        g.settle();
        assert_eq!(g.damage(OPP), 70);
        // No search: the opponent only drew for its turn.
        assert_eq!(g.state.active_seat(), Seat::P1);
        assert_eq!(g.opp_view().own_deck_len, opp_deck - 1);
        assert_eq!(g.opp_view().own_hand, [id(AMULET_DECK_TOP[0])]);
        assert_eq!(g.slot(OPP).attached_tools, [id("Amulet of Hope")]);
    }

    #[test]
    fn lively_stadium_skips_evolved_creatures_and_ends_when_replaced() {
        let mut board = board_with("Hoothoot", "Noctowl");
        board[OWN_BENCH] = basic("Fan Rotom");
        board[OPP_BENCH] = basic("Hoothoot");
        let mut pos = position(board, &["Lively Stadium"], &[]);
        pos.stadium = None;
        let mut g = pos.game();
        assert_eq!(g.state.effective_hp(&g.spec, 0), 70);
        g.act(play("Lively Stadium"));
        assert_eq!(g.state.effective_hp(&g.spec, 0), 100);
        assert_eq!(g.state.effective_hp(&g.spec, OWN_BENCH), 100);
        assert_eq!(g.state.effective_hp(&g.spec, OPP), 100, "Stage 1 unchanged");
        assert_eq!(
            g.state.effective_hp(&g.spec, OPP_BENCH),
            100,
            "opposing Basics too"
        );

        let mut pos = position(board, &["Community Center"], &[]);
        pos.stadium = Some((card("Lively Stadium"), Seat::P1));
        let mut g = pos.game();
        assert_eq!(g.state.effective_hp(&g.spec, 0), 100);
        g.act(play("Community Center"));
        assert_eq!(g.state.effective_hp(&g.spec, 0), 70);
    }

    // ---- Hand Trimmer -------------------------------------------------------------------

    const FIVE: [&str; 5] = ["Rellor", "Ultra Ball", "Hassel", "Lucian", "Hoothoot"];

    fn trimmer(own_extra: &[&str], opp: &[&str]) -> Game {
        let mut hand = vec!["Hand Trimmer"];
        hand.extend_from_slice(own_extra);
        position(board_with("Rellor", "Dhelmise"), &hand, opp).game()
    }

    #[test]
    fn hand_trimmer_needs_a_hand_above_five() {
        assert!(!trimmer(&FIVE, &FIVE).legal(play("Hand Trimmer")));
        let mut six = FIVE.to_vec();
        six.push("Noctowl");
        assert!(trimmer(&six, &FIVE).legal(play("Hand Trimmer")));
        assert!(trimmer(&FIVE, &six).legal(play("Hand Trimmer")));
        assert!(trimmer(&[], &six).legal(play("Hand Trimmer")));
    }

    #[test]
    fn hand_trimmer_trims_the_opponent_first_then_the_user_to_five() {
        let mut seven = FIVE.to_vec();
        seven.extend(["Noctowl", "Tyme"]);
        let mut own = FIVE.to_vec();
        own.push("Fan Rotom");
        let mut g = trimmer(&own, &seven);
        g.act(play("Hand Trimmer"));
        // Opponent picks its own two discards first.
        assert_eq!(g.state.chooser(), Seat::P1);
        assert!(!g.legal(Action::Done));
        g.act_p1(choose("Noctowl"));
        g.act_p1(choose("Tyme"));
        assert_eq!(g.state.chooser(), Seat::P0);
        g.act(choose("Fan Rotom"));
        let v = g.view();
        assert_eq!(v.phase, Phase::Main);
        assert_eq!(v.own_hand.len(), 5);
        assert_eq!(v.opp_hand_len, 5);
        assert_eq!(
            sorted(v.own_discard.clone()),
            sorted(vec![id("Hand Trimmer"), id("Fan Rotom")])
        );
        assert_eq!(
            sorted(g.opp_view().own_discard.clone()),
            sorted(vec![id("Noctowl"), id("Tyme")])
        );
    }

    #[test]
    fn hand_trimmer_leaves_a_hand_of_five_or_fewer_alone() {
        let mut seven = FIVE.to_vec();
        seven.extend(["Noctowl", "Tyme"]);
        let mut g = trimmer(&["Rellor"], &seven);
        g.act(play("Hand Trimmer"));
        g.act_p1(choose("Noctowl"));
        g.act_p1(choose("Tyme"));
        let v = g.view();
        assert_eq!(v.phase, Phase::Main);
        assert_eq!(v.own_hand, [id("Rellor")]);
        assert_eq!(v.opp_hand_len, 5);

        let mut own = FIVE.to_vec();
        own.extend(["Noctowl", "Tyme"]);
        let mut g = trimmer(&own, &["Rellor"]);
        g.act(play("Hand Trimmer"));
        assert_eq!(g.state.chooser(), Seat::P0);
        g.act(choose("Noctowl"));
        g.act(choose("Tyme"));
        let v = g.view();
        assert_eq!(v.own_hand.len(), 5);
        assert_eq!(v.opp_hand_len, 1);
    }

    // ---- Community Center ---------------------------------------------------------------

    fn center(supporter_played: bool, damages: [u16; 3]) -> Game {
        let mut board = board_with("Hoothoot", "Noctowl");
        board[OWN_BENCH] = basic("Fan Rotom");
        board[OPP_BENCH] = basic("Hoothoot");
        board[0].damage = damages[0];
        board[OWN_BENCH].damage = damages[1];
        board[OPP].damage = damages[2];
        let mut pos = position(board, &[], &[]);
        pos.stadium = Some((card("Community Center"), Seat::P1));
        if supporter_played {
            pos.flags[0] |= SEAT_FLAG_SUPPORTER_PLAYED;
        }
        pos.game()
    }

    #[test]
    fn community_center_needs_a_supporter_this_turn_and_a_damaged_creature() {
        assert!(!center(false, [30, 10, 0]).legal(STADIUM_ACTION));
        assert!(!center(true, [0, 0, 30]).legal(STADIUM_ACTION));
        assert!(center(true, [0, 10, 0]).legal(STADIUM_ACTION));
    }

    #[test]
    fn community_center_heals_ten_from_each_own_creature_once_per_turn() {
        let mut g = center(true, [30, 10, 40]);
        g.act(STADIUM_ACTION);
        assert_eq!(g.view().phase, Phase::Main);
        assert_eq!(
            [g.damage(0), g.damage(OWN_BENCH), g.damage(OPP)],
            [20, 0, 40]
        );
        assert!(!g.legal(STADIUM_ACTION));
    }

    #[test]
    fn community_center_unlocks_after_playing_a_supporter_from_hand() {
        let mut board = board_with("Hoothoot", "Noctowl");
        board[OPP_BENCH] = basic("Hoothoot");
        board[0].damage = 20;
        let mut pos = position(board, &["Tyme", "Fan Rotom"], &[]);
        pos.stadium = Some((card("Community Center"), Seat::P0));
        let mut g = pos.game();
        assert!(!g.legal(STADIUM_ACTION));
        g.act(play("Tyme"));
        g.act(choose("Fan Rotom"));
        g.act_p1(Action::GuessHp { hp: 0 });
        assert!(g.legal(STADIUM_ACTION));
        g.act(STADIUM_ACTION);
        assert_eq!(g.damage(0), 10);
    }

    // ---- Tyme ---------------------------------------------------------------------------

    #[test]
    fn tyme_needs_a_creature_card_in_hand() {
        let board = board_with("Rellor", "Dhelmise");
        let g = position(board, &["Tyme", "Ultra Ball", "Psychic Energy"], &[]).game();
        assert!(!g.legal(play("Tyme")));
        let g = position(board, &["Tyme", "Tyme"], &[]).game();
        assert!(!g.legal(play("Tyme")));
        let g = position(board, &["Tyme", "Hoothoot"], &[]).game();
        assert!(g.legal(play("Tyme")));
    }

    fn tyme_game() -> Game {
        let mut pos = position(
            board_with("Rellor", "Dhelmise"),
            &["Tyme", "Hoothoot", "Noctowl", "Ultra Ball"],
            &["Lucian"],
        );
        pos.deck[0] = cards(&["Hassel", "Rellor", "Lucian", "Ultra Ball"]);
        pos.deck[1] = cards(&["Fan Rotom", "Rellor", "Hassel", "Tyme"]);
        pos.game()
    }

    #[test]
    fn tyme_offers_only_creatures_and_the_opponent_guesses_from_the_public_catalog() {
        let mut g = tyme_game();
        g.act(play("Tyme"));
        assert_eq!(
            sorted(g.legal_actions()),
            sorted(vec![choose("Hoothoot"), choose("Noctowl")])
        );
        g.act(choose("Noctowl"));
        assert_eq!(g.state.chooser(), Seat::P1);
        let guesses = g.legal_actions();
        assert!(guesses.contains(&Action::GuessHp { hp: 0 }));
        assert!(guesses.contains(&Action::GuessHp { hp: 70 }));
        assert!(guesses.contains(&Action::GuessHp { hp: 100 }));
        assert!(guesses.iter().all(|a| matches!(a, Action::GuessHp { .. })));
        assert_eq!(
            g.opp_view().announced_species,
            Some(g.spec.def(id("Noctowl")).species_id)
        );
    }

    #[test]
    fn tyme_right_guess_lets_the_opponent_draw_four_and_keeps_the_creature_in_hand() {
        let mut g = tyme_game();
        let (own_deck, opp_deck) = (g.view().own_deck_len, g.opp_view().own_deck_len);
        g.act(play("Tyme"));
        g.act(choose("Noctowl"));
        g.act_p1(Action::GuessHp { hp: 100 });
        let v = g.view();
        assert_eq!(v.phase, Phase::Main);
        assert_eq!(v.own_deck_len, own_deck);
        assert_eq!(
            sorted(v.own_hand.clone()),
            sorted(vec![id("Hoothoot"), id("Noctowl"), id("Ultra Ball")])
        );
        let ov = g.opp_view();
        assert_eq!(ov.own_deck_len, opp_deck - 4);
        assert_eq!(ov.own_hand.len(), 5);
        assert!(ov.opp_revealed_hand.contains(&id("Noctowl")));
        assert_eq!(v.own_discard, [id("Tyme")]);
    }

    #[test]
    fn tyme_wrong_guess_lets_the_user_draw_four() {
        for wrong in [0, 70] {
            let mut g = tyme_game();
            let (own_deck, opp_deck) = (g.view().own_deck_len, g.opp_view().own_deck_len);
            g.act(play("Tyme"));
            g.act(choose("Noctowl"));
            g.act_p1(Action::GuessHp { hp: wrong });
            let v = g.view();
            assert_eq!(v.own_deck_len, own_deck - 4);
            assert_eq!(count(&v.own_hand, "Noctowl"), 1);
            assert_eq!(v.own_hand.len(), 3 + 4);
            assert_eq!(g.opp_view().own_deck_len, opp_deck);
            assert_eq!(g.opp_view().own_hand.len(), 1);
        }
    }

    // ---- Fan Rotom ----------------------------------------------------------------------

    fn rotom_position(turn: u16, first_seat: Seat) -> Position<'static> {
        let mut board = board_with("Fan Rotom", "Dhelmise");
        board[OWN_BENCH] = basic("Fan Rotom");
        board[0].turn_entered = turn;
        board[OWN_BENCH].turn_entered = turn;
        let mut pos = position(board, &[], &[]);
        pos.turn = turn;
        pos.first_seat = first_seat;
        pos.deck[0] = cards(&[
            "Noctowl",
            "Dudunsparce ex",
            "Hoothoot",
            "Rellor",
            "Fan Rotom",
            "Ultra Ball",
            "Noctowl",
        ]);
        pos
    }

    #[test]
    fn fan_call_works_only_on_the_owners_first_turn() {
        assert!(rotom_position(1, Seat::P0).game().legal(ability(0)));
        assert!(rotom_position(2, Seat::P1).game().legal(ability(0)));
        assert!(!rotom_position(3, Seat::P0).game().legal(ability(0)));
        assert!(!rotom_position(4, Seat::P1).game().legal(ability(OWN_BENCH)));
    }

    #[test]
    fn fan_call_finds_up_to_three_colorless_creatures_with_at_most_100_hp() {
        let mut g = rotom_position(1, Seat::P0).game();
        let deck = g.view().own_deck_len;
        g.act(ability(0));
        assert!(
            g.legal(choose("Noctowl")),
            "Stage 1 with exactly 100 HP qualifies"
        );
        assert!(g.legal(choose("Hoothoot")));
        assert!(g.legal(choose("Fan Rotom")));
        assert!(!g.legal(choose("Dudunsparce ex")), "270 HP exceeds the cap");
        assert!(!g.legal(choose("Rellor")), "not Colorless");
        assert!(!g.legal(choose("Ultra Ball")));
        g.act(choose("Noctowl"));
        g.act(choose("Noctowl"));
        g.act(choose("Hoothoot"));
        assert_eq!(g.settle(), 1);
        let v = g.view();
        assert_eq!(v.phase, Phase::Main);
        assert_eq!(v.own_deck_len, deck - 3);
        assert_eq!(
            sorted(v.own_hand.clone()),
            sorted(vec![id("Noctowl"), id("Noctowl"), id("Hoothoot")])
        );
        // The picks are shown to the opponent.
        let shown = g.opp_view().opp_revealed_hand;
        assert_eq!(count(&shown, "Noctowl"), 2);
        assert_eq!(count(&shown, "Hoothoot"), 1);
    }

    #[test]
    fn only_one_fan_call_per_turn_across_copies() {
        let mut g = rotom_position(1, Seat::P0).game();
        assert!(g.legal(ability(OWN_BENCH)));
        g.act(ability(0));
        g.act(Action::Done);
        g.settle();
        assert!(!g.legal(ability(0)));
        assert!(!g.legal(ability(OWN_BENCH)));
    }

    #[test]
    fn fan_call_with_an_empty_deck_is_unusable() {
        let mut pos = rotom_position(1, Seat::P0);
        pos.deck[0].clear();
        pos.pad = Pad::Discard;
        assert!(!pos.game().legal(ability(0)));
    }

    #[test]
    fn assault_landing_does_nothing_without_a_stadium() {
        static ENERGY: std::sync::OnceLock<Vec<Card>> = std::sync::OnceLock::new();
        let mut board = board_with("Fan Rotom", "Noctowl");
        board[0].attached_energy = ENERGY.get_or_init(|| cards(&["Psychic Energy"]));
        board[OPP_BENCH] = basic("Hoothoot");
        for (stadium, damage) in [(None, 0), (Some("Community Center"), 70)] {
            let mut pos = position(board, &[], &[]);
            pos.stadium = stadium.map(|s| (card(s), Seat::P1));
            let mut g = pos.game();
            g.act(ATTACK_0);
            g.settle();
            assert_eq!(g.damage(OPP), damage, "{stadium:?}");
        }
    }
}
