//! Independently verified Standard printings for the Wave 3d shard (Excadrill / Metal / Techs).
//!
//! Every card is authored from its public Limitless printing (cited per entry) and the
//! official rulebook. Cards whose printed effect has no exact IR primitive are left out
//! rather than approximated: Metagross (CRI 61) needs an opponent-chosen Active switch,
//! Empoleon ex (PFL 70) evolves from an unregistered Prinplup, and Spiritomb (PBL 35)
//! needs a counter multiplier that forces exactly two targets.

use crate::{
    CardProvenance, CardVerificationStatus, PrintingAlias, StandardCardEntry,
    author::{CardDraft, ability, attack, pick, plain_attack, prog, trigger},
    traits::{TRAIT_MEGA, TRAIT_TEAM_ROCKET},
};
use prizeline_core::{
    BoardFilter, CardFilter, Condition, Element, EnergyCost, PassiveEffect, PickDest, PickZone,
    RelSeat::{Actor, Opponent},
    TriggerKind,
    bytecode::{HostLockKind, TopDeckRest},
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

const BASE: StandardCardEntry = StandardCardEntry {
    canonical_name: "",
    canonical_set: "",
    canonical_number: "",
    supertype: CardSupertype::Creature,
    stage: None,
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

const CREATURE: StandardCardEntry = StandardCardEntry {
    supertype: CardSupertype::Creature,
    stage: Some(CreatureStage::Basic),
    categories: &[Effect::ActiveAttackDamage],
    ..BASE
};

const TRAINER: StandardCardEntry = StandardCardEntry {
    supertype: CardSupertype::Trainer,
    ..BASE
};

pub const ENTRIES: &[StandardCardEntry] = &[
    StandardCardEntry {
        canonical_name: "Beldum",
        canonical_set: "TEF",
        canonical_number: "113",
        element: Some(ElementType::Metal),
        hp: 70,
        provenance: verified(
            "https://limitlesstcg.com/cards/TEF/113",
            "Basic Metal 70 HP. One-Metal attack for 10; Metal plus two Colorless attack for 50 that also puts 10 recoil on the attacker. Weak Fire, resists Grass, retreat 1.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Metang",
        canonical_set: "TEF",
        canonical_number: "114",
        stage: Some(CreatureStage::Stage1),
        element: Some(ElementType::Metal),
        hp: 100,
        categories: &[Effect::TopDeckSplit, Effect::ActiveAttackDamage],
        provenance: verified(
            "https://limitlesstcg.com/cards/TEF/114",
            "Stage 1 from Beldum, Metal 100 HP. Per-copy once-per-turn ability: inspect the top 4 of the deck, attach any of the basic Metal Energy seen there to own creatures in any split, then shuffle the remainder and place it under the deck. Metal plus two Colorless attack for 60. Weak Fire, resists Grass, retreat 2. Promo reprint https://limitlesstcg.com/cards/SVP/90 shares this text.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Genesect ex",
        canonical_set: "BLK",
        canonical_number: "67",
        element: Some(ElementType::Metal),
        hp: 220,
        prize_value: 2,
        has_rule_box: true,
        categories: &[Effect::DeckSearchAndShuffle, Effect::ActiveAttackDamage],
        provenance: verified(
            "https://limitlesstcg.com/cards/BLK/67",
            "Basic Metal ex 220 HP. Per-copy once-per-turn ability: tutor up to 2 Metal Evolution creatures from the deck, reveal them, take them into hand, shuffle. Two Metal plus one Colorless attack for 150; through the opponent's next turn the attacker takes 30 less attack damage after Weakness/Resistance. Weak Fire, resists Grass, retreat 2. Reprints https://limitlesstcg.com/cards/BLK/161 and https://limitlesstcg.com/cards/BLK/169 share this text.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Mega Skarmory ex",
        canonical_set: "POR",
        canonical_number: "55",
        element: Some(ElementType::Metal),
        hp: 260,
        prize_value: 3,
        trait_mask: TRAIT_MEGA,
        has_rule_box: true,
        categories: &[Effect::BenchSnipeDamage],
        provenance: verified(
            "https://limitlesstcg.com/cards/POR/55",
            "Basic Mega ex Metal 260 HP (3 prizes). Two Metal plus one Colorless attack: shuffle every Energy on the attacker into its owner's deck, then hit any one opposing creature for 220 (Weakness/Resistance only if that target is Active). Weak Lightning, resists Fighting, free retreat. Reprint https://limitlesstcg.com/cards/POR/106 shares this text.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Drilbur",
        canonical_set: "TEF",
        canonical_number: "85",
        element: Some(ElementType::Fighting),
        hp: 70,
        categories: &[
            Effect::ReactiveTrigger,
            Effect::DeckSearchAndShuffle,
            Effect::ActiveAttackDamage,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/TEF/85",
            "Basic Fighting 70 HP, distinct from the PBL 46 printing. Optional trigger when benched from hand on its owner's turn: pick up to 3 basic Fighting Energy from the deck, send them to the discard pile, shuffle. Fighting plus Colorless attack for 20. Weak Grass, retreat 1.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Mega Excadrill ex",
        canonical_set: "PBL",
        canonical_number: "65",
        stage: Some(CreatureStage::Stage1),
        element: Some(ElementType::Metal),
        hp: 340,
        prize_value: 3,
        trait_mask: TRAIT_MEGA,
        has_rule_box: true,
        provenance: verified(
            "https://limitlesstcg.com/cards/PBL/65",
            "Stage 1 Mega ex from Drilbur, Metal 340 HP (3 prizes). Two-Metal attack for 90 that mills the top 2 of the opponent's deck. Three-Metal attack for 200, or 330 when the attacker holds at least 2 Energy beyond that cost. Weak Fire, resists Grass, retreat 4. Reprint https://limitlesstcg.com/cards/PBL/103 shares this text.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Jumbo Ice Cream",
        canonical_set: "PFL",
        canonical_number: "91",
        trainer_kind: Some(TrainerKind::Item),
        categories: &[Effect::ContinuousStatModifier],
        provenance: verified(
            "https://limitlesstcg.com/cards/PFL/91",
            "Item: remove up to 80 damage from the player's own Active, only when that Active carries 3 or more Energy units (playable only if it is damaged). Reprint https://limitlesstcg.com/cards/CRI/109 shares this text.",
        ),
        ..TRAINER
    },
    StandardCardEntry {
        canonical_name: "Philippe",
        canonical_set: "CRI",
        canonical_number: "79",
        trainer_kind: Some(TrainerKind::Supporter),
        categories: &[Effect::DiscardRecovery],
        provenance: verified(
            "https://limitlesstcg.com/cards/CRI/79",
            "Supporter: select one own Metal creature, then move up to 2 basic Metal Energy from the discard pile onto it. Reprint https://limitlesstcg.com/cards/CRI/110 shares this text.",
        ),
        ..TRAINER
    },
    StandardCardEntry {
        canonical_name: "Full Metal Lab",
        canonical_set: "TEF",
        canonical_number: "148",
        trainer_kind: Some(TrainerKind::Stadium),
        categories: &[Effect::ContinuousStatModifier],
        provenance: verified(
            "https://limitlesstcg.com/cards/TEF/148",
            "Stadium: every Metal creature on either side takes 30 less damage from opposing attacks, applied after Weakness/Resistance.",
        ),
        ..TRAINER
    },
    StandardCardEntry {
        canonical_name: "Strange Timepiece",
        canonical_set: "MEG",
        canonical_number: "128",
        trainer_kind: Some(TrainerKind::Item),
        categories: &[Effect::SelfBounceOrShuffle],
        provenance: verified(
            "https://limitlesstcg.com/cards/MEG/128",
            "Item: pick one own evolved Psychic creature and return one or more of the top Evolution cards on it to hand; the devolved creature cannot evolve again this turn.",
        ),
        ..TRAINER
    },
    StandardCardEntry {
        canonical_name: "Riolu",
        canonical_set: "SCR",
        canonical_number: "81",
        element: Some(ElementType::Fighting),
        hp: 70,
        provenance: verified(
            "https://limitlesstcg.com/cards/SCR/81",
            "Basic Fighting 70 HP, distinct from the MEG 76 and PRE 50 printings. Fighting plus Colorless attack for a flat 30. Weak Psychic, retreat 1.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Team Rocket's Chingling",
        canonical_set: "DRI",
        canonical_number: "85",
        element: Some(ElementType::Psychic),
        hp: 30,
        trait_mask: TRAIT_TEAM_ROCKET,
        categories: &[Effect::OpponentHandRevealDiscard],
        provenance: verified(
            "https://limitlesstcg.com/cards/DRI/85",
            "Basic Team Rocket Psychic 30 HP. Zero-cost attack: one uniformly random card from the opponent's hand goes to their discard pile. Weak Darkness, resists Fighting, free retreat.",
        ),
        ..CREATURE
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
    alias("SVP", "90", "TEF", "114"),
    alias("BLK", "161", "BLK", "67"),
    alias("BLK", "169", "BLK", "67"),
    alias("POR", "106", "POR", "55"),
    alias("PBL", "103", "PBL", "65"),
    alias("CRI", "109", "PFL", "91"),
    alias("CRI", "110", "CRI", "79"),
];

pub fn author_card(entry: &StandardCardEntry) -> Option<Result<CardDraft, BuildError>> {
    use Element::{Darkness, Fighting, Fire, Grass, Lightning, Metal, Psychic};

    let build = || -> Result<Option<CardDraft>, BuildError> {
        let draft = match (entry.canonical_set, entry.canonical_number) {
            ("TEF", "113") => CardDraft {
                weakness: Some(Fire),
                resistance: Some(Grass),
                retreat: 1,
                attacks: vec![
                    plain_attack(EnergyCost::single(Metal, 1, 0), 10)?,
                    attack(EnergyCost::single(Metal, 1, 2), 50, |b| {
                        b.deal_active_damage(50).self_attack_damage(10);
                    })?,
                ],
                ..CardDraft::default()
            },
            ("TEF", "114") => CardDraft {
                weakness: Some(Fire),
                resistance: Some(Grass),
                retreat: 2,
                evolves_from: Some("Beldum"),
                ability: Some(ability(None, false, |b| {
                    b.precondition(Condition::DeckNonEmpty(Actor))
                        .top_deck_pick_to(
                            4,
                            0,
                            4,
                            CardFilter::BasicEnergyOfElement(Metal),
                            TopDeckRest::ShuffleToBottom,
                            false,
                            PickDest::AttachToChosenActorSlots,
                        );
                })?),
                attacks: vec![plain_attack(EnergyCost::single(Metal, 1, 2), 60)?],
                ..CardDraft::default()
            },
            ("BLK", "67") => CardDraft {
                weakness: Some(Fire),
                resistance: Some(Grass),
                retreat: 2,
                ability: Some(ability(None, false, |b| {
                    b.precondition(Condition::DeckNonEmpty(Actor));
                    pick(
                        b,
                        PickZone::Deck,
                        CardFilter::EvolutionOfElement(Metal),
                        0,
                        2,
                        PickDest::ActorHand,
                        true,
                    );
                    b.shuffle_deck(Actor);
                })?),
                attacks: vec![attack(EnergyCost::single(Metal, 2, 1), 150, |b| {
                    // Lasting effects expire at the start of turn `now + turns_ahead`, so 2
                    // covers exactly the opponent's next turn.
                    b.deal_active_damage(150)
                        .apply_host_lock(HostLockKind::ReduceDamageTaken(30), 2);
                })?],
                ..CardDraft::default()
            },
            ("POR", "55") => CardDraft {
                weakness: Some(Lightning),
                resistance: Some(Fighting),
                retreat: 0,
                attacks: vec![attack(EnergyCost::single(Metal, 2, 1), 220, |b| {
                    b.bench_snipe_damage(220)
                        .move_host_energy(0, u8::MAX, CardFilter::AnyEnergy, false, true);
                })?],
                ..CardDraft::default()
            },
            ("TEF", "85") => CardDraft {
                weakness: Some(Grass),
                retreat: 1,
                trigger: Some(trigger(TriggerKind::OnBenchFromHand, true, None, |b| {
                    b.precondition(Condition::DeckNonEmpty(Actor));
                    pick(
                        b,
                        PickZone::Deck,
                        CardFilter::BasicEnergyOfElement(Fighting),
                        0,
                        3,
                        PickDest::ActorDiscard,
                        true,
                    );
                    b.shuffle_deck(Actor);
                })?),
                attacks: vec![plain_attack(EnergyCost::single(Fighting, 1, 1), 20)?],
                ..CardDraft::default()
            },
            ("PBL", "65") => CardDraft {
                weakness: Some(Fire),
                resistance: Some(Grass),
                retreat: 4,
                evolves_from: Some("Drilbur"),
                attacks: vec![
                    attack(EnergyCost::single(Metal, 2, 0), 90, |b| {
                        b.deal_active_damage(90).discard_top_deck(Opponent, 2);
                    })?,
                    attack(EnergyCost::single(Metal, 3, 0), 200, |b| {
                        b.if_else(
                            Condition::HostExtraEnergyAtLeast(2),
                            |b| {
                                b.deal_active_damage(330);
                            },
                            |b| {
                                b.deal_active_damage(200);
                            },
                        );
                    })?,
                ],
                ..CardDraft::default()
            },
            ("PFL", "91") => CardDraft {
                trainer: Some(prog(|b| {
                    b.precondition(Condition::HasBoardMatching {
                        seat: Actor,
                        filter: BoardFilter::DamagedActiveWithMinEnergy(3),
                    })
                    .heal_active(80);
                })?),
                ..CardDraft::default()
            },
            ("CRI", "79") => CardDraft {
                trainer: Some(prog(|b| {
                    let metal = CardFilter::BasicEnergyOfElement(Metal);
                    b.preconditions([
                        Condition::HasBoardMatching {
                            seat: Actor,
                            filter: BoardFilter::HasElement(Metal),
                        },
                        Condition::HasZoneMatching {
                            seat: Actor,
                            zone: PickZone::Discard,
                            filter: metal,
                            min: 1,
                        },
                    ])
                    .choose_board_slot(Actor, BoardFilter::HasElement(Metal));
                    pick(
                        b,
                        PickZone::Discard,
                        metal,
                        1,
                        2,
                        PickDest::AttachToSelectedSlot,
                        true,
                    );
                })?),
                ..CardDraft::default()
            },
            ("TEF", "148") => CardDraft {
                passive: PassiveEffect::DamageReductionForElementStadium {
                    element: Metal,
                    amount: 30,
                },
                ..CardDraft::default()
            },
            ("MEG", "128") => CardDraft {
                trainer: Some(prog(|b| {
                    b.precondition(Condition::HasBoardMatching {
                        seat: Actor,
                        filter: BoardFilter::EvolvedOfElement(Psychic),
                    })
                    .devolve_own_slot(Some(Psychic));
                })?),
                ..CardDraft::default()
            },
            ("SCR", "81") => CardDraft {
                weakness: Some(Psychic),
                retreat: 1,
                attacks: vec![plain_attack(EnergyCost::single(Fighting, 1, 1), 30)?],
                ..CardDraft::default()
            },
            ("DRI", "85") => CardDraft {
                weakness: Some(Darkness),
                resistance: Some(Fighting),
                retreat: 0,
                attacks: vec![attack(EnergyCost::FREE, 0, |b| {
                    b.discard_random_hand(Opponent, 1);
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
        PrintingId, compile_standard_card_pool, parse_and_validate_standard_deck, resolve_printing,
        worlds_2026::{card_def_id, resolved_deck_def_ids},
    };
    use prizeline_core::{
        Action, CardDefId, FormatConfig, MAX_BOARD_SLOTS, MatchSpec, MatchState, Phase, PlayerView,
        Seat, SettledBoardSlot, SettledMainSnapshot, Stage, Supertype,
        TrainerKind as CoreTrainerKind, active_slot,
    };
    use prizeline_dsl::verify_ruling_ref;

    const OPP_ACTIVE: usize = active_slot(Seat::P1);

    fn pid(set: &str, number: &str) -> CardDefId {
        CardDefId(resolve_printing(&PrintingId::new(set, number)).unwrap() as u16)
    }

    fn id(name: &str) -> CardDefId {
        card_def_id(name).unwrap()
    }

    fn c(def: CardDefId) -> (CardDefId, i32) {
        (def, 0)
    }

    fn slot(def: CardDefId) -> SettledBoardSlot<'static> {
        SettledBoardSlot {
            root: Some(c(def)),
            turn_entered: 1,
            ..SettledBoardSlot::default()
        }
    }

    fn beldum() -> CardDefId {
        pid("TEF", "113")
    }
    fn metang() -> CardDefId {
        pid("TEF", "114")
    }
    fn genesect() -> CardDefId {
        pid("BLK", "67")
    }
    fn skarmory() -> CardDefId {
        pid("POR", "55")
    }
    fn drilbur() -> CardDefId {
        pid("TEF", "85")
    }
    fn excadrill() -> CardDefId {
        pid("PBL", "65")
    }
    fn ice_cream() -> CardDefId {
        pid("PFL", "91")
    }
    fn philippe() -> CardDefId {
        pid("CRI", "79")
    }
    fn lab() -> CardDefId {
        pid("TEF", "148")
    }
    fn timepiece() -> CardDefId {
        pid("MEG", "128")
    }
    fn riolu() -> CardDefId {
        pid("SCR", "81")
    }
    fn chingling() -> CardDefId {
        pid("DRI", "85")
    }
    fn metal() -> CardDefId {
        pid("MEE", "16")
    }
    fn fighting() -> CardDefId {
        pid("MEE", "14")
    }
    fn psychic() -> CardDefId {
        id("Psychic Energy")
    }

    #[derive(Default)]
    struct Zones<'a> {
        deck_top: [&'a [(CardDefId, i32)]; 2],
        hand: [&'a [(CardDefId, i32)]; 2],
        discard: [&'a [(CardDefId, i32)]; 2],
        stadium: Option<CardDefId>,
    }

    struct Game {
        spec: MatchSpec,
        state: MatchState,
    }

    impl Game {
        fn new(board: &[SettledBoardSlot<'_>; MAX_BOARD_SLOTS], zones: &Zones<'_>) -> Self {
            let filler = c(psychic());
            let prizes = [filler; 6];
            let stadium = zones.stadium.map(c);
            let mut piles = Vec::new();
            let mut decks = Vec::new();
            for seat in [Seat::P0, Seat::P1] {
                let s = seat as usize;
                let range = if s == 0 {
                    0..OPP_ACTIVE
                } else {
                    OPP_ACTIVE..MAX_BOARD_SLOTS
                };
                let mut owned = board[range]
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
                if s == 0 {
                    owned.extend(stadium);
                }
                owned.extend(prizes);
                owned.extend_from_slice(zones.hand[s]);
                owned.extend_from_slice(zones.discard[s]);
                let mut pile = zones.deck_top[s].to_vec();
                pile.resize(60 - owned.len(), filler);
                decks.push(
                    owned
                        .iter()
                        .chain(&pile)
                        .map(|&(d, _)| d)
                        .collect::<Vec<_>>(),
                );
                piles.push(pile);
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
                stadium: stadium.map(|(d, e)| (d, e, Seat::P0)),
                stadium_partner: None,
                second_attack_only: false,
                board_slots: board,
                hand: zones.hand,
                discard: zones.discard,
                lost: [&[]; 2],
                deck: [&piles[0], &piles[1]],
                prizes: [&prizes; 2],
            };
            let (state, _) = MatchState::from_settled_main_snapshot(&spec, &snapshot).unwrap();
            state.verify_invariants().unwrap();
            Self { spec, state }
        }

        fn view(&self) -> PlayerView {
            self.state.player_view(&self.spec, Seat::P0)
        }

        fn opp_view(&self) -> PlayerView {
            self.state.player_view(&self.spec, Seat::P1)
        }

        fn legal(&self) -> Vec<Action> {
            let chooser = self.state.player_view(&self.spec, Seat::P0).chooser;
            self.state.player_view(&self.spec, chooser).legal_actions
        }

        fn can(&self, action: Action) -> bool {
            self.legal().contains(&action)
        }

        fn act(&mut self, action: Action) {
            self.state
                .apply_action(&self.spec, action)
                .unwrap_or_else(|err| panic!("{action:?}: {err:?}"));
            self.state.verify_invariants().unwrap();
        }

        fn chance(&mut self) {
            assert_eq!(self.state.phase(), Phase::AwaitChance);
            self.state.apply_chance(&self.spec, 0).unwrap();
            self.state.verify_invariants().unwrap();
        }

        fn damage(&self, slot: usize) -> u16 {
            self.view().board[slot].as_ref().unwrap().damage
        }

        fn fork(&self) -> Self {
            Self {
                spec: self.spec.clone(),
                state: self.state.snapshot(),
            }
        }
    }

    fn choose(def: CardDefId) -> Action {
        Action::ChooseCardDef { def_id: def }
    }

    fn at(slot: usize) -> Action {
        Action::ChooseSlot { slot: slot as u8 }
    }

    fn empty_board() -> [SettledBoardSlot<'static>; MAX_BOARD_SLOTS] {
        [SettledBoardSlot::default(); MAX_BOARD_SLOTS]
    }

    #[test]
    fn every_entry_is_verified_with_a_printing_specific_source_and_aliases_resolve() {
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
            assert!(author_card(entry).unwrap().is_ok());
        }
        for a in PRINTING_ALIASES {
            let canonical = pid(a.canonical_set, a.canonical_number);
            assert_eq!(pid(a.set, a.number), canonical);
            let entry = ENTRIES
                .iter()
                .find(|e| {
                    (e.canonical_set, e.canonical_number) == (a.canonical_set, a.canonical_number)
                })
                .unwrap();
            assert!(entry.provenance.ruling.note.contains(&format!(
                "https://limitlesstcg.com/cards/{}/{}",
                a.set, a.number
            )));
        }
        // Second printings share a species but keep their own definitions.
        for (name, other) in [("Drilbur", ("PBL", "46")), ("Riolu", ("MEG", "76"))] {
            let pool = compile_standard_card_pool().unwrap();
            let mine = ENTRIES.iter().find(|e| e.canonical_name == name).unwrap();
            let a = &pool.card_defs[pid(mine.canonical_set, mine.canonical_number).0 as usize];
            let b = &pool.card_defs[pid(other.0, other.1).0 as usize];
            assert_ne!(a.id, b.id);
            assert_eq!(a.species_id, b.species_id);
        }
    }

    #[test]
    fn printings_and_aliases_enter_a_valid_standard_deck() {
        let deck = parse_and_validate_standard_deck(
            "2 Beldum TEF 113\n1 Metang TEF 114\n1 Metang SVP 90\n1 Genesect ex BLK 67\n\
             1 Genesect ex BLK 161\n1 Genesect ex BLK 169\n1 Mega Skarmory ex POR 55\n\
             1 Mega Skarmory ex POR 106\n1 Drilbur TEF 85\n1 Drilbur PBL 46\n\
             1 Mega Excadrill ex PBL 65\n1 Mega Excadrill ex PBL 103\n1 Riolu SCR 81\n\
             1 Team Rocket's Chingling DRI 85\n2 Jumbo Ice Cream PFL 91\n2 Jumbo Ice Cream CRI 109\n\
             2 Philippe CRI 79\n2 Philippe CRI 110\n2 Full Metal Lab TEF 148\n\
             2 Strange Timepiece MEG 128\n20 Basic {M} Energy MEE 16\n13 Basic {F} Energy SVE 6",
        )
        .unwrap();
        assert_eq!(deck.total_cards(), 60);
        let ids = resolved_deck_def_ids(&deck);
        assert_eq!(ids.iter().filter(|&&d| d == genesect()).count(), 3);
        assert_eq!(ids.iter().filter(|&&d| d == metal()).count(), 20);
        assert_eq!(ids.iter().filter(|&&d| d == fighting()).count(), 13);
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
    fn compiled_creature_stats_and_attack_costs_match_the_printings() {
        use Element::{Darkness, Fighting, Fire, Grass, Lightning, Metal, Psychic};
        let pool = compile_standard_card_pool().unwrap();
        let def = |d: CardDefId| &pool.card_defs[d.0 as usize];
        let m = |n, x| EnergyCost::single(Metal, n, x);
        let fc = EnergyCost::single(Fighting, 1, 1);
        #[allow(clippy::type_complexity)]
        let rows: [(
            CardDefId,
            Stage,
            Element,
            u16,
            Option<Element>,
            Option<Element>,
            u8,
            u8,
            u32,
            [Option<(EnergyCost, u16)>; 2],
        ); 8] = [
            (
                beldum(),
                Stage::Basic,
                Metal,
                70,
                Some(Fire),
                Some(Grass),
                1,
                1,
                0,
                [Some((m(1, 0), 10)), Some((m(1, 2), 50))],
            ),
            (
                metang(),
                Stage::Stage1,
                Metal,
                100,
                Some(Fire),
                Some(Grass),
                2,
                1,
                0,
                [Some((m(1, 2), 60)), None],
            ),
            (
                genesect(),
                Stage::Basic,
                Metal,
                220,
                Some(Fire),
                Some(Grass),
                2,
                2,
                0,
                [Some((m(2, 1), 150)), None],
            ),
            (
                skarmory(),
                Stage::Basic,
                Metal,
                260,
                Some(Lightning),
                Some(Fighting),
                0,
                3,
                TRAIT_MEGA,
                [Some((m(2, 1), 220)), None],
            ),
            (
                drilbur(),
                Stage::Basic,
                Fighting,
                70,
                Some(Grass),
                None,
                1,
                1,
                0,
                [Some((fc, 20)), None],
            ),
            (
                excadrill(),
                Stage::Stage1,
                Metal,
                340,
                Some(Fire),
                Some(Grass),
                4,
                3,
                TRAIT_MEGA,
                [Some((m(2, 0), 90)), Some((m(3, 0), 200))],
            ),
            (
                riolu(),
                Stage::Basic,
                Fighting,
                70,
                Some(Psychic),
                None,
                1,
                1,
                0,
                [Some((fc, 30)), None],
            ),
            (
                chingling(),
                Stage::Basic,
                Psychic,
                30,
                Some(Darkness),
                Some(Fighting),
                0,
                1,
                TRAIT_TEAM_ROCKET,
                [Some((EnergyCost::FREE, 0)), None],
            ),
        ];
        for (d, stage, element, hp, weak, resist, retreat, prizes, traits, attacks) in rows {
            let def = def(d);
            assert_eq!(def.supertype, Supertype::Creature);
            assert_eq!(def.stage, Some(stage), "{d:?}");
            assert_eq!(def.element, element);
            assert_eq!(def.hp, hp);
            assert_eq!(def.weakness, weak);
            assert_eq!(def.resistance, resist);
            assert_eq!(def.retreat_cost, retreat);
            assert_eq!(def.prize_value, prizes);
            assert_eq!(def.has_rule_box, prizes > 1);
            assert_eq!(def.trait_mask, traits);
            assert!(!def.is_tera && !def.is_ace_spec);
            assert_eq!(
                def.attacks.map(|a| a.map(|a| {
                    assert!(a.program.is_some());
                    (a.cost, a.base_damage)
                })),
                attacks
            );
        }
        assert_eq!(
            def(metang()).evolves_from_species,
            Some(def(beldum()).species_id)
        );
        assert_eq!(
            def(excadrill()).evolves_from_species,
            Some(def(drilbur()).species_id)
        );
        assert_eq!(
            def(excadrill()).evolves_from_species,
            Some(def(pid("PBL", "46")).species_id)
        );
        for d in [metang(), genesect()] {
            let ability = def(d).ability.unwrap();
            assert_eq!(ability.named_group_bit, None);
            assert!(ability.program.is_some());
        }
        let trig = def(drilbur()).trigger.unwrap();
        assert_eq!(
            (trig.kind, trig.optional, trig.named_group_bit),
            (TriggerKind::OnBenchFromHand, true, None)
        );
        for (d, kind, has_program) in [
            (ice_cream(), CoreTrainerKind::Item, true),
            (philippe(), CoreTrainerKind::Supporter, true),
            (lab(), CoreTrainerKind::Stadium, false),
            (timepiece(), CoreTrainerKind::Item, true),
        ] {
            let def = def(d);
            assert_eq!(def.supertype, Supertype::Trainer);
            assert_eq!(def.trainer_kind, Some(kind));
            assert_eq!(def.trainer_program.is_some(), has_program);
        }
        assert_eq!(
            def(lab()).passive,
            PassiveEffect::DamageReductionForElementStadium {
                element: Metal,
                amount: 30
            }
        );
        for d in [metal(), fighting()] {
            assert_eq!(def(d).supertype, Supertype::Energy);
        }
        assert_eq!(def(metal()).energy_provides, Metal);
        assert_eq!(def(fighting()).energy_provides, Fighting);
        let text = compile_standard_card_pool().unwrap().card_text;
        for d in [
            beldum(),
            metang(),
            genesect(),
            skarmory(),
            drilbur(),
            excadrill(),
            ice_cream(),
            philippe(),
            lab(),
            timepiece(),
            riolu(),
            chingling(),
        ] {
            assert!(!text[d.0 as usize].trim().is_empty());
        }
    }

    #[test]
    fn beldum_iron_tackle_recoils_ten_and_dig_claws_is_flat() {
        let energy = [c(metal()), c(psychic()), c(psychic())];
        let mut board = empty_board();
        board[0] = SettledBoardSlot {
            attached_energy: &energy,
            ..slot(beldum())
        };
        board[1] = slot(riolu());
        board[OPP_ACTIVE] = slot(genesect());
        let mut g = Game::new(&board, &Zones::default());
        let mut claws = g.fork();
        claws.act(Action::Attack { attack_idx: 0 });
        assert_eq!(claws.damage(OPP_ACTIVE), 10);
        assert_eq!(claws.damage(0), 0);
        g.act(Action::Attack { attack_idx: 1 });
        assert_eq!(g.damage(OPP_ACTIVE), 50);
        assert_eq!(g.damage(0), 10);
    }

    #[test]
    fn metang_attaches_seen_metal_energy_anywhere_and_bottoms_the_rest() {
        let top = [
            c(metal()),
            c(riolu()),
            c(metal()),
            c(fighting()),
            c(metal()),
        ];
        let mut board = empty_board();
        board[0] = slot(riolu());
        let under = [c(beldum())];
        board[1] = SettledBoardSlot {
            under_evolutions: &under,
            ..slot(metang())
        };
        board[2] = SettledBoardSlot {
            under_evolutions: &under,
            ..slot(metang())
        };
        board[OPP_ACTIVE] = slot(genesect());
        let mut g = Game::new(
            &board,
            &Zones {
                deck_top: [&top, &[]],
                ..Zones::default()
            },
        );
        let deck = g.view().own_deck_len;
        let use_first = Action::UseAbility { slot: 1 };
        let use_second = Action::UseAbility { slot: 2 };
        assert!(g.can(use_first) && g.can(use_second));
        g.act(use_first);
        // Only the basic Metal Energy among the top 4 is offered (the fifth card is unseen).
        assert_eq!(g.legal(), [Action::Done, choose(metal())]);
        assert!(g.opp_view().legal_actions.is_empty());

        let mut declined = g.fork();
        declined.act(Action::Done);
        declined.chance();
        assert_eq!(declined.view().phase, Phase::Main);
        assert_eq!(declined.view().own_deck_len, deck);
        assert!(!declined.can(use_first));
        assert!(declined.can(use_second));

        g.act(choose(metal()));
        assert_eq!(g.legal(), [at(0), at(1), at(2)]);
        g.act(at(0));
        g.act(choose(metal()));
        g.act(at(2));
        // Both seen Metal Energy are spent; finishing bottoms Riolu and Fighting Energy.
        while g.state.phase() == Phase::AwaitPrompt {
            assert_eq!(g.legal(), [Action::Done]);
            g.act(Action::Done);
        }
        g.chance();
        let view = g.view();
        assert_eq!(view.phase, Phase::Main);
        assert_eq!(view.own_deck_len, deck - 2);
        assert_eq!(view.board[0].as_ref().unwrap().attached_energy, [metal()]);
        assert!(view.board[1].as_ref().unwrap().attached_energy.is_empty());
        assert_eq!(view.board[2].as_ref().unwrap().attached_energy, [metal()]);
        assert!(view.own_hand.is_empty());
        assert!(!g.can(use_first));
        assert!(g.can(use_second));
    }

    #[test]
    fn genesect_tutors_up_to_two_metal_evolutions_and_protect_charge_softens_the_next_hit() {
        let top = [
            c(beldum()),
            c(metang()),
            c(skarmory()),
            c(excadrill()),
            c(metang()),
        ];
        let energy = [c(metal()), c(metal()), c(psychic())];
        let opp_energy = [c(metal()), c(metal())];
        let drill_under = [c(drilbur())];
        let mut board = empty_board();
        board[0] = SettledBoardSlot {
            attached_energy: &energy,
            ..slot(genesect())
        };
        board[OPP_ACTIVE] = SettledBoardSlot {
            attached_energy: &opp_energy,
            under_evolutions: &drill_under,
            ..slot(excadrill())
        };
        let zones = Zones {
            deck_top: [&top, &[]],
            ..Zones::default()
        };
        let mut g = Game::new(&board, &zones);
        let deck = g.view().own_deck_len;
        let signal = Action::UseAbility { slot: 0 };
        g.act(signal);
        assert_eq!(
            g.legal(),
            [Action::Done, choose(metang()), choose(excadrill())]
        );
        g.act(choose(metang()));
        g.act(choose(excadrill()));
        g.chance();
        let view = g.view();
        assert_eq!(view.phase, Phase::Main);
        assert_eq!(view.own_deck_len, deck - 2);
        assert_eq!(view.own_hand.len(), 2);
        assert!(view.own_hand.contains(&metang()) && view.own_hand.contains(&excadrill()));
        let mut opp_seen = g.opp_view().opp_revealed_hand;
        opp_seen.sort();
        let mut expected = vec![metang(), excadrill()];
        expected.sort();
        assert_eq!(opp_seen, expected);
        assert!(!g.can(signal));

        // Protect Charge: 150 now, and the next opposing Undermine lands for 90 - 30.
        let mut ended = g.fork();
        g.act(Action::Attack { attack_idx: 0 });
        assert_eq!(g.damage(OPP_ACTIVE), 150);
        assert_eq!(g.view().active_seat, Seat::P1);
        g.act(Action::Attack { attack_idx: 0 });
        assert_eq!(g.damage(0), 60);

        ended.act(Action::EndTurn);
        ended.act(Action::Attack { attack_idx: 0 });
        assert_eq!(ended.damage(0), 90);
        // Two tutored, two milled by Undermine, one drawn at the start of the next own turn.
        assert_eq!(ended.view().own_deck_len, deck - 2 - 2 - 1);
    }

    #[test]
    fn full_metal_lab_shields_metal_creatures_on_both_sides_and_stacks_with_protect_charge() {
        let energy = [c(metal()), c(metal()), c(psychic())];
        let opp_energy = [c(metal()), c(metal())];
        let drill_under = [c(drilbur())];
        let mut board = empty_board();
        board[0] = SettledBoardSlot {
            attached_energy: &energy,
            ..slot(genesect())
        };
        board[OPP_ACTIVE] = SettledBoardSlot {
            attached_energy: &opp_energy,
            under_evolutions: &drill_under,
            ..slot(excadrill())
        };
        let hand = [c(lab())];
        let mut g = Game::new(
            &board,
            &Zones {
                hand: [&hand, &[]],
                ..Zones::default()
            },
        );
        g.act(Action::PlayTrainer { def_id: lab() });
        assert_eq!(g.view().stadium, Some((lab(), Seat::P0)));
        // Metal attacker into a Metal defender: 150 - 30.
        g.act(Action::Attack { attack_idx: 0 });
        assert_eq!(g.damage(OPP_ACTIVE), 120);
        // Opponent's Undermine into the protected Genesect: 90 - 30 (Protect) - 30 (Lab).
        g.act(Action::Attack { attack_idx: 0 });
        assert_eq!(g.damage(0), 30);

        // A non-Metal defender is unaffected.
        let kanga = id("Mega Kangaskhan ex");
        board[OPP_ACTIVE] = slot(kanga);
        let mut g = Game::new(
            &board,
            &Zones {
                stadium: Some(lab()),
                ..Zones::default()
            },
        );
        g.act(Action::Attack { attack_idx: 0 });
        assert_eq!(g.damage(OPP_ACTIVE), 150);
    }

    #[test]
    fn mega_skarmory_shuffles_its_energy_away_and_snipes_any_target_for_220() {
        let energy = [c(metal()), c(metal()), c(psychic())];
        let drill_under = [c(drilbur())];
        let kanga = id("Mega Kangaskhan ex");
        let mut board = empty_board();
        board[0] = SettledBoardSlot {
            attached_energy: &energy,
            ..slot(skarmory())
        };
        board[OPP_ACTIVE] = slot(kanga);
        board[OPP_ACTIVE + 1] = SettledBoardSlot {
            under_evolutions: &drill_under,
            ..slot(excadrill())
        };
        for target in [OPP_ACTIVE, OPP_ACTIVE + 1] {
            let mut g = Game::new(&board, &Zones::default());
            let deck = g.view().own_deck_len;
            g.act(Action::Attack { attack_idx: 0 });
            assert_eq!(g.legal(), [at(OPP_ACTIVE), at(OPP_ACTIVE + 1)]);
            g.act(at(target));
            g.chance();
            let view = g.view();
            assert!(view.board[0].as_ref().unwrap().attached_energy.is_empty());
            assert_eq!(view.own_deck_len, deck + 3);
            assert_eq!(g.damage(target), 220);
            let other = if target == OPP_ACTIVE {
                OPP_ACTIVE + 1
            } else {
                OPP_ACTIVE
            };
            assert_eq!(g.damage(other), 0);
        }
    }

    #[test]
    fn drilbur_optionally_discards_up_to_three_basic_fighting_energy_from_the_deck() {
        let top = [
            c(fighting()),
            c(metal()),
            c(fighting()),
            c(fighting()),
            c(fighting()),
        ];
        let hand = [c(drilbur())];
        let mut board = empty_board();
        board[0] = slot(riolu());
        board[OPP_ACTIVE] = slot(genesect());
        let zones = Zones {
            deck_top: [&top, &[]],
            hand: [&hand, &[]],
            ..Zones::default()
        };
        let mut g = Game::new(&board, &zones);
        let deck = g.view().own_deck_len;
        g.act(Action::PlayBasicToBench { def_id: drilbur() });
        assert_eq!(
            g.legal(),
            [
                Action::ChooseCount { count: 0 },
                Action::ChooseCount { count: 1 }
            ]
        );
        let mut declined = g.fork();
        declined.act(Action::ChooseCount { count: 0 });
        assert_eq!(declined.view().phase, Phase::Main);
        assert_eq!(declined.view().own_deck_len, deck);
        assert!(declined.view().own_discard.is_empty());

        g.act(Action::ChooseCount { count: 1 });
        assert_eq!(g.legal(), [Action::Done, choose(fighting())]);
        for _ in 0..3 {
            g.act(choose(fighting()));
        }
        g.chance();
        let view = g.view();
        assert_eq!(view.phase, Phase::Main);
        assert_eq!(view.own_deck_len, deck - 3);
        assert_eq!(view.own_discard, [fighting(); 3]);
        assert_eq!(view.board[1].as_ref().unwrap().root_def, Some(drilbur()));

        // Sand Spray.
        let energy = [c(fighting()), c(psychic())];
        board[0] = SettledBoardSlot {
            attached_energy: &energy,
            ..slot(drilbur())
        };
        let mut g = Game::new(&board, &Zones::default());
        g.act(Action::Attack { attack_idx: 0 });
        assert_eq!(g.damage(OPP_ACTIVE), 20);
    }

    #[test]
    fn mega_excadrill_evolves_from_either_drilbur_mills_two_and_scales_with_extra_energy() {
        let hand = [c(excadrill())];
        let opp_top = [c(riolu()), c(beldum()), c(chingling())];
        let drill_under = [c(drilbur())];
        let three = [c(metal()); 3];
        let five = [
            c(metal()),
            c(metal()),
            c(metal()),
            c(psychic()),
            c(psychic()),
        ];
        for base in [drilbur(), pid("PBL", "46")] {
            let mut board = empty_board();
            board[0] = SettledBoardSlot {
                attached_energy: &three[..2],
                ..slot(base)
            };
            board[OPP_ACTIVE] = SettledBoardSlot {
                under_evolutions: &drill_under,
                ..slot(excadrill())
            };
            let mut g = Game::new(
                &board,
                &Zones {
                    deck_top: [&[], &opp_top],
                    hand: [&hand, &[]],
                    ..Zones::default()
                },
            );
            let opp_deck = g.view().opp_deck_len;
            g.act(Action::Evolve {
                def_id: excadrill(),
                slot: 0,
            });
            let active = g.view().board[0].clone().unwrap();
            assert_eq!(active.root_def, Some(excadrill()));
            assert_eq!(active.under_evolutions, [base]);
            assert!(!g.can(Action::Attack { attack_idx: 1 }));
            g.act(Action::Attack { attack_idx: 0 });
            let view = g.view();
            assert_eq!(view.board[OPP_ACTIVE].as_ref().unwrap().damage, 90);
            // Two milled, then the opponent draws one to start their turn.
            assert_eq!(view.opp_deck_len, opp_deck - 2 - 1);
            let mut milled = view.opp_discard.clone();
            milled.sort();
            let mut top_two = vec![riolu(), beldum()];
            top_two.sort();
            assert_eq!(milled, top_two);
        }

        for (energy, expected) in [(&three[..], 200), (&five[..4], 200), (&five[..], 330)] {
            let mut board = empty_board();
            board[0] = SettledBoardSlot {
                attached_energy: energy,
                under_evolutions: &drill_under,
                ..slot(excadrill())
            };
            board[OPP_ACTIVE] = SettledBoardSlot {
                under_evolutions: &drill_under,
                ..slot(excadrill())
            };
            let mut g = Game::new(&board, &Zones::default());
            g.act(Action::Attack { attack_idx: 1 });
            assert_eq!(g.damage(OPP_ACTIVE), expected);
        }
    }

    #[test]
    fn jumbo_ice_cream_needs_a_damaged_active_with_three_energy_and_heals_eighty() {
        let hand = [c(ice_cream())];
        let three = [c(metal()), c(psychic()), c(fighting())];
        let play = Action::PlayTrainer {
            def_id: ice_cream(),
        };
        let zones = Zones {
            hand: [&hand, &[]],
            ..Zones::default()
        };
        let mut board = empty_board();
        board[OPP_ACTIVE] = slot(genesect());
        for (energy, damage, playable) in [
            (&three[..2], 100, false),
            (&three[..], 0, false),
            (&three[..], 100, true),
        ] {
            board[0] = SettledBoardSlot {
                attached_energy: energy,
                damage,
                ..slot(genesect())
            };
            // A damaged, well-powered Bench creature never enables the Item.
            board[1] = SettledBoardSlot {
                attached_energy: &three,
                damage: 100,
                ..slot(genesect())
            };
            let g = Game::new(&board, &zones);
            assert_eq!(g.can(play), playable);
        }
        for (damage, after) in [(100, 20), (50, 0)] {
            board[0].damage = damage;
            let mut g = Game::new(&board, &zones);
            g.act(play);
            assert_eq!(g.view().phase, Phase::Main);
            assert_eq!(g.damage(0), after);
            assert_eq!(g.damage(1), 100);
            assert_eq!(g.view().own_discard, [ice_cream()]);
        }
    }

    #[test]
    fn philippe_attaches_up_to_two_discarded_basic_metal_energy_to_one_metal_creature() {
        let hand = [c(philippe())];
        let discard = [c(metal()), c(fighting()), c(metal()), c(metal())];
        let play = Action::PlayTrainer { def_id: philippe() };
        let mut board = empty_board();
        board[0] = slot(riolu());
        board[OPP_ACTIVE] = slot(genesect());
        let zones = Zones {
            hand: [&hand, &[]],
            discard: [&discard, &[]],
            ..Zones::default()
        };
        // No own Metal creature (the opponent's does not count).
        assert!(!Game::new(&board, &zones).can(play));
        board[1] = slot(beldum());
        board[2] = slot(skarmory());
        // No basic Metal Energy in the discard pile.
        let no_metal = Zones {
            discard: [&discard[1..2], &[]],
            hand: [&hand, &[]],
            ..Zones::default()
        };
        assert!(!Game::new(&board, &no_metal).can(play));

        let mut g = Game::new(&board, &zones);
        g.act(play);
        assert_eq!(g.legal(), [at(1), at(2)]);
        g.act(at(2));
        assert_eq!(g.legal(), [choose(metal())]);
        let mut one = g.fork();
        one.act(choose(metal()));
        one.act(Action::Done);
        assert_eq!(
            one.view().board[2].as_ref().unwrap().attached_energy,
            [metal()]
        );
        g.act(choose(metal()));
        g.act(choose(metal()));
        let view = g.view();
        assert_eq!(view.phase, Phase::Main);
        assert_eq!(
            view.board[2].as_ref().unwrap().attached_energy,
            [metal(), metal()]
        );
        assert!(view.board[1].as_ref().unwrap().attached_energy.is_empty());
        let mut discard_now = view.own_discard.clone();
        discard_now.sort();
        let mut expected = vec![metal(), fighting(), philippe()];
        expected.sort();
        assert_eq!(discard_now, expected);
    }

    #[test]
    fn strange_timepiece_devolves_only_evolved_psychic_creatures_and_blocks_reevolving() {
        let (abra, kadabra, alakazam) = (id("Abra"), id("Kadabra"), id("Alakazam"));
        let hand = [c(timepiece()), c(kadabra)];
        let play = Action::PlayTrainer {
            def_id: timepiece(),
        };
        let zones = Zones {
            hand: [&hand, &[]],
            ..Zones::default()
        };
        let beldum_under = [c(beldum())];
        let mut board = empty_board();
        board[0] = SettledBoardSlot {
            under_evolutions: &beldum_under,
            ..slot(metang())
        };
        board[1] = slot(abra);
        board[OPP_ACTIVE] = slot(genesect());
        // Evolved Metal and unevolved Psychic creatures are not targets.
        assert!(!Game::new(&board, &zones).can(play));

        let stack = [c(kadabra), c(abra)];
        board[2] = SettledBoardSlot {
            under_evolutions: &stack,
            damage: 30,
            ..slot(alakazam)
        };
        let under_k = [c(abra)];
        board[3] = SettledBoardSlot {
            under_evolutions: &under_k,
            ..slot(kadabra)
        };
        let mut g = Game::new(&board, &zones);
        g.act(play);
        assert_eq!(g.legal(), [at(2), at(3)]);
        let mut single = g.fork();
        single.act(at(3));
        let view = single.view();
        assert_eq!(view.phase, Phase::Main);
        assert_eq!(view.board[3].as_ref().unwrap().root_def, Some(abra));
        assert_eq!(view.own_hand.iter().filter(|&&d| d == kadabra).count(), 2);

        g.act(at(2));
        assert_eq!(
            g.legal(),
            [
                Action::ChooseCount { count: 1 },
                Action::ChooseCount { count: 2 }
            ]
        );
        let mut one_step = g.fork();
        one_step.act(Action::ChooseCount { count: 1 });
        let slot2 = one_step.view().board[2].clone().unwrap();
        assert_eq!(slot2.root_def, Some(kadabra));
        assert_eq!(slot2.under_evolutions, [abra]);
        assert!(one_step.view().own_hand.contains(&alakazam));

        g.act(Action::ChooseCount { count: 2 });
        let view = g.view();
        let slot2 = view.board[2].clone().unwrap();
        assert_eq!(slot2.root_def, Some(abra));
        assert!(slot2.under_evolutions.is_empty());
        assert_eq!(slot2.damage, 30);
        assert!(slot2.cant_evolve_this_turn);
        assert!(view.own_hand.contains(&alakazam));
        assert_eq!(view.own_hand.iter().filter(|&&d| d == kadabra).count(), 2);
        assert!(view.own_discard.contains(&timepiece()));
        // The devolved Abra cannot re-evolve this turn; the untouched Abra still can.
        assert!(!g.can(Action::Evolve {
            def_id: kadabra,
            slot: 2
        }));
        assert!(g.can(Action::Evolve {
            def_id: kadabra,
            slot: 1
        }));
    }

    #[test]
    fn riolu_punches_for_thirty_and_chingling_discards_a_random_opposing_hand_card() {
        let energy = [c(fighting()), c(psychic())];
        let mut board = empty_board();
        board[0] = SettledBoardSlot {
            attached_energy: &energy,
            ..slot(riolu())
        };
        board[OPP_ACTIVE] = slot(id("Mega Kangaskhan ex"));
        let mut g = Game::new(&board, &Zones::default());
        g.act(Action::Attack { attack_idx: 0 });
        assert_eq!(g.damage(OPP_ACTIVE), 30 * 2);

        board[0] = slot(chingling());
        let opp_hand = [c(beldum()), c(metal()), c(riolu())];
        let mut g = Game::new(
            &board,
            &Zones {
                hand: [&[], &opp_hand],
                ..Zones::default()
            },
        );
        assert!(g.can(Action::Attack { attack_idx: 0 }));
        g.act(Action::Attack { attack_idx: 0 });
        g.chance();
        let view = g.view();
        assert_eq!(view.opp_hand_len, 3 - 1 + 1);
        assert_eq!(view.opp_discard.len(), 1);
        assert!(opp_hand.iter().any(|&(d, _)| d == view.opp_discard[0]));
        assert_eq!(view.board[OPP_ACTIVE].as_ref().unwrap().damage, 0);

        // With an empty opposing hand the attack still resolves, doing nothing.
        let mut g = Game::new(&board, &Zones::default());
        g.act(Action::Attack { attack_idx: 0 });
        assert_eq!(g.view().opp_discard.len(), 0);
    }
}
