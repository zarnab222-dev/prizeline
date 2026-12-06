//! Grass evolutions and support. Printing identities and effects follow the cited
//! Limitless pages and the February 2026 official rules.

use crate::author::{CardDraft, ability, attack, cost_c, pick, plain_attack, prog};
use crate::traits::{TRAIT_FESTIVAL, TRAIT_MEGA};
use crate::{CardProvenance, CardVerificationStatus, PrintingAlias, StandardCardEntry};
use prizeline_core::bytecode::{DamageScale, TopDeckRest};
use prizeline_core::{
    BoardFilter, CardFilter, Condition, EffectKind, Element, EnergyCost, PassiveEffect, PickDest,
    PickZone, RelSeat,
};
use prizeline_dsl::{
    BuildError, CardSupertype, CreatureStage, EffectCategory, ElementType, RulingRef, TrainerKind,
};

const fn verified(source: &'static str, note: &'static str) -> CardProvenance {
    CardProvenance {
        status: CardVerificationStatus::Verified,
        ruling: RulingRef { source, note },
    }
}

const GRASS: StandardCardEntry = StandardCardEntry {
    canonical_name: "",
    canonical_set: "",
    canonical_number: "",
    supertype: CardSupertype::Creature,
    stage: Some(CreatureStage::Basic),
    trainer_kind: None,
    energy_kind: None,
    element: Some(ElementType::Grass),
    hp: 0,
    prize_value: 1,
    trait_mask: 0,
    has_rule_box: false,
    is_ace_spec: false,
    is_tera: false,
    categories: &[EffectCategory::ActiveAttackDamage],
    provenance: verified("", ""),
};

const TRAINER: StandardCardEntry = StandardCardEntry {
    supertype: CardSupertype::Trainer,
    stage: None,
    element: None,
    ..GRASS
};

pub const ENTRIES: &[StandardCardEntry] = &[
    StandardCardEntry {
        canonical_name: "Bayleef",
        canonical_set: "ASC",
        canonical_number: "9",
        stage: Some(CreatureStage::Stage1),
        hp: 100,
        provenance: verified(
            "https://limitlesstcg.com/cards/ASC/9",
            "Two Grass units pay for a 60-damage attack.",
        ),
        ..GRASS
    },
    StandardCardEntry {
        canonical_name: "Meganium",
        canonical_set: "MEG",
        canonical_number: "10",
        stage: Some(CreatureStage::Stage2),
        hp: 160,
        categories: &[
            EffectCategory::ActiveAttackDamage,
            EffectCategory::ContinuousStatModifier,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/MEG/10",
            "Each friendly basic Grass attachment supplies two units regardless of the number of Wild Growth abilities in play.",
        ),
        ..GRASS
    },
    StandardCardEntry {
        canonical_name: "Applin",
        canonical_set: "SCR",
        canonical_number: "12",
        hp: 40,
        provenance: verified(
            "https://limitlesstcg.com/cards/SCR/12",
            "One Grass unit pays for 20 damage.",
        ),
        ..GRASS
    },
    StandardCardEntry {
        canonical_name: "Dipplin",
        canonical_set: "TWM",
        canonical_number: "18",
        stage: Some(CreatureStage::Stage1),
        hp: 80,
        trait_mask: TRAIT_FESTIVAL,
        categories: &[
            EffectCategory::ActiveAttackDamage,
            EffectCategory::ContinuousStatModifier,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/TWM/18",
            "Each friendly bench slot occupied adds 20 damage. Festival Grounds permits a second attack, including after a replacement is promoted.",
        ),
        ..GRASS
    },
    StandardCardEntry {
        canonical_name: "Hydrapple ex",
        canonical_set: "SCR",
        canonical_number: "14",
        stage: Some(CreatureStage::Stage2),
        hp: 330,
        has_rule_box: true,
        prize_value: 2,
        categories: &[
            EffectCategory::ActiveAttackDamage,
            EffectCategory::ContinuousStatModifier,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/SCR/14",
            "Each copy can attach a basic Grass card from hand and heal the recipient by 30. The attack adds 30 per friendly Grass Energy unit to its base 30.",
        ),
        ..GRASS
    },
    StandardCardEntry {
        canonical_name: "Celebi",
        canonical_set: "MEG",
        canonical_number: "12",
        hp: 80,
        categories: &[
            EffectCategory::DeckSearchAndShuffle,
            EffectCategory::ActiveAttackDamage,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/MEG/12",
            "The first attack finds up to three Grass creatures or Stadiums in any mixture, reveals the choices, then randomizes the deck. The second deals 30.",
        ),
        ..GRASS
    },
    StandardCardEntry {
        canonical_name: "Bug Catching Set",
        canonical_set: "TWM",
        canonical_number: "143",
        trainer_kind: Some(TrainerKind::Item),
        categories: &[EffectCategory::DeckSearchAndShuffle],
        provenance: verified(
            "https://limitlesstcg.com/cards/TWM/143",
            "Inspect seven. Move zero to two revealed Grass creatures or basic Grass Energy to hand, then shuffle the remaining deck.",
        ),
        ..TRAINER
    },
    StandardCardEntry {
        canonical_name: "Briar",
        canonical_set: "SCR",
        canonical_number: "132",
        trainer_kind: Some(TrainerKind::Supporter),
        categories: &[EffectCategory::PlayRestrictionLock],
        provenance: verified(
            "https://limitlesstcg.com/cards/SCR/132",
            "Requires two opposing Prizes remaining. For this turn a friendly Tera attacker earns a bonus Prize when its damage knocks out the opposing Active.",
        ),
        ..TRAINER
    },
    StandardCardEntry {
        canonical_name: "Tapu Bulu",
        canonical_set: "SFA",
        canonical_number: "6",
        hp: 140,
        provenance: verified(
            "https://limitlesstcg.com/cards/SFA/6",
            "Deals 220 to the defender and 30 recoil to the attacker.",
        ),
        ..GRASS
    },
    StandardCardEntry {
        canonical_name: "Mega Meganium ex",
        canonical_set: "ASC",
        canonical_number: "10",
        stage: Some(CreatureStage::Stage2),
        hp: 360,
        has_rule_box: true,
        prize_value: 3,
        trait_mask: TRAIT_MEGA,
        provenance: verified(
            "https://limitlesstcg.com/cards/ASC/10",
            "Three Colorless pay for 70 damage plus 50 per Grass unit on the attacker.",
        ),
        ..GRASS
    },
    StandardCardEntry {
        canonical_name: "Kakuna",
        canonical_set: "CRI",
        canonical_number: "2",
        stage: Some(CreatureStage::Stage1),
        hp: 80,
        categories: &[
            EffectCategory::ActiveAttackDamage,
            EffectCategory::ContinuousStatModifier,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/CRI/2",
            "Reduce incoming attack damage by 20 after type modifiers. A single Grass pays for 20 damage.",
        ),
        ..GRASS
    },
    StandardCardEntry {
        canonical_name: "Beedrill ex",
        canonical_set: "CRI",
        canonical_number: "3",
        stage: Some(CreatureStage::Stage2),
        hp: 310,
        has_rule_box: true,
        prize_value: 2,
        provenance: verified(
            "https://limitlesstcg.com/cards/CRI/3",
            "One Grass pays for 110 damage per friendly Beedrill or Beedrill ex in play, including the attacker.",
        ),
        ..GRASS
    },
    StandardCardEntry {
        canonical_name: "Rabsca",
        canonical_set: "TEF",
        canonical_number: "24",
        stage: Some(CreatureStage::Stage1),
        hp: 70,
        categories: &[
            EffectCategory::ActiveAttackDamage,
            EffectCategory::PreventBenchAttackDamage,
            EffectCategory::PreventBenchCounters,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/TEF/24",
            "Opposing attacks cannot damage or apply effects to the friendly Bench. For one Grass, deal 10 plus 30 per Energy unit on the defender.",
        ),
        ..GRASS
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
    alias("MEP", "1", "MEG", "10"),
    alias("PRE", "9", "SCR", "12"),
    alias("PRE", "10", "TWM", "18"),
    alias("TWM", "170", "TWM", "18"),
    alias("PRE", "11", "SCR", "14"),
    alias("SCR", "156", "SCR", "14"),
    alias("SCR", "167", "SCR", "14"),
    alias("PRE", "102", "TWM", "143"),
    alias("PRE", "100", "SCR", "132"),
    alias("SCR", "163", "SCR", "132"),
    alias("SCR", "171", "SCR", "132"),
    alias("SFA", "65", "SFA", "6"),
];

// The compiler assigns species IDs from each name's first printing. An absent
// species resolves to zero, which belongs to no creature in the Standard pool.
fn beedrill_filter(lookup: impl Fn(&str) -> Option<prizeline_core::CardDefId>) -> BoardFilter {
    let species = |name| lookup(name).map_or(0, |id| id.0 + 1);
    BoardFilter::TwoSpecies(species("Beedrill"), species("Beedrill ex"))
}

pub fn author_card(entry: &StandardCardEntry) -> Option<Result<CardDraft, BuildError>> {
    use Element::Grass;
    use RelSeat::Actor;

    let creature = |retreat, evolves_from| CardDraft {
        weakness: Some(Element::Fire),
        retreat,
        evolves_from,
        ..CardDraft::default()
    };
    let leaf = EnergyCost::single(Grass, 1, 0);
    let built: Result<Option<CardDraft>, BuildError> = (|| {
        Ok(Some(match (entry.canonical_set, entry.canonical_number) {
            ("ASC", "9") => CardDraft {
                attacks: vec![plain_attack(EnergyCost::single(Grass, 2, 0), 60)?],
                ..creature(2, Some("Chikorita"))
            },
            ("MEG", "10") => CardDraft {
                passive: PassiveEffect::BasicEnergyProvidesDouble(Grass),
                attacks: vec![plain_attack(EnergyCost::single(Grass, 2, 2), 140)?],
                ..creature(2, Some("Bayleef"))
            },
            ("SCR", "12") => CardDraft {
                attacks: vec![plain_attack(leaf, 20)?],
                ..creature(1, None)
            },
            ("TWM", "18") => CardDraft {
                passive: PassiveEffect::AllowSecondAttackWhileConditionShieldStadium,
                attacks: vec![attack(leaf, 0, |b| {
                    b.deal_scaled_damage(
                        0,
                        20,
                        DamageScale::BoardCount(Actor, BoardFilter::BenchOnly),
                        false,
                    );
                })?],
                ..creature(2, Some("Applin"))
            },
            ("SCR", "14") => {
                let grass_card = CardFilter::BasicEnergyOfElement(Grass);
                CardDraft {
                    ability: Some(ability(None, false, |b| {
                        b.precondition(Condition::HasZoneMatching {
                            seat: Actor,
                            zone: PickZone::Hand,
                            filter: grass_card,
                            min: 1,
                        })
                        .attach_to_distinct_targets(
                            PickZone::Hand,
                            grass_card,
                            BoardFilter::Any,
                            1,
                            1,
                            0,
                            false,
                            30,
                        );
                    })?),
                    attacks: vec![attack(cost_c(2), 30, |b| {
                        b.deal_scaled_damage(
                            30,
                            30,
                            DamageScale::OwnBoardEnergyOfElement(Some(Grass)),
                            false,
                        );
                    })?],
                    ..creature(3, Some("Dipplin"))
                }
            }
            ("MEG", "12") => CardDraft {
                attacks: vec![
                    attack(leaf, 0, |b| {
                        pick(
                            b,
                            PickZone::Deck,
                            CardFilter::CreatureOrStadiumOfElement(Grass),
                            0,
                            3,
                            PickDest::ActorHand,
                            true,
                        );
                        b.shuffle_deck(Actor);
                    })?,
                    plain_attack(leaf, 30)?,
                ],
                ..creature(1, None)
            },
            ("TWM", "143") => CardDraft {
                trainer: Some(prog(|b| {
                    b.precondition(Condition::DeckNonEmpty(Actor))
                        .top_deck_pick_revealed(
                            7,
                            0,
                            2,
                            CardFilter::CreatureOrBasicEnergyOfElement(Grass),
                            TopDeckRest::ShuffleIntoDeck,
                        );
                })?),
                ..CardDraft::default()
            },
            ("SCR", "132") => CardDraft {
                trainer: Some(prog(|b| {
                    b.precondition(Condition::OppPrizesEqual(2))
                        .add_seat_lock(EffectKind::ExtraPrizeOnActiveKoIfTera, 1);
                })?),
                ..CardDraft::default()
            },
            ("SFA", "6") => CardDraft {
                attacks: vec![attack(EnergyCost::single(Grass, 2, 2), 220, |b| {
                    b.deal_active_damage(220).self_attack_damage(30);
                })?],
                ..creature(3, None)
            },
            ("ASC", "10") => CardDraft {
                attacks: vec![attack(cost_c(3), 70, |b| {
                    b.deal_scaled_damage(
                        70,
                        50,
                        DamageScale::HostEnergyOfElement(Some(Grass)),
                        false,
                    );
                })?],
                ..creature(2, Some("Bayleef"))
            },
            ("CRI", "2") => CardDraft {
                passive: PassiveEffect::DamageReductionFromAttacks { amount: 20 },
                attacks: vec![plain_attack(leaf, 20)?],
                ..creature(3, Some("Weedle"))
            },
            ("CRI", "3") => CardDraft {
                attacks: vec![attack(leaf, 0, |b| {
                    let bees = beedrill_filter(crate::worlds_2026::card_def_id);
                    b.deal_scaled_damage(0, 110, DamageScale::BoardCount(Actor, bees), false);
                })?],
                ..creature(1, Some("Kakuna"))
            },
            ("TEF", "24") => CardDraft {
                passive: PassiveEffect::PreventBenchDamageAndEffectsAll,
                attacks: vec![attack(leaf, 10, |b| {
                    b.deal_scaled_damage(10, 30, DamageScale::OppActiveAttachedEnergy, false);
                })?],
                ..creature(1, Some("Rellor"))
            },
            _ => return Ok(None),
        }))
    })();
    built.transpose()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        PrintingId, compile_standard_card_pool, resolve_printing, worlds_2026::card_def_id,
    };
    use prizeline_core::{
        Action, CardDefId, ChanceSpec, FormatConfig, MAX_BOARD_SLOTS, MatchSpec, MatchState,
        PlayerView, PublicEvent, Seat, SettledBoardSlot, SettledMainSnapshot, StepOutcome,
        active_slot,
    };

    type Card = (CardDefId, i32);
    const OPP: usize = active_slot(Seat::P1);
    const ATTACK: Action = Action::Attack { attack_idx: 0 };
    fn printing(set: &str, num: &str) -> CardDefId {
        CardDefId(resolve_printing(&PrintingId::new(set, num)).unwrap() as u16)
    }
    fn card(name: &str) -> Card {
        (card_def_id(name).unwrap(), 0)
    }
    fn choose(card: Card) -> Action {
        Action::ChooseCardDef { def_id: card.0 }
    }
    fn slot(root: Card, attached_energy: &[Card]) -> SettledBoardSlot<'_> {
        SettledBoardSlot {
            root: Some(root),
            attached_energy,
            turn_entered: 1,
            ..Default::default()
        }
    }

    // Deterministic public positions with a conserved multiset and known deck prefix.
    struct Position<'a> {
        board: [SettledBoardSlot<'a>; MAX_BOARD_SLOTS],
        hand: &'a [Card],
        top: &'a [Card],
        opp_prizes: usize,
        festival: bool,
    }

    impl<'a> Position<'a> {
        fn new(attacker: Card, energy: &'a [Card]) -> Self {
            let mut board = [SettledBoardSlot::default(); MAX_BOARD_SLOTS];
            board[0] = slot(attacker, energy);
            board[OPP] = slot(card("Hydrapple ex"), &[]);
            Self {
                board,
                hand: &[],
                top: &[],
                opp_prizes: 6,
                festival: false,
            }
        }

        fn game(&self) -> Game {
            let mut pool = compile_standard_card_pool().unwrap();
            let stadium = self.festival.then(|| {
                // Festival Grounds belongs to the parallel Festival shard. Exercise its
                // actual printing when available, otherwise use its exact Stadium passive.
                let id = card_def_id("Festival Grounds").unwrap_or_else(|| {
                    let template = printing("MEG", "117");
                    let mut fixture = pool.card_defs[template.0 as usize];
                    fixture.id = CardDefId(pool.card_defs.len() as u16);
                    fixture.passive = PassiveEffect::ClearAndPreventConditionsWithEnergyStadium;
                    pool.card_defs.push(fixture);
                    fixture.id
                });
                (id, 0, Seat::P0)
            });
            let filler = card("Psychic Energy");
            let all_prizes = [filler; 6];
            let prizes = [&all_prizes[..], &all_prizes[..self.opp_prizes]];
            let hands = [self.hand, &all_prizes[self.opp_prizes..]];
            let make_deck = |seat: usize, slots: &[SettledBoardSlot<'_>], prefix: &[Card]| {
                let mut defs: Vec<_> = slots
                    .iter()
                    .flat_map(|s| {
                        s.root
                            .iter()
                            .chain(s.attached_energy)
                            .chain(s.under_evolutions)
                    })
                    .chain(hands[seat])
                    .chain(prizes[seat])
                    .map(|c| c.0)
                    .collect();
                if let Some((id, _, owner)) = stadium
                    && seat == owner as usize
                {
                    defs.push(id);
                }
                let mut pile = prefix.to_vec();
                pile.push(card("Latias ex")); // Both original decks require a Basic.
                pile.resize(60 - defs.len(), filler);
                defs.extend(pile.iter().map(|c| c.0));
                (defs, pile)
            };
            let (own, own_pile) = make_deck(0, &self.board[..OPP], self.top);
            let (opp, opp_pile) = make_deck(1, &self.board[OPP..], &[]);
            let spec = MatchSpec::with_programs(
                FormatConfig::STANDARD_2026_02,
                pool.card_defs,
                pool.programs,
                &own,
                &opp,
            )
            .unwrap();
            let snap = SettledMainSnapshot {
                run_seed: 71,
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
                board_slots: &self.board,
                hand: hands,
                discard: [&[]; 2],
                lost: [&[]; 2],
                deck: [&own_pile, &opp_pile],
                prizes,
            };
            let (state, _) = MatchState::from_settled_main_snapshot(&spec, &snap).unwrap();
            Game { spec, state }
        }
    }

    struct Game {
        spec: MatchSpec,
        state: MatchState,
    }
    impl Game {
        fn act(&mut self, action: Action) -> StepOutcome {
            let out = self.state.apply_action(&self.spec, action).unwrap();
            self.state.verify_invariants().unwrap();
            out
        }
        fn view(&self) -> PlayerView {
            self.state.player_view(&self.spec, Seat::P0)
        }
        fn damage(&self, slot: usize) -> u16 {
            self.view().board[slot].as_ref().unwrap().damage
        }
        fn shuffle(&mut self, out: StepOutcome, expected_len: u8) {
            assert_eq!(
                out,
                StepOutcome::Chance {
                    spec: ChanceSpec::MacroShuffle {
                        seat: Seat::P0,
                        pile_len: expected_len
                    },
                    outcomes: 1
                }
            );
            self.state.apply_chance(&self.spec, 0).unwrap();
            self.state.verify_invariants().unwrap();
        }
    }

    #[test]
    fn verified_pool_renders_programs_and_resolves_printings_and_evolutions() {
        let pool = compile_standard_card_pool().unwrap();
        for entry in ENTRIES {
            assert_eq!(entry.provenance.status, CardVerificationStatus::Verified);
            assert_eq!(
                entry.provenance.ruling.source,
                format!(
                    "https://limitlesstcg.com/cards/{}/{}",
                    entry.canonical_set, entry.canonical_number
                )
            );
            prizeline_dsl::verify_ruling_ref(&entry.provenance.ruling).unwrap();
            let i = printing(entry.canonical_set, entry.canonical_number).0 as usize;
            let def = &pool.card_defs[i];
            let text = &pool.card_text[i];
            let programs = def
                .attacks
                .iter()
                .flatten()
                .filter_map(|a| a.program)
                .chain(def.trainer_program)
                .chain(def.ability.and_then(|a| a.program));
            for pid in programs {
                let program = &pool.programs[pid.0 as usize];
                prizeline_dsl::verify_program(program).unwrap();
                assert!(text.contains(&prizeline_dsl::render_program_text(program)));
            }
            assert!(!text.contains("No effect."));
        }
        for alias in PRINTING_ALIASES {
            assert_eq!(
                printing(alias.set, alias.number),
                printing(alias.canonical_set, alias.canonical_number)
            );
        }
        let def = |set, num| &pool.card_defs[printing(set, num).0 as usize];
        for ((set, num), (base_set, base_num)) in [
            (("ASC", "9"), ("MEG", "8")),
            (("MEG", "10"), ("ASC", "9")),
            (("TWM", "18"), ("SCR", "12")),
            (("SCR", "14"), ("TWM", "18")),
        ] {
            assert_eq!(
                def(set, num).evolves_from_species,
                Some(def(base_set, base_num).species_id)
            );
        }
        assert_ne!(printing("TWM", "17"), printing("SCR", "12"));
        assert_eq!(def("TWM", "17").species_id, def("SCR", "12").species_id);
        assert_eq!(def("TWM", "18").trait_mask, TRAIT_FESTIVAL);
        assert_eq!(def("SCR", "14").prize_value, 2);
        assert!(def("SCR", "14").has_rule_box && !def("SCR", "14").is_tera);
    }

    #[test]
    fn wave_five_evolutions_match_printed_stats_costs_and_rule_boxes() {
        let pool = compile_standard_card_pool().unwrap();
        let grass = EnergyCost::single(Element::Grass, 1, 0);
        for (set, number, base, stage, hp, retreat, prizes, traits, cost) in [
            (
                "ASC",
                "10",
                "Bayleef",
                prizeline_core::Stage::Stage2,
                360,
                2,
                3,
                TRAIT_MEGA,
                cost_c(3),
            ),
            (
                "CRI",
                "2",
                "Weedle",
                prizeline_core::Stage::Stage1,
                80,
                3,
                1,
                0,
                grass,
            ),
            (
                "CRI",
                "3",
                "Kakuna",
                prizeline_core::Stage::Stage2,
                310,
                1,
                2,
                0,
                grass,
            ),
            (
                "TEF",
                "24",
                "Rellor",
                prizeline_core::Stage::Stage1,
                70,
                1,
                1,
                0,
                grass,
            ),
        ] {
            let def = &pool.card_defs[printing(set, number).0 as usize];
            let parent = &pool.card_defs[card(base).0.0 as usize];
            assert_eq!(
                (def.evolves_from_species, def.stage),
                (Some(parent.species_id), Some(stage))
            );
            assert_eq!(
                (def.hp, def.retreat_cost, def.prize_value),
                (hp, retreat, prizes)
            );
            assert_eq!((def.has_rule_box, def.trait_mask), (prizes > 1, traits));
            assert_eq!(
                (def.element, def.weakness, def.resistance),
                (Element::Grass, Some(Element::Fire), None)
            );
            assert_eq!(def.attacks[0].unwrap().cost, cost);
            assert!(def.attacks[1].is_none());
        }
    }

    #[test]
    fn giant_bouquet_counts_only_grass_units_on_the_attacker() {
        let grass = card("Grass Energy");
        let water = card("Water Energy");
        let off_type = [water; 3];
        let mixed = [grass, water];
        let wildcard = [(printing("TWM", "167"), 0), water, water];
        let bench = [grass; 2];
        let mut pos = Position::new(card("Mega Meganium ex"), &off_type);
        pos.board[1] = slot(card("Meganium"), &bench);
        pos.board[OPP].attached_energy = &bench;
        for (attached, expected) in [(&off_type[..], 70), (&mixed[..], 170), (&wildcard[..], 120)] {
            pos.board[0].attached_energy = attached;
            let mut game = pos.game();
            game.act(ATTACK);
            assert_eq!(game.damage(OPP), expected);
        }
        pos.board[1] = slot(card("Tapu Bulu"), &bench);
        pos.board[0].attached_energy = &mixed;
        assert!(!pos.game().view().legal_actions.contains(&ATTACK));
    }

    #[test]
    fn exoskeleton_reduces_damage_after_weakness_and_floors_at_zero() {
        let fire = [card("Fire Energy")];
        let mut pos = Position::new((printing("MEP", "38"), 0), &fire);
        pos.board[OPP] = slot(card("Kakuna"), &[]);
        let mut game = pos.game();
        game.act(ATTACK);
        assert_eq!(game.damage(OPP), 40); // 30 doubled for Fire weakness, then reduced by 20.

        let grass = [card("Grass Energy")];
        pos.board[0] = slot(card("Kakuna"), &grass);
        let mut game = pos.game();
        game.act(ATTACK);
        assert_eq!(game.damage(OPP), 0);
        pos.board[OPP] = slot(card("Hydrapple ex"), &[]);
        pos.board[OPP + 1] = slot(card("Kakuna"), &[]);
        let mut game = pos.game();
        game.act(ATTACK);
        assert_eq!(game.damage(OPP), 20);
    }

    #[test]
    fn rumbling_bees_counts_friendly_matching_roots_including_the_attacker() {
        let bee = card("Beedrill ex");
        let grass = [card("Grass Energy")];
        let mut pos = Position::new(bee, &grass);
        pos.board[OPP + 1] = slot(bee, &[]);
        pos.board[1] = slot(card("Kakuna"), &[]);
        let mut game = pos.game();
        game.act(ATTACK);
        assert_eq!(game.damage(OPP), 110);

        pos.board[2] = slot(bee, &[]);
        let mut game = pos.game();
        game.act(ATTACK);
        assert_eq!(game.damage(OPP), 220);
        assert!(game.spec.card_defs.iter().all(|def| def.species_id != 0));

        // Synthetic catalog with an ordinary printing as well as the ex.
        let names = ["Weedle", "Beedrill ex", "Kakuna", "Beedrill", "Beedrill ex"];
        let both = beedrill_filter(|name| {
            names
                .iter()
                .position(|&n| n == name)
                .map(|i| CardDefId(i as u16))
        });
        assert_eq!(both, BoardFilter::TwoSpecies(4, 2));
    }

    #[test]
    fn psychic_counts_units_on_the_defending_active_only() {
        let grass = [card("Grass Energy")];
        let mixed = [grass[0], card("Psychic Energy")];
        let mut pos = Position::new(card("Rabsca"), &grass);
        pos.board[OPP + 1] = slot(card("Meganium"), &grass);
        for (attached, expected) in [(&[][..], 10), (&mixed[..], 100)] {
            pos.board[OPP].attached_energy = attached;
            let mut game = pos.game();
            game.act(ATTACK);
            assert_eq!(game.damage(OPP), expected);
        }
    }

    #[test]
    fn spherical_shield_covers_bench_attack_damage_and_effects_including_rule_boxes() {
        let energy = [
            card("Fire Energy"),
            card("Psychic Energy"),
            card("Grass Energy"),
        ];
        let mut pos = Position::new(card("Dartrix"), &energy);
        let target = Action::ChooseSlot {
            slot: (OPP + 1) as u8,
        };
        pos.board[OPP + 1] = slot(card("Beedrill ex"), &[]);
        for (provider, snipe, counters) in [("Kakuna", 90, 60), ("Rabsca", 0, 0)] {
            pos.board[OPP + 2] = slot(card(provider), &[]);
            pos.board[0] = slot(card("Dartrix"), &energy);
            let mut game = pos.game();
            game.act(Action::Attack { attack_idx: 1 });
            game.act(target);
            assert_eq!(game.damage(OPP + 1), snipe);

            pos.board[0] = slot(card("Dragapult ex"), &energy);
            let mut game = pos.game();
            game.act(Action::Attack { attack_idx: 1 });
            for _ in 0..6 {
                game.act(target);
            }
            assert_eq!((game.damage(OPP), game.damage(OPP + 1)), (200, counters));
        }
        // Ability effects still reach the Bench.
        pos.board[1] = slot(card("Dusclops"), &[]);
        let mut game = pos.game();
        game.act(Action::UseAbility { slot: 1 });
        game.act(target);
        assert_eq!(game.damage(OPP + 1), 50);
    }

    #[test]
    fn plain_attacks_require_printed_grass_costs_and_deal_printed_damage() {
        let grass = [card("Grass Energy"); 2];
        let water = [card("Water Energy"); 2];
        for (id, cost, index, damage) in [
            (printing("ASC", "9"), 2, 0, 60),
            (printing("SCR", "12"), 1, 0, 20),
            (printing("MEG", "12"), 1, 1, 30),
        ] {
            let attack = Action::Attack { attack_idx: index };
            let mut pos = Position::new((id, 0), &water[..cost]);
            assert!(!pos.game().view().legal_actions.contains(&attack));
            pos.board[0].attached_energy = &grass[..cost - 1];
            assert!(!pos.game().view().legal_actions.contains(&attack));
            pos.board[0].attached_energy = &grass[..cost];
            let mut game = pos.game();
            game.act(attack);
            assert_eq!(game.damage(OPP), damage);
        }
    }

    #[test]
    fn wild_growth_supplies_two_units_per_basic_grass_only_on_its_own_side() {
        let grass = [card("Grass Energy"); 2];
        let mixed = [card("Grass Energy"), card("Water Energy")];
        let mut pos = Position::new(card("Meganium"), &grass[..1]);
        pos.board[1] = slot(card("Meganium"), &mixed);
        pos.board[OPP].attached_energy = &grass;
        let g = pos.game();
        let pool = |slot| g.state.attached_energy_pool(&g.spec, slot);
        assert_eq!(pool(0)[Element::Grass as usize], 2);
        assert_eq!(pool(1)[Element::Grass as usize], 2);
        assert_eq!(pool(1)[Element::Water as usize], 1);
        assert_eq!(pool(OPP)[Element::Grass as usize], 2);
        assert!(!g.view().legal_actions.contains(&ATTACK));
        pos.board[0].attached_energy = &grass;
        let mut g = pos.game();
        g.act(ATTACK);
        assert_eq!(g.damage(OPP), 140);
    }

    #[test]
    fn ripening_charge_is_per_copy_heals_the_recipient_and_feeds_syrup_storm() {
        let grass = card("Grass Energy");
        let energy = [card("Water Energy"); 2];
        let hand = [grass, grass, energy[0]];
        let mut pos = Position::new(card("Hydrapple ex"), &energy);
        pos.board[1] = slot(card("Hydrapple ex"), &[]);
        pos.board[2] = slot(card("Meganium"), &[]);
        pos.board[2].damage = 50;
        pos.board[0].damage = 40;
        pos.board[OPP].attached_energy = &hand[..1];
        assert!(
            !pos.game()
                .view()
                .legal_actions
                .contains(&Action::UseAbility { slot: 0 })
        );
        pos.hand = &hand;
        let mut g = pos.game();
        for (source, target, remaining) in [(0, 2, 20), (1, 2, 0)] {
            let ability = Action::UseAbility { slot: source };
            g.act(ability);
            g.act(Action::ChooseSlot { slot: target });
            assert_eq!(g.view().legal_actions, [choose(grass)]);
            g.act(choose(grass));
            assert!(!g.view().legal_actions.contains(&ability));
            assert_eq!(g.damage(target as usize), remaining);
            assert_eq!(g.damage(0), 40);
        }
        assert_eq!(
            g.view().board[2].as_ref().unwrap().attached_energy,
            [grass.0, grass.0]
        );
        g.act(ATTACK);
        assert_eq!(g.damage(OPP), 150); // 30 + four friendly Grass units times 30.
    }

    #[test]
    fn festival_lead_counts_own_bench_and_allows_exactly_one_more_attack_after_promotion() {
        let grass = [card("Grass Energy")];
        let mut pos = Position::new(card("Dipplin"), &grass);
        pos.board[1] = slot(card("Celebi"), &[]);
        pos.board[2] = slot(card("Tapu Bulu"), &[]);
        pos.board[OPP + 1] = slot(card("Meganium"), &[]);
        let mut control = pos.game();
        control.act(ATTACK);
        assert_eq!(control.damage(OPP), 40);
        assert_eq!(control.view().active_seat, Seat::P1);

        pos.festival = true;
        pos.board[OPP] = slot((printing("SCR", "12"), 0), &[]);
        let mut g = pos.game();
        g.act(ATTACK);
        assert_eq!(g.view().own_prizes_len, 5);
        g.act(Action::ChooseSlot {
            slot: (OPP + 1) as u8,
        });
        let view = g.view();
        assert!(view.second_attack_only);
        assert_eq!(view.legal_actions, [ATTACK, Action::EndTurn]);
        g.act(ATTACK);
        assert_eq!(g.damage(OPP), 40);
        assert_eq!(g.view().active_seat, Seat::P1);
    }

    #[test]
    fn wood_hammer_deals_attack_damage_and_recoil() {
        let energy = [
            card("Grass Energy"),
            card("Grass Energy"),
            card("Water Energy"),
            card("Water Energy"),
        ];
        let mut pos = Position::new(card("Tapu Bulu"), &energy[..3]);
        assert!(!pos.game().view().legal_actions.contains(&ATTACK));
        pos.board[0].attached_energy = &energy;
        let mut g = pos.game();
        g.act(ATTACK);
        assert_eq!((g.damage(OPP), g.damage(0)), (220, 30));
    }

    #[test]
    fn traverse_time_reveals_any_mix_of_up_to_three_creatures_and_stadiums() {
        let grass = [card("Grass Energy")];
        let top = [
            card("Bayleef"),
            card("Forest of Vitality"),
            card("Meganium"),
            grass[0],
            card("Latias ex"),
        ];
        let mut pos = Position::new(card("Celebi"), &grass);
        pos.top = &top;
        for picks in [0, 3] {
            let mut g = pos.game();
            let before = g.view().own_deck_len;
            g.act(ATTACK);
            let options = g.view().legal_actions;
            assert_eq!(options.len(), 4);
            for c in &top[..3] {
                assert!(options.contains(&choose(*c)));
            }
            assert!(options.contains(&Action::Done));
            let mut out = None;
            for c in &top[..picks] {
                out = Some(g.act(choose(*c)));
            }
            let out = out.unwrap_or_else(|| g.act(Action::Done));
            g.shuffle(out, before - picks as u8);
            for c in &top[..picks] {
                assert!(g.view().own_hand.contains(&c.0));
                assert!(g.view().public_events.contains(&PublicEvent::SearchReveal {
                    seat: Seat::P0,
                    def_id: c.0
                }));
            }
        }
    }

    #[test]
    fn bug_catching_set_privately_inspects_seven_reveals_picks_and_shuffles_the_whole_deck() {
        let hand = [card("Bug Catching Set")];
        let top = [
            card("Bayleef"),
            card("Water Energy"),
            card("Latias ex"),
            card("Forest of Vitality"),
            card("Psychic Energy"),
            card("Legacy Energy"),
            card("Grass Energy"),
            card("Celebi"),
        ];
        let mut pos = Position::new(card("Tapu Bulu"), &[]);
        pos.hand = &hand;
        pos.top = &top;
        for picks in [0, 1, 2] {
            let mut g = pos.game();
            let before = g.view().own_deck_len;
            g.act(Action::PlayTrainer { def_id: hand[0].0 });
            let view = g.view();
            assert_eq!(view.own_revealed.len(), 7);
            let opp = g.state.player_view(&g.spec, Seat::P1);
            assert!(opp.own_revealed.is_empty() && opp.public_events.is_empty());
            let legal = view.legal_actions;
            assert_eq!(legal.len(), 3);
            for action in [choose(top[0]), choose(top[6]), Action::Done] {
                assert!(legal.contains(&action));
            }
            let selected = [top[0], top[6]];
            let mut out = None;
            for c in &selected[..picks] {
                out = Some(g.act(choose(*c)));
            }
            let out = if picks < 2 {
                g.act(Action::Done)
            } else {
                out.unwrap()
            };
            g.shuffle(out, before - picks as u8);
            assert_eq!(g.view().own_hand.len(), picks);
            let events = g.state.player_view(&g.spec, Seat::P1).public_events;
            assert_eq!(events.len(), picks);
            for c in &selected[..picks] {
                assert!(g.view().own_hand.contains(&c.0));
                assert!(events.contains(&PublicEvent::SearchReveal {
                    seat: Seat::P0,
                    def_id: c.0
                }));
            }
        }
    }

    #[test]
    fn briar_requires_exactly_two_opposing_prizes_and_a_tera_damage_ko_for_the_bonus() {
        let hand = [card("Briar")];
        let grass = [card("Grass Energy"); 3];
        let mut pos = Position::new(card("Teal Mask Ogerpon ex"), &grass);
        pos.hand = &hand;
        pos.board[OPP] = slot((printing("SCR", "12"), 0), &[]);
        pos.board[OPP + 1] = slot(card("Tapu Bulu"), &[]);
        let play = Action::PlayTrainer { def_id: hand[0].0 };
        for count in [1, 3] {
            pos.opp_prizes = count;
            assert!(!pos.game().view().legal_actions.contains(&play));
        }
        pos.opp_prizes = 2;
        for (attacker, earned) in [(card("Teal Mask Ogerpon ex"), 2), (card("Bayleef"), 1)] {
            pos.board[0] = slot(attacker, &grass);
            let mut g = pos.game();
            g.act(play);
            g.act(ATTACK);
            assert_eq!(g.view().own_prizes_len, 6 - earned);
            assert!(
                g.state
                    .legal_actions(&g.spec)
                    .contains(&Action::ChooseSlot {
                        slot: (OPP + 1) as u8
                    })
            );
        }
    }
}
