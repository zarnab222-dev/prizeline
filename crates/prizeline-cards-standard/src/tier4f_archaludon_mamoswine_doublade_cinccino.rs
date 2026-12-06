//! Independently verified Standard printings for Wave 4f (Archaludon / Mamoswine / Doublade / Cinccino).
//!
//! Every card is authored from its public Limitless printing (cited per entry) and the
//! official rulebook. Cards whose printed effect has no exact IR primitive, or whose
//! pre-evolution is not registered, are left out rather than approximated:
//! - Archaludon ex (SSP 130): no lasting host effect removes Weakness for the opponent's next turn.
//! - Doublade (POR 57): no hand-reveal count over a named three-card set.
//! - Aegislash (POR 58): evolves from the omitted Doublade.
//! - Cinccino ex (CRI 73): no coin-flip attack-damage prevention passive and no damage scale
//!   over the host's own attached Energy.
//! - Heatran (TWM 123): the active-damaged trigger window only fires for attached cards, not
//!   for a creature's own ability.
//! - Mega Zygarde ex (POR 47): no per-opposing-slot independent coin-flip damage loop.
//! - Magearna (JTG 107): no passive reacting to Energy attached from hand while Active.
//! - Jellicent ex (WHT 45): evolves from an unregistered Frillish, and no continuous
//!   Item-and-Tool hand lock exists while Active.

use crate::{
    CardProvenance, CardVerificationStatus, PrintingAlias, StandardCardEntry,
    author::{CardDraft, ability, attack, pick, plain_attack},
};
use prizeline_core::{
    BoardFilter, CardFilter, Condition, Element, EnergyCost, PickDest, PickZone, RelSeat::Actor,
    bytecode::DamageScale,
};
use prizeline_dsl::{
    BuildError, CardSupertype, CreatureStage, EffectCategory as Effect, ElementType, RulingRef,
};

const fn verified(source: &'static str, note: &'static str) -> CardProvenance {
    CardProvenance {
        status: CardVerificationStatus::Verified,
        ruling: RulingRef { source, note },
    }
}

const CREATURE: StandardCardEntry = StandardCardEntry {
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
    categories: &[Effect::ActiveAttackDamage],
    provenance: verified("", ""),
};

pub const ENTRIES: &[StandardCardEntry] = &[
    StandardCardEntry {
        canonical_name: "Duraludon",
        canonical_set: "SCR",
        canonical_number: "106",
        element: Some(ElementType::Metal),
        hp: 130,
        provenance: verified(
            "https://limitlesstcg.com/cards/SCR/106",
            "Basic Metal 130 HP. One-Metal attack for a flat 30. Two Metal plus one Colorless attack for 80 plus 10 per damage counter already on the attacker. Weak Fire, resists Grass, retreat 2.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Swinub",
        canonical_set: "JTG",
        canonical_number: "77",
        element: Some(ElementType::Fighting),
        hp: 70,
        categories: &[Effect::DeckSearchAndShuffle, Effect::ActiveAttackDamage],
        provenance: verified(
            "https://limitlesstcg.com/cards/JTG/77",
            "Basic Fighting 70 HP. One-Colorless attack with no damage: bench up to 2 Basic creatures found in the deck, then shuffle (skipped entirely with a full Bench or an empty deck). One-Fighting attack for a flat 10. Weak Grass, no Resistance, retreat 2.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Piloswine",
        canonical_set: "JTG",
        canonical_number: "78",
        stage: Some(CreatureStage::Stage1),
        element: Some(ElementType::Fighting),
        hp: 100,
        provenance: verified(
            "https://limitlesstcg.com/cards/JTG/78",
            "Stage 1 from Swinub, Fighting 100 HP. One-Colorless attack for a flat 20; two-Fighting attack for a flat 50. Weak Grass, no Resistance, retreat 3.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Mamoswine ex",
        canonical_set: "JTG",
        canonical_number: "79",
        stage: Some(CreatureStage::Stage2),
        element: Some(ElementType::Fighting),
        hp: 340,
        prize_value: 2,
        has_rule_box: true,
        categories: &[Effect::DeckSearchAndShuffle, Effect::ActiveAttackDamage],
        provenance: verified(
            "https://limitlesstcg.com/cards/JTG/79",
            "Stage 2 ex from Piloswine, Fighting 340 HP. Per-copy once-per-turn ability: tutor one creature card from the deck, reveal it, take it into hand, shuffle. Two-Fighting attack for 180 plus 40 per Stage 2 creature on the attacker's own Bench. Weak Grass, no Resistance, retreat 4.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Honedge",
        canonical_set: "POR",
        canonical_number: "56",
        element: Some(ElementType::Metal),
        hp: 70,
        provenance: verified(
            "https://limitlesstcg.com/cards/POR/56",
            "Basic Metal 70 HP. One-Colorless attack for a flat 10. Weak Fire, resists Grass, retreat 2.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Beldum",
        canonical_set: "CRI",
        canonical_number: "59",
        element: Some(ElementType::Metal),
        hp: 70,
        provenance: verified(
            "https://limitlesstcg.com/cards/CRI/59",
            "Basic Metal 70 HP, distinct from the TEF 113 printing. One-Metal attack for a flat 10; Metal plus Colorless attack for a flat 20. Weak Fire, resists Grass, retreat 1.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Minccino",
        canonical_set: "CRI",
        canonical_number: "72",
        element: Some(ElementType::Colorless),
        hp: 70,
        provenance: verified(
            "https://limitlesstcg.com/cards/CRI/72",
            "Basic Colorless 70 HP. One-Colorless attack for 30 that also deals 10 recoil to the attacker. Weak Fighting, no Resistance, retreat 1.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Wooloo",
        canonical_set: "SCR",
        canonical_number: "124",
        element: Some(ElementType::Colorless),
        hp: 70,
        provenance: verified(
            "https://limitlesstcg.com/cards/SCR/124",
            "Basic Colorless 70 HP. Two-Colorless attack for a flat 30, after which the attacker's player may choose to discard the Stadium in play. Weak Fighting, no Resistance, retreat 1.",
        ),
        ..CREATURE
    },
];

pub const PRINTING_ALIASES: &[PrintingAlias] = &[];

pub fn author_card(entry: &StandardCardEntry) -> Option<Result<CardDraft, BuildError>> {
    use Element::{Fighting, Fire, Grass, Metal};
    let cost_c = EnergyCost::colorless;

    let build = || -> Result<Option<CardDraft>, BuildError> {
        let draft = match (entry.canonical_set, entry.canonical_number) {
            ("SCR", "106") => CardDraft {
                weakness: Some(Fire),
                resistance: Some(Grass),
                retreat: 2,
                attacks: vec![
                    plain_attack(EnergyCost::single(Metal, 1, 0), 30)?,
                    attack(EnergyCost::single(Metal, 2, 1), 80, |b| {
                        b.deal_scaled_damage(80, 10, DamageScale::HostDamageCounters, false);
                    })?,
                ],
                ..CardDraft::default()
            },
            ("JTG", "77") => CardDraft {
                weakness: Some(Grass),
                retreat: 2,
                attacks: vec![
                    attack(cost_c(1), 0, |b| {
                        b.when(Condition::HasBenchSpace(Actor), |b| {
                            b.when(Condition::DeckNonEmpty(Actor), |b| {
                                pick(
                                    b,
                                    PickZone::Deck,
                                    CardFilter::BasicCreature { max_hp: None },
                                    0,
                                    2,
                                    PickDest::ActorBench,
                                    false,
                                );
                                b.shuffle_deck(Actor);
                            });
                        });
                    })?,
                    plain_attack(EnergyCost::single(Fighting, 1, 0), 10)?,
                ],
                ..CardDraft::default()
            },
            ("JTG", "78") => CardDraft {
                weakness: Some(Grass),
                retreat: 3,
                evolves_from: Some("Swinub"),
                attacks: vec![
                    plain_attack(cost_c(1), 20)?,
                    plain_attack(EnergyCost::single(Fighting, 2, 0), 50)?,
                ],
                ..CardDraft::default()
            },
            ("JTG", "79") => CardDraft {
                weakness: Some(Grass),
                retreat: 4,
                evolves_from: Some("Piloswine"),
                ability: Some(ability(None, false, |b| {
                    b.precondition(Condition::DeckNonEmpty(Actor));
                    pick(
                        b,
                        PickZone::Deck,
                        CardFilter::AnyCreature,
                        0,
                        1,
                        PickDest::ActorHand,
                        true,
                    );
                    b.shuffle_deck(Actor);
                })?),
                attacks: vec![attack(EnergyCost::single(Fighting, 2, 0), 180, |b| {
                    // The attacker is this Stage 2 itself in the Active Spot, so counting every
                    // own Stage 2 in play counts it exactly once: 140 + 40 * (bench Stage 2 + 1)
                    // equals the printed 180 + 40 per benched Stage 2.
                    b.deal_scaled_damage(
                        140,
                        40,
                        DamageScale::BoardCount(Actor, BoardFilter::Stage2),
                        false,
                    );
                })?],
                ..CardDraft::default()
            },
            // PFL-25 Mamoswine deferred to M7b (Blizzard Edge discards 2 Energy units).
            ("POR", "56") => CardDraft {
                weakness: Some(Fire),
                resistance: Some(Grass),
                retreat: 2,
                attacks: vec![plain_attack(cost_c(1), 10)?],
                ..CardDraft::default()
            },
            ("CRI", "59") => CardDraft {
                weakness: Some(Fire),
                resistance: Some(Grass),
                retreat: 1,
                attacks: vec![
                    plain_attack(EnergyCost::single(Metal, 1, 0), 10)?,
                    plain_attack(EnergyCost::single(Metal, 1, 1), 20)?,
                ],
                ..CardDraft::default()
            },
            ("CRI", "72") => CardDraft {
                weakness: Some(Fighting),
                retreat: 1,
                attacks: vec![attack(cost_c(1), 30, |b| {
                    b.deal_active_damage(30).self_attack_damage(10);
                })?],
                ..CardDraft::default()
            },
            ("SCR", "124") => CardDraft {
                weakness: Some(Fighting),
                retreat: 1,
                attacks: vec![attack(cost_c(2), 30, |b| {
                    b.deal_active_damage(30)
                        .when(Condition::StadiumInPlay, |b| {
                            let keep = b.declare_label();
                            let discard = b.declare_label();
                            let done = b.declare_label();
                            b.choose_mode_to(&[keep, discard])
                                .bind_label(keep)
                                .jump_to(done)
                                .bind_label(discard)
                                .discard_stadium()
                                .bind_label(done);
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
    use crate::{
        PrintingId, compile_standard_card_pool, parse_and_validate_standard_deck, resolve_printing,
        worlds_2026::{card_def_id, resolved_deck_def_ids},
    };
    use prizeline_core::{
        Action, CardDefId, FormatConfig, MAX_BOARD_SLOTS, MatchSpec, MatchState, Phase, PlayerView,
        Seat, SettledBoardSlot, SettledMainSnapshot, Stage, Supertype, active_slot,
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

    fn duraludon() -> CardDefId {
        pid("SCR", "106")
    }
    fn swinub() -> CardDefId {
        pid("JTG", "77")
    }
    fn piloswine() -> CardDefId {
        pid("JTG", "78")
    }
    fn mamoswine_ex() -> CardDefId {
        pid("JTG", "79")
    }
    fn honedge() -> CardDefId {
        pid("POR", "56")
    }
    fn beldum() -> CardDefId {
        pid("CRI", "59")
    }
    fn minccino() -> CardDefId {
        pid("CRI", "72")
    }
    fn wooloo() -> CardDefId {
        pid("SCR", "124")
    }
    fn metal() -> CardDefId {
        pid("MEE", "16")
    }
    fn fighting() -> CardDefId {
        pid("MEE", "14")
    }
    fn water() -> CardDefId {
        id("Water Energy")
    }
    fn psychic() -> CardDefId {
        id("Psychic Energy")
    }
    /// Metal defender with no Weakness or Resistance to any attacker in this shard.
    fn genesect() -> CardDefId {
        pid("BLK", "67")
    }
    /// 340 HP Metal defender (weak Fire, resists Grass) for large hits.
    fn excadrill() -> CardDefId {
        pid("PBL", "65")
    }
    fn drilbur() -> CardDefId {
        pid("TEF", "85")
    }
    /// Stadium with no damage interaction for the attacks under test.
    fn ruins() -> CardDefId {
        id("Risky Ruins")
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

    fn sorted(mut v: Vec<CardDefId>) -> Vec<CardDefId> {
        v.sort();
        v
    }

    fn empty_board() -> [SettledBoardSlot<'static>; MAX_BOARD_SLOTS] {
        [SettledBoardSlot::default(); MAX_BOARD_SLOTS]
    }

    const ATTACK_0: Action = Action::Attack { attack_idx: 0 };
    const ATTACK_1: Action = Action::Attack { attack_idx: 1 };

    #[test]
    fn every_entry_is_verified_with_a_printing_specific_source() {
        assert_eq!(ENTRIES.len(), 8);
        assert!(PRINTING_ALIASES.is_empty());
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
        // The CRI printing of Beldum shares a species with TEF 113 but keeps its own definition,
        // so the registered Metang evolves from either printing.
        let pool = compile_standard_card_pool().unwrap();
        let mine = &pool.card_defs[beldum().0 as usize];
        let other = &pool.card_defs[pid("TEF", "113").0 as usize];
        assert_ne!(mine.id, other.id);
        assert_eq!(mine.species_id, other.species_id);
        assert_eq!(
            pool.card_defs[pid("TEF", "114").0 as usize].evolves_from_species,
            Some(mine.species_id)
        );
    }

    #[test]
    fn printings_enter_a_valid_standard_deck() {
        let deck = parse_and_validate_standard_deck(
            "2 Duraludon SCR 106\n4 Swinub JTG 77\n3 Piloswine JTG 78\n3 Mamoswine ex JTG 79\n\
             2 Honedge POR 56\n2 Beldum CRI 59\n2 Minccino CRI 72\n\
             2 Wooloo SCR 124\n20 Basic {F} Energy SVE 6\n10 Basic {M} Energy MEE 16\n\
             10 Basic {W} Energy SVE 3",
        )
        .unwrap();
        assert_eq!(deck.total_cards(), 60);
        let ids = resolved_deck_def_ids(&deck);
        assert_eq!(ids.iter().filter(|&&d| d == swinub()).count(), 4);
        assert_eq!(ids.iter().filter(|&&d| d == water()).count(), 10);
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
        use Element::{Colorless, Fighting, Fire, Grass, Metal};
        let pool = compile_standard_card_pool().unwrap();
        let def = |d: CardDefId| &pool.card_defs[d.0 as usize];
        let m = |n, x| EnergyCost::single(Metal, n, x);
        let f = |n| EnergyCost::single(Fighting, n, 0);
        let cc = EnergyCost::colorless;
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
            [Option<(EnergyCost, u16)>; 2],
        ); 8] = [
            (
                duraludon(),
                Stage::Basic,
                Metal,
                130,
                Some(Fire),
                Some(Grass),
                2,
                1,
                [Some((m(1, 0), 30)), Some((m(2, 1), 80))],
            ),
            (
                swinub(),
                Stage::Basic,
                Fighting,
                70,
                Some(Grass),
                None,
                2,
                1,
                [Some((cc(1), 0)), Some((f(1), 10))],
            ),
            (
                piloswine(),
                Stage::Stage1,
                Fighting,
                100,
                Some(Grass),
                None,
                3,
                1,
                [Some((cc(1), 20)), Some((f(2), 50))],
            ),
            (
                mamoswine_ex(),
                Stage::Stage2,
                Fighting,
                340,
                Some(Grass),
                None,
                4,
                2,
                [Some((f(2), 180)), None],
            ),
            (
                honedge(),
                Stage::Basic,
                Metal,
                70,
                Some(Fire),
                Some(Grass),
                2,
                1,
                [Some((cc(1), 10)), None],
            ),
            (
                beldum(),
                Stage::Basic,
                Metal,
                70,
                Some(Fire),
                Some(Grass),
                1,
                1,
                [Some((m(1, 0), 10)), Some((m(1, 1), 20))],
            ),
            (
                minccino(),
                Stage::Basic,
                Colorless,
                70,
                Some(Fighting),
                None,
                1,
                1,
                [Some((cc(1), 30)), None],
            ),
            (
                wooloo(),
                Stage::Basic,
                Colorless,
                70,
                Some(Fighting),
                None,
                1,
                1,
                [Some((cc(2), 30)), None],
            ),
        ];
        let text = &pool.card_text;
        for (d, stage, element, hp, weak, resist, retreat, prizes, attacks) in rows {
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
            assert_eq!(def.trait_mask, 0);
            assert!(!def.is_tera && !def.is_ace_spec);
            assert!(def.trigger.is_none());
            assert_eq!(def.ability.is_some(), d == mamoswine_ex());
            assert_eq!(
                def.attacks.map(|a| a.map(|a| {
                    assert!(a.program.is_some());
                    (a.cost, a.base_damage)
                })),
                attacks
            );
            assert!(!text[d.0 as usize].trim().is_empty());
        }
        let ability = def(mamoswine_ex()).ability.unwrap();
        assert_eq!(ability.named_group_bit, None);
        assert!(ability.program.is_some());
        assert_eq!(
            def(piloswine()).evolves_from_species,
            Some(def(swinub()).species_id)
        );
        assert_eq!(
            def(mamoswine_ex()).evolves_from_species,
            Some(def(piloswine()).species_id)
        );
        for d in [
            duraludon(),
            swinub(),
            honedge(),
            beldum(),
            minccino(),
            wooloo(),
        ] {
            assert_eq!(def(d).evolves_from_species, None);
        }
    }

    #[test]
    fn duraludon_hammer_in_is_flat_and_raging_hammer_scales_with_own_damage_counters() {
        let energy = [c(metal()), c(metal()), c(psychic())];
        let mut board = empty_board();
        board[OPP_ACTIVE] = slot(excadrill());
        let under = [c(drilbur())];
        board[OPP_ACTIVE].under_evolutions = &under;
        for (own_damage, idx, expected) in [
            (0, 0, 30),
            (60, 0, 30),
            (0, 1, 80),
            (50, 1, 130),
            (120, 1, 200),
        ] {
            board[0] = SettledBoardSlot {
                attached_energy: &energy,
                damage: own_damage,
                ..slot(duraludon())
            };
            // Damage on a benched creature never feeds Raging Hammer.
            board[1] = SettledBoardSlot {
                damage: 50,
                ..slot(honedge())
            };
            let mut g = Game::new(&board, &Zones::default());
            g.act(Action::Attack { attack_idx: idx });
            assert_eq!(g.damage(OPP_ACTIVE), expected, "{own_damage} {idx}");
            assert_eq!(g.damage(0), own_damage);
        }
    }

    #[test]
    fn swinub_benches_up_to_two_basics_from_the_deck_and_shuffles_only_after_searching() {
        let top = [
            c(honedge()),
            c(piloswine()),
            c(beldum()),
            c(metal()),
            c(wooloo()),
        ];
        let energy = [c(fighting())];
        let mut board = empty_board();
        board[0] = SettledBoardSlot {
            attached_energy: &energy,
            ..slot(swinub())
        };
        board[1] = slot(minccino());
        board[OPP_ACTIVE] = slot(genesect());
        let zones = Zones {
            deck_top: [&top, &[]],
            ..Zones::default()
        };
        let mut g = Game::new(&board, &zones);
        let deck = g.view().own_deck_len;
        g.act(ATTACK_0);
        // Only Basic creatures are offered; the Stage 1 and the Energy are not.
        let legal = g.legal();
        assert_eq!(legal.len(), 4);
        assert!(legal.contains(&Action::Done));
        for basic in [honedge(), beldum(), wooloo()] {
            assert!(legal.contains(&choose(basic)));
        }
        assert!(!legal.contains(&choose(piloswine())));
        assert!(g.opp_view().legal_actions.is_empty());

        // Finding nothing still shuffles the searched deck.
        let mut declined = g.fork();
        declined.act(Action::Done);
        declined.chance();
        assert_eq!(declined.view().own_deck_len, deck);
        assert_eq!(declined.view().active_seat, Seat::P1);

        g.act(choose(honedge()));
        g.act(choose(wooloo()));
        g.chance();
        let view = g.view();
        assert_eq!(view.active_seat, Seat::P1);
        assert_eq!(view.own_deck_len, deck - 2);
        let mut benched = (2..=3)
            .map(|s| view.board[s].as_ref().unwrap().root_def.unwrap())
            .collect::<Vec<_>>();
        benched.sort();
        assert_eq!(benched, sorted(vec![honedge(), wooloo()]));
        assert_eq!(g.damage(OPP_ACTIVE), 0);

        // With a full Bench there is no search and therefore no shuffle.
        board[1..=5].fill(slot(minccino()));
        let mut full = Game::new(&board, &zones);
        let full_deck = full.view().own_deck_len;
        full.act(ATTACK_0);
        assert_ne!(full.state.phase(), Phase::AwaitChance);
        assert_eq!(full.view().active_seat, Seat::P1);
        assert_eq!(full.view().own_deck_len, full_deck);

        // Lunge Out.
        board[1..=5].fill(SettledBoardSlot::default());
        let mut g = Game::new(&board, &Zones::default());
        g.act(ATTACK_1);
        assert_eq!(g.damage(OPP_ACTIVE), 10);
    }

    #[test]
    fn piloswine_evolves_from_swinub_and_hits_for_twenty_and_fifty() {
        let hand = [c(piloswine())];
        let energy = [c(fighting()), c(fighting())];
        let mut board = empty_board();
        board[0] = SettledBoardSlot {
            attached_energy: &energy,
            ..slot(swinub())
        };
        board[1] = slot(honedge());
        board[OPP_ACTIVE] = slot(genesect());
        let zones = Zones {
            hand: [&hand, &[]],
            ..Zones::default()
        };
        let g = Game::new(&board, &zones);
        assert!(!g.can(Action::Evolve {
            def_id: piloswine(),
            slot: 1
        }));
        for (idx, expected) in [(0, 20), (1, 50)] {
            let mut g = g.fork();
            g.act(Action::Evolve {
                def_id: piloswine(),
                slot: 0,
            });
            let active = g.view().board[0].clone().unwrap();
            assert_eq!(active.root_def, Some(piloswine()));
            assert_eq!(active.under_evolutions, [swinub()]);
            g.act(Action::Attack { attack_idx: idx });
            assert_eq!(g.damage(OPP_ACTIVE), expected);
        }
    }

    #[test]
    fn mamoswine_ex_tutors_one_creature_once_per_turn_and_reveals_it() {
        let top = [
            c(metal()),
            c(honedge()),
            c(fighting()),
            c(swinub()),
            c(piloswine()),
        ];
        let stack = [c(piloswine()), c(swinub())];
        let mut board = empty_board();
        board[0] = slot(honedge());
        board[1] = SettledBoardSlot {
            under_evolutions: &stack,
            ..slot(mamoswine_ex())
        };
        board[2] = SettledBoardSlot {
            under_evolutions: &stack,
            ..slot(mamoswine_ex())
        };
        board[OPP_ACTIVE] = slot(genesect());
        let zones = Zones {
            deck_top: [&top, &[]],
            ..Zones::default()
        };
        let mut g = Game::new(&board, &zones);
        let deck = g.view().own_deck_len;
        let first = Action::UseAbility { slot: 1 };
        let second = Action::UseAbility { slot: 2 };
        assert!(g.can(first) && g.can(second));
        g.act(first);
        let legal = g.legal();
        assert_eq!(legal.len(), 4);
        assert!(legal.contains(&Action::Done));
        for creature in [honedge(), swinub(), piloswine()] {
            assert!(legal.contains(&choose(creature)));
        }
        assert!(!legal.contains(&choose(metal())));

        let mut declined = g.fork();
        declined.act(Action::Done);
        declined.chance();
        assert_eq!(declined.view().phase, Phase::Main);
        assert_eq!(declined.view().own_deck_len, deck);
        assert!(declined.view().own_hand.is_empty());
        assert!(!declined.can(first));

        g.act(choose(swinub()));
        g.chance();
        let view = g.view();
        assert_eq!(view.phase, Phase::Main);
        assert_eq!(view.own_deck_len, deck - 1);
        assert_eq!(view.own_hand, [swinub()]);
        assert_eq!(g.opp_view().opp_revealed_hand, [swinub()]);
        assert!(!g.can(first));
        assert!(g.can(second));
    }

    #[test]
    fn rumbling_march_adds_forty_per_own_benched_stage_two_only() {
        let stack = [c(piloswine()), c(swinub())];
        let pilo_under = [c(swinub())];
        let energy = [c(fighting()), c(fighting())];
        let drill_under = [c(drilbur())];
        let mut board = empty_board();
        board[0] = SettledBoardSlot {
            attached_energy: &energy,
            under_evolutions: &stack,
            ..slot(mamoswine_ex())
        };
        board[OPP_ACTIVE] = SettledBoardSlot {
            under_evolutions: &drill_under,
            ..slot(excadrill())
        };
        // Opposing Stage 2s on the opponent's Bench never count.
        board[OPP_ACTIVE + 1] = SettledBoardSlot {
            under_evolutions: &stack,
            ..slot(mamoswine_ex())
        };
        let mut g = Game::new(&board, &Zones::default());
        g.act(ATTACK_0);
        assert_eq!(g.damage(OPP_ACTIVE), 180);

        // A benched Stage 1 does not count; each benched Stage 2 adds 40.
        board[1] = SettledBoardSlot {
            under_evolutions: &pilo_under,
            ..slot(piloswine())
        };
        board[2] = SettledBoardSlot {
            under_evolutions: &stack,
            ..slot(mamoswine_ex())
        };
        let mut g = Game::new(&board, &Zones::default());
        g.act(ATTACK_0);
        assert_eq!(g.damage(OPP_ACTIVE), 220);

        board[3] = SettledBoardSlot {
            under_evolutions: &stack,
            ..slot(mamoswine_ex())
        };
        let mut g = Game::new(&board, &Zones::default());
        g.act(ATTACK_0);
        assert_eq!(g.damage(OPP_ACTIVE), 260);
    }

    #[test]
    fn honedge_beldum_and_minccino_basic_attacks() {
        let drill_under = [c(drilbur())];
        let metal_c = [c(metal()), c(psychic())];
        let mut board = empty_board();
        board[OPP_ACTIVE] = SettledBoardSlot {
            under_evolutions: &drill_under,
            ..slot(excadrill())
        };
        for (attacker, idx, expected, recoil) in [
            (honedge(), 0, 10, 0),
            (beldum(), 0, 10, 0),
            (beldum(), 1, 20, 0),
            (minccino(), 0, 30, 10),
        ] {
            board[0] = SettledBoardSlot {
                attached_energy: &metal_c,
                ..slot(attacker)
            };
            let mut g = Game::new(&board, &Zones::default());
            g.act(Action::Attack { attack_idx: idx });
            assert_eq!(g.damage(OPP_ACTIVE), expected, "{attacker:?} {idx}");
            assert_eq!(g.damage(0), recoil, "{attacker:?} {idx}");
        }
        // Beldum's first attack needs Metal specifically.
        let psychic_only = [c(psychic()), c(psychic())];
        board[0] = SettledBoardSlot {
            attached_energy: &psychic_only,
            ..slot(beldum())
        };
        let g = Game::new(&board, &Zones::default());
        assert!(!g.can(ATTACK_0) && !g.can(ATTACK_1));
    }

    #[test]
    fn wooloo_may_discard_the_stadium_after_damage() {
        let energy = [c(psychic()), c(psychic())];
        let mut board = empty_board();
        board[0] = SettledBoardSlot {
            attached_energy: &energy,
            ..slot(wooloo())
        };
        board[OPP_ACTIVE] = slot(genesect());

        // No Stadium: no choice is offered.
        let mut g = Game::new(&board, &Zones::default());
        g.act(ATTACK_0);
        assert_eq!(g.damage(OPP_ACTIVE), 30);
        assert_eq!(g.view().active_seat, Seat::P1);

        let zones = Zones {
            stadium: Some(ruins()),
            ..Zones::default()
        };
        let mut g = Game::new(&board, &zones);
        g.act(ATTACK_0);
        assert_eq!(g.damage(OPP_ACTIVE), 30);
        assert_eq!(
            g.legal(),
            [
                Action::ChooseCount { count: 0 },
                Action::ChooseCount { count: 1 }
            ]
        );
        let mut kept = g.fork();
        kept.act(Action::ChooseCount { count: 0 });
        assert_eq!(kept.view().stadium, Some((ruins(), Seat::P0)));
        assert_eq!(kept.view().active_seat, Seat::P1);

        g.act(Action::ChooseCount { count: 1 });
        let view = g.view();
        assert_eq!(view.stadium, None);
        assert_eq!(view.own_discard, [ruins()]);
        assert_eq!(view.active_seat, Seat::P1);
    }
}
