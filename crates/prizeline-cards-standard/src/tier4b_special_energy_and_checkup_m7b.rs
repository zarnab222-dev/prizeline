//! Independently verified Standard printings for Wave 4b (Special Energy & Checkup M7b shard).
//!
//! Assigned printings skipped because `prizeline-core` lacks an exact primitive:
//! - Powerglass (SFA/63): no `TriggerKind` fires at the end of the owner's turn (after the
//!   attack, before Checkup) for a Tool whose host is Active; the optional attach of one Basic
//!   Energy from the discard pile to the host needs such a hook (e.g. an owner-turn-end Tool
//!   trigger gated on `HostIsActive`).
//! - Rescue Board (TEF/159): one `PassiveEffect` per card, and none pairs
//!   `RetreatCostReduction { amount: 1 }` with zero retreat while the host's remaining HP is at
//!   most 30 (`BoardFilter` has no remaining-HP predicate for `ZeroRetreatForBoardFilter`).

use crate::{
    CardProvenance, CardVerificationStatus, PrintingAlias, StandardCardEntry,
    author::{CardDraft, plain_attack},
};
use prizeline_core::spec::EnergyProvision;
use prizeline_core::{BoardFilter, Element, EnergyCost, PassiveEffect};
use prizeline_dsl::{
    BuildError, CardSupertype, CreatureStage, EffectCategory as Effect, ElementType, EnergyKind,
    RulingRef, TrainerKind,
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
    supertype: CardSupertype::Energy,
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

const fn special_energy(
    canonical_name: &'static str,
    canonical_set: &'static str,
    canonical_number: &'static str,
    element: ElementType,
    categories: &'static [Effect],
    provenance: CardProvenance,
) -> StandardCardEntry {
    StandardCardEntry {
        canonical_name,
        canonical_set,
        canonical_number,
        energy_kind: Some(EnergyKind::Special),
        element: Some(element),
        categories,
        provenance,
        ..BASE
    }
}

const fn tool(
    canonical_name: &'static str,
    canonical_set: &'static str,
    canonical_number: &'static str,
    is_ace_spec: bool,
    provenance: CardProvenance,
) -> StandardCardEntry {
    StandardCardEntry {
        canonical_name,
        canonical_set,
        canonical_number,
        supertype: CardSupertype::Trainer,
        trainer_kind: Some(TrainerKind::Tool),
        is_ace_spec,
        categories: &[Effect::ContinuousStatModifier],
        provenance,
        ..BASE
    }
}

pub const ENTRIES: &[StandardCardEntry] = &[
    special_energy(
        "Bubbly Water Energy",
        "CRI",
        "84",
        ElementType::Water,
        &[Effect::ContinuousStatModifier],
        verified(
            "https://limitlesstcg.com/cards/CRI/84",
            "Counts as one Water unit while attached. A Water host is cured of every Special Condition and is immune to new ones while it carries this card.",
        ),
    ),
    special_energy(
        "Voltaic Lightning Energy",
        "PBL",
        "84",
        ElementType::Lightning,
        &[Effect::ContinuousStatModifier],
        verified(
            "https://limitlesstcg.com/cards/PBL/84",
            "Counts as one Lightning unit while attached. A Lightning host adds 20 to its attack damage against the opposing Active, applied ahead of Weakness and Resistance.",
        ),
    ),
    special_energy(
        "Magnetic Metal Energy",
        "CRI",
        "85",
        ElementType::Metal,
        &[Effect::ContinuousStatModifier],
        verified(
            "https://limitlesstcg.com/cards/CRI/85",
            "Counts as one Metal unit while attached. A Metal host retreats for nothing.",
        ),
    ),
    special_energy(
        "Shadowy Darkness Energy",
        "PBL",
        "83",
        ElementType::Darkness,
        &[Effect::PreventBenchAttackDamage],
        verified(
            "https://limitlesstcg.com/cards/PBL/83",
            "Counts as one Darkness unit while attached. While a Darkness host sits on the Bench, opposing attacks deal it no damage; no protection in the Active Spot.",
        ),
    ),
    special_energy(
        "Prism Energy",
        "ASC",
        "216",
        ElementType::Colorless,
        &[Effect::ContinuousStatModifier],
        verified(
            "https://limitlesstcg.com/cards/ASC/216",
            "One unit: Colorless in general, but on a Basic host that single unit may stand in for any type. Same mechanics: https://limitlesstcg.com/cards/BLK/86.",
        ),
    ),
    special_energy(
        "Boomerang Energy",
        "TWM",
        "166",
        ElementType::Colorless,
        &[Effect::DiscardRecovery],
        verified(
            "https://limitlesstcg.com/cards/TWM/166",
            "One Colorless unit. When its own host's attack effect sends it to the discard, it is reattached to that host once the attack finishes; other discards (retreat payment, opposing effects) keep it in the pile.",
        ),
    ),
    StandardCardEntry {
        canonical_name: "Froslass",
        canonical_set: "TWM",
        canonical_number: "53",
        supertype: CardSupertype::Creature,
        stage: Some(CreatureStage::Stage1),
        element: Some(ElementType::Water),
        hp: 90,
        categories: &[Effect::PlaceDamageCounters, Effect::ActiveAttackDamage],
        provenance: verified(
            "https://limitlesstcg.com/cards/TWM/53",
            "Stage 1 from Snorunt. Passive Ability: each Checkup, every creature in play on either side that has an Ability gets one damage counter, Froslass copies excepted. Attack: Water plus one Colorless for 60. Same mechanics: https://limitlesstcg.com/cards/TWM/174, https://limitlesstcg.com/cards/SVP/117.",
        ),
        ..BASE
    },
    tool(
        "Brave Bangle",
        "WHT",
        "80",
        false,
        verified(
            "https://limitlesstcg.com/cards/WHT/80",
            "A host lacking a Rule Box adds 30 to its attack damage against an opposing Active ex, ahead of Weakness and Resistance. Same mechanics: https://limitlesstcg.com/cards/PBL/104.",
        ),
    ),
    tool(
        "Maximum Belt",
        "TEF",
        "154",
        true,
        verified(
            "https://limitlesstcg.com/cards/TEF/154",
            "ACE SPEC Tool (printed ACE SPEC banner). Any host adds 50 to its attack damage against an opposing Active ex, ahead of Weakness and Resistance. Same mechanics: https://limitlesstcg.com/cards/PRE/117.",
        ),
    ),
    tool(
        "Counter Gain",
        "SSP",
        "169",
        false,
        verified(
            "https://limitlesstcg.com/cards/SSP/169",
            "While its owner has strictly more Prize cards left than the opponent, the host's attacks need one fewer Colorless; typed requirements never shrink. Same mechanics: https://limitlesstcg.com/cards/SSP/249, https://limitlesstcg.com/cards/ASC/186, https://limitlesstcg.com/cards/ASC/259.",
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
    alias("DLR", "132", "CRI", "84"),
    alias("BLK", "86", "ASC", "216"),
    alias("TWM", "174", "TWM", "53"),
    alias("SVP", "117", "TWM", "53"),
    alias("PBL", "104", "WHT", "80"),
    alias("PRE", "117", "TEF", "154"),
    alias("SSP", "249", "SSP", "169"),
    alias("ASC", "186", "SSP", "169"),
    alias("ASC", "259", "SSP", "169"),
];

fn energy(provision: EnergyProvision) -> CardDraft {
    CardDraft {
        energy_provision: provision,
        ..CardDraft::default()
    }
}

fn passive(passive: PassiveEffect) -> CardDraft {
    CardDraft {
        passive,
        ..CardDraft::default()
    }
}

/// Opposing Active ex filter. Every Rule Box creature in the 2026-02 Standard pool is an ex
/// (enforced by `every_rule_box_creature_in_the_pool_is_an_ex`), so `RuleBox` is exact.
const EX: BoardFilter = BoardFilter::RuleBox;

pub fn author_card(entry: &StandardCardEntry) -> Option<Result<CardDraft, BuildError>> {
    use Element::{Darkness, Lightning, Metal, Water};

    let build = || -> Result<Option<CardDraft>, BuildError> {
        let draft = match (entry.canonical_set, entry.canonical_number) {
            ("CRI", "84") => energy(EnergyProvision::ElementConditionShield(Water)),
            ("PBL", "84") => energy(EnergyProvision::ElementActiveDamageBonus {
                element: Lightning,
                amount: 20,
            }),
            ("CRI", "85") => energy(EnergyProvision::ElementFreeRetreat(Metal)),
            ("PBL", "83") => energy(EnergyProvision::ElementBenchDamageShield(Darkness)),
            ("ASC", "216") => energy(EnergyProvision::BasicHostAnyElement),
            ("TWM", "166") => energy(EnergyProvision::ReturnAfterHostAttackDiscard),
            ("TWM", "53") => CardDraft {
                evolves_from: Some("Snorunt"),
                weakness: Some(Metal),
                retreat: 1,
                passive: PassiveEffect::CheckupPlaceCountersOnAbilities { counters: 1 },
                attacks: vec![plain_attack(EnergyCost::single(Water, 1, 1), 60)?],
                ..CardDraft::default()
            },
            ("WHT", "80") => passive(PassiveEffect::HostDamageBoostVsFilter {
                defender: EX,
                require_non_rule_box: true,
                amount: 30,
            }),
            ("TEF", "154") => passive(PassiveEffect::HostDamageBoostVsFilter {
                defender: EX,
                require_non_rule_box: false,
                amount: 50,
            }),
            ("SSP", "169") => {
                passive(PassiveEffect::AttackCostReductionIfMorePrizes { colorless: 1 })
            }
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
        worlds_2026::{card_def_id, render_card_text, resolved_deck_def_ids},
    };
    use prizeline_core::{
        Action, COND_CONFUSED, COND_POISONED, CardDefId, EnergyKind as CoreEnergyKind,
        FormatConfig, MAX_BOARD_SLOTS, MatchSpec, MatchState, Phase, PlayerView, Seat,
        SettledBoardSlot, SettledMainSnapshot, Supertype, TrainerKind as CoreTrainerKind,
        active_slot,
    };
    use prizeline_dsl::{render_program_text, verify_program, verify_ruling_ref};

    const OWN_BENCH: usize = active_slot(Seat::P0) + 1;
    const OPP_ACTIVE: usize = active_slot(Seat::P1);
    const OPP_BENCH: usize = OPP_ACTIVE + 1;
    const ATTACK: Action = Action::Attack { attack_idx: 0 };

    fn id(name: &str) -> CardDefId {
        card_def_id(name).unwrap()
    }

    fn pid(set: &str, number: &str) -> CardDefId {
        CardDefId(resolve_printing(&PrintingId::new(set, number)).unwrap() as u16)
    }

    fn card(name: &str) -> (CardDefId, i32) {
        (id(name), 0)
    }

    fn cards(names: &[&str]) -> Vec<(CardDefId, i32)> {
        names.iter().map(|n| card(n)).collect()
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

    fn empty_board() -> [SettledBoardSlot<'static>; MAX_BOARD_SLOTS] {
        [SettledBoardSlot::default(); MAX_BOARD_SLOTS]
    }

    struct Setup<'a> {
        hand: &'a [&'a str],
        /// Prize cards remaining per seat.
        prizes: [usize; 2],
    }

    impl Default for Setup<'_> {
        fn default() -> Self {
            Self {
                hand: &[],
                prizes: [6, 6],
            }
        }
    }

    struct Game {
        spec: MatchSpec,
        state: MatchState,
    }

    impl Game {
        fn new(board: &[SettledBoardSlot<'_>; MAX_BOARD_SLOTS]) -> Self {
            Self::with(board, &Setup::default())
        }

        /// Settled turn-3 Main phase for P0; decks are padded with Psychic Energy.
        fn with(board: &[SettledBoardSlot<'_>; MAX_BOARD_SLOTS], setup: &Setup<'_>) -> Self {
            let filler = card("Psychic Energy");
            let prizes = [vec![filler; setup.prizes[0]], vec![filler; setup.prizes[1]]];
            let hands = [cards(setup.hand), Vec::new()];
            let build = |seat: usize, slots: &[SettledBoardSlot<'_>]| {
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
                let pile =
                    vec![filler; 60 - in_play.len() - prizes[seat].len() - hands[seat].len()];
                let defs = in_play
                    .iter()
                    .chain(&prizes[seat])
                    .chain(&hands[seat])
                    .chain(&pile)
                    .map(|&(def, _)| def)
                    .collect::<Vec<_>>();
                (defs, pile)
            };
            let (p0, pile0) = build(0, &board[..OPP_ACTIVE]);
            let (p1, pile1) = build(1, &board[OPP_ACTIVE..]);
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
                hand: [&hands[0], &hands[1]],
                discard: [&[]; 2],
                lost: [&[]; 2],
                deck: [&pile0, &pile1],
                prizes: [&prizes[0], &prizes[1]],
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

        fn slot(&self, slot: usize) -> prizeline_core::BoardSlotView {
            self.view().board[slot].clone().expect("occupied slot")
        }

        fn damage(&self, slot: usize) -> u16 {
            self.slot(slot).damage
        }

        fn retreat(&self, slot: usize) -> u8 {
            self.state.effective_retreat_cost(&self.spec, slot)
        }
    }

    #[test]
    fn every_printing_is_verified_compiles_renders_and_resolves_aliases() {
        let pool = compile_standard_card_pool().unwrap();
        let rellors = [id("Rellor"); 60];
        let spec = MatchSpec::with_programs(
            FormatConfig::STANDARD_2026_02,
            pool.card_defs.clone(),
            pool.programs.clone(),
            &rellors,
            &rellors,
        )
        .unwrap();
        assert_eq!(ENTRIES.len(), 10);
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
                id(entry.canonical_name).0 as usize,
                idx,
                "{}",
                entry.canonical_name
            );
            let def = spec.def(CardDefId(idx as u16));
            let text = render_card_text(entry, def, spec.programs());
            assert_eq!(text, pool.card_text[idx]);
            assert!(
                !text.trim().is_empty() && !text.contains("No effect."),
                "{text}"
            );
            for atk in def.attacks.iter().flatten() {
                let program = spec.program(atk.program.unwrap());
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
            "4 Snorunt ASC 46\n2 Froslass TWM 53\n1 Froslass TWM 174\n1 Froslass SVP 117\n\
             2 Bubbly Water Energy CRI 84\n2 Bubbly Water Energy DLR 132\n\
             2 Prism Energy ASC 216\n2 Prism Energy BLK 86\n4 Boomerang Energy TWM 166\n\
             1 Counter Gain SSP 169\n1 Counter Gain SSP 249\n1 Counter Gain ASC 186\n1 Counter Gain ASC 259\n\
             2 Brave Bangle WHT 80\n2 Brave Bangle PBL 104\n1 Maximum Belt PRE 117\n\
             4 Voltaic Lightning Energy PBL 84\n4 Magnetic Metal Energy CRI 85\n\
             4 Shadowy Darkness Energy PBL 83\n19 Water Energy SVE 3",
        )
        .unwrap();
        let deck = resolved_deck_def_ids(&deck);
        assert!(deck[4..8].iter().all(|&d| d == id("Froslass")));
        assert!(deck[8..12].iter().all(|&d| d == id("Bubbly Water Energy")));
        assert!(deck[12..16].iter().all(|&d| d == id("Prism Energy")));
        assert!(deck[20..24].iter().all(|&d| d == id("Counter Gain")));
        assert!(deck[24..28].iter().all(|&d| d == id("Brave Bangle")));
        assert_eq!(deck[28], id("Maximum Belt"));
    }

    #[test]
    fn maximum_belt_is_the_only_ace_spec_and_counts_against_the_limit() {
        let deck = |belts: &str| {
            parse_and_validate_standard_deck(&format!(
                "4 Snorunt ASC 46\n{belts}\n54 Water Energy SVE 3"
            ))
        };
        assert!(deck("1 Maximum Belt TEF 154\n1 Brave Bangle WHT 80").is_ok());
        assert_eq!(
            deck("1 Maximum Belt TEF 154\n1 Maximum Belt PRE 117"),
            Err(crate::DecklistError::TooManyAceSpecs { count: 2 })
        );
    }

    #[test]
    fn compiled_faces_match_the_printings() {
        let pool = compile_standard_card_pool().unwrap();
        let def = |name: &str| pool.card_defs[id(name).0 as usize];
        for (name, element, provision) in [
            (
                "Bubbly Water Energy",
                Element::Water,
                EnergyProvision::ElementConditionShield(Element::Water),
            ),
            (
                "Voltaic Lightning Energy",
                Element::Lightning,
                EnergyProvision::ElementActiveDamageBonus {
                    element: Element::Lightning,
                    amount: 20,
                },
            ),
            (
                "Magnetic Metal Energy",
                Element::Metal,
                EnergyProvision::ElementFreeRetreat(Element::Metal),
            ),
            (
                "Shadowy Darkness Energy",
                Element::Darkness,
                EnergyProvision::ElementBenchDamageShield(Element::Darkness),
            ),
            (
                "Prism Energy",
                Element::Colorless,
                EnergyProvision::BasicHostAnyElement,
            ),
            (
                "Boomerang Energy",
                Element::Colorless,
                EnergyProvision::ReturnAfterHostAttackDiscard,
            ),
        ] {
            let d = def(name);
            assert_eq!(d.supertype, Supertype::Energy, "{name}");
            assert_eq!(d.energy_kind, Some(CoreEnergyKind::Special), "{name}");
            assert_eq!(d.element, element, "{name}");
            assert_eq!(d.energy_provision, provision, "{name}");
            assert_eq!(d.energy_amount, 1, "{name}");
        }
        for name in ["Brave Bangle", "Maximum Belt", "Counter Gain"] {
            let d = def(name);
            assert_eq!(d.trainer_kind, Some(CoreTrainerKind::Tool), "{name}");
            assert_eq!(d.is_ace_spec, name == "Maximum Belt", "{name}");
            assert!(d.trainer_program.is_none(), "{name}");
        }
        let froslass = def("Froslass");
        assert_eq!(froslass.stage, Some(prizeline_core::Stage::Stage1));
        assert_eq!(
            froslass.evolves_from_species,
            Some(def("Snorunt").species_id)
        );
        assert_eq!((froslass.hp, froslass.element), (90, Element::Water));
        assert_eq!(
            (froslass.weakness, froslass.resistance),
            (Some(Element::Metal), None)
        );
        assert_eq!(froslass.retreat_cost, 1);
        assert_eq!(
            froslass.passive,
            PassiveEffect::CheckupPlaceCountersOnAbilities { counters: 1 }
        );
        let atk = froslass.attacks[0].unwrap();
        assert_eq!(
            (atk.cost, atk.base_damage),
            (EnergyCost::single(Element::Water, 1, 1), 60)
        );
        assert!(froslass.attacks[1].is_none() && froslass.ability.is_none());
        // Alternate Froslass printings share the canonical species and definition.
        assert_eq!(pid("TWM", "174"), id("Froslass"));
        assert_eq!(pid("SVP", "117"), id("Froslass"));
    }

    #[test]
    fn every_rule_box_creature_in_the_pool_is_an_ex() {
        for entry in all_standard_cards().iter().filter(|e| e.has_rule_box) {
            assert!(
                entry.canonical_name.ends_with(" ex"),
                "{} has a Rule Box but is not an ex: `EX = RuleBox` is no longer exact",
                entry.canonical_name
            );
        }
    }

    #[test]
    fn bubbly_water_cures_a_water_host_but_not_other_types() {
        let mut board = empty_board();
        board[0] = SettledBoardSlot {
            special_conditions: COND_POISONED | COND_CONFUSED,
            ..basic("Snorunt")
        };
        board[OWN_BENCH] = SettledBoardSlot {
            special_conditions: COND_POISONED,
            ..basic("Rellor")
        };
        board[OPP_ACTIVE] = basic("Dhelmise");
        let setup = Setup {
            hand: &["Bubbly Water Energy"],
            ..Setup::default()
        };
        let mut g = Game::with(&board, &setup);
        g.act(Action::AttachEnergy {
            def_id: id("Bubbly Water Energy"),
            slot: 0,
        });
        assert_eq!(g.slot(0).special_conditions, 0);
        // It alone pays Snorunt's [W] attack.
        assert!(g.legal(ATTACK));
        // Poison is gone, so Checkup places nothing on the Water Active.
        g.act(Action::EndTurn);
        assert_eq!(g.damage(0), 0);

        // A Grass host keeps its conditions.
        let mut g = Game::with(&board, &setup);
        g.act(Action::AttachEnergy {
            def_id: id("Bubbly Water Energy"),
            slot: OWN_BENCH as u8,
        });
        assert_eq!(g.slot(OWN_BENCH).special_conditions, COND_POISONED);
    }

    #[test]
    fn voltaic_lightning_adds_20_before_weakness_for_lightning_hosts_only() {
        let volt = [card("Voltaic Lightning Energy"), card("Lightning Energy")];
        let plain = [card("Lightning Energy"), card("Lightning Energy")];
        let mut board = empty_board();
        board[0] = SettledBoardSlot {
            attached_energy: &volt,
            ..basic("Tapu Koko ex")
        };
        board[OPP_ACTIVE] = basic("Dhelmise");
        let mut g = Game::new(&board);
        g.act(ATTACK);
        assert_eq!(g.damage(OPP_ACTIVE), 60 + 20);

        board[0].attached_energy = &plain;
        let mut g = Game::new(&board);
        g.act(ATTACK);
        assert_eq!(g.damage(OPP_ACTIVE), 60);

        // Voltaic alone pays the Lightning requirement (it provides Lightning while attached).
        let only = [card("Voltaic Lightning Energy"), card("Psychic Energy")];
        board[0].attached_energy = &only;
        assert!(Game::new(&board).legal(ATTACK));

        // A Grass host gains nothing even though the card is attached.
        let rellor = [card("Voltaic Lightning Energy")];
        board[0] = SettledBoardSlot {
            attached_energy: &rellor,
            ..basic("Rellor")
        };
        let mut g = Game::new(&board);
        g.act(ATTACK);
        assert_eq!(g.damage(OPP_ACTIVE), 30);

        // Applied before Weakness: Lightning into a Lightning-weak Active doubles 60 + 20.
        board[0] = SettledBoardSlot {
            attached_energy: &volt,
            ..basic("Tapu Koko ex")
        };
        board[OPP_ACTIVE] = basic("Mega Skarmory ex");
        let mut g = Game::new(&board);
        g.act(ATTACK);
        assert_eq!(g.damage(OPP_ACTIVE), (60 + 20) * 2);
    }

    #[test]
    fn magnetic_metal_zeroes_retreat_only_on_metal_hosts() {
        let metal = [card("Magnetic Metal Energy")];
        let mut board = empty_board();
        board[0] = basic("Beldum");
        board[OWN_BENCH] = SettledBoardSlot {
            attached_energy: &metal,
            ..basic("Rellor")
        };
        board[OPP_ACTIVE] = basic("Dhelmise");
        let g = Game::new(&board);
        assert_eq!((g.retreat(0), g.retreat(OWN_BENCH)), (1, 1));

        board[0].attached_energy = &metal;
        board[OWN_BENCH].attached_energy = &[];
        let mut g = Game::new(&board);
        assert_eq!(g.retreat(0), 0);
        g.act(Action::Retreat {
            bench_slot: OWN_BENCH as u8,
        });
        let moved = g.slot(OWN_BENCH);
        assert_eq!(moved.root_def, Some(id("Beldum")));
        assert_eq!(moved.attached_energy, [id("Magnetic Metal Energy")]);
        assert!(
            g.view().own_discard.is_empty(),
            "free retreat discards nothing"
        );
    }

    #[test]
    fn shadowy_darkness_shields_benched_darkness_hosts_from_attack_damage() {
        let three = [card("Psychic Energy"); 3];
        let shadow = [card("Shadowy Darkness Energy")];
        let mut board = empty_board();
        board[0] = SettledBoardSlot {
            attached_energy: &three,
            ..basic("Fezandipiti ex")
        };
        board[OPP_ACTIVE] = SettledBoardSlot {
            attached_energy: &shadow,
            ..basic("Yveltal")
        };
        board[OPP_BENCH] = SettledBoardSlot {
            attached_energy: &shadow,
            ..basic("Yveltal")
        };
        board[OPP_BENCH + 1] = SettledBoardSlot {
            attached_energy: &shadow,
            ..basic("Dhelmise")
        };
        board[OPP_BENCH + 2] = basic("Yveltal");
        for (target, expected) in [
            (OPP_BENCH, Some(0)),
            (OPP_BENCH + 1, Some(100)),
            (OPP_BENCH + 2, Some(100)),
            (OPP_ACTIVE, Some(100)),
        ] {
            let mut g = Game::new(&board);
            g.act(ATTACK);
            g.act(Action::ChooseSlot { slot: target as u8 });
            assert_eq!(
                g.view().board[target].as_ref().map(|s| s.damage),
                expected,
                "target slot {target}"
            );
        }
    }

    #[test]
    fn prism_energy_is_any_type_on_basics_and_colorless_on_evolutions() {
        let prism = [card("Prism Energy")];
        let mut board = empty_board();
        board[0] = SettledBoardSlot {
            attached_energy: &prism,
            ..basic("Ethan's Cyndaquil")
        };
        board[OPP_ACTIVE] = basic("Dhelmise");
        assert!(Game::new(&board).legal(ATTACK), "Prism pays [R] on a Basic");

        // Froslass needs [W][C]: Prism counts only as Colorless on a Stage 1.
        let snorunt = [card("Snorunt")];
        let two_prism = [card("Prism Energy"); 2];
        let water_prism = [card("Water Energy"), card("Prism Energy")];
        board[0] = SettledBoardSlot {
            under_evolutions: &snorunt,
            attached_energy: &two_prism,
            ..basic("Froslass")
        };
        assert!(!Game::new(&board).legal(ATTACK));
        board[0].attached_energy = &water_prism;
        let mut g = Game::new(&board);
        assert!(g.legal(ATTACK));
        g.act(ATTACK);
        assert_eq!(g.damage(OPP_ACTIVE), 60);
    }

    #[test]
    fn boomerang_energy_returns_only_after_its_hosts_own_attack_discard() {
        let energy = [card("Fire Energy"), card("Boomerang Energy")];
        let mut board = empty_board();
        board[0] = SettledBoardSlot {
            attached_energy: &energy,
            ..basic("Ethan's Cyndaquil")
        };
        board[OPP_ACTIVE] = basic("Dhelmise");

        // Discarding Boomerang through the attack's own effect: it comes straight back.
        let mut g = Game::new(&board);
        g.act(ATTACK);
        assert!(g.legal(choose("Boomerang Energy")) && g.legal(choose("Fire Energy")));
        g.act(choose("Boomerang Energy"));
        let v = g.view();
        assert_eq!(v.active_seat, Seat::P1);
        assert!(v.own_discard.is_empty());
        let mut attached = g.slot(0).attached_energy;
        attached.sort();
        let mut expected = vec![id("Fire Energy"), id("Boomerang Energy")];
        expected.sort();
        assert_eq!(attached, expected);
        assert_eq!(g.damage(OPP_ACTIVE), 30);

        // Discarding the other card leaves Boomerang attached and the Fire Energy discarded.
        let mut g = Game::new(&board);
        g.act(ATTACK);
        g.act(choose("Fire Energy"));
        assert_eq!(g.view().own_discard, [id("Fire Energy")]);
        assert_eq!(g.slot(0).attached_energy, [id("Boomerang Energy")]);

        // Paying a Retreat Cost is not an attack effect: Boomerang stays in the discard.
        let boomerang = [card("Boomerang Energy")];
        board[0] = SettledBoardSlot {
            attached_energy: &boomerang,
            ..basic("Snorunt")
        };
        board[OWN_BENCH] = basic("Rellor");
        let mut g = Game::new(&board);
        g.act(Action::Retreat {
            bench_slot: OWN_BENCH as u8,
        });
        if g.view().phase == Phase::AwaitPrompt {
            g.act(choose("Boomerang Energy"));
        }
        assert_eq!(g.view().own_discard, [id("Boomerang Energy")]);
        assert!(g.slot(OWN_BENCH).attached_energy.is_empty());
    }

    #[test]
    fn froslass_checkup_counters_hit_every_ability_holder_except_froslass() {
        let snorunt = [card("Snorunt")];
        let froslass = SettledBoardSlot {
            under_evolutions: &snorunt,
            ..basic("Froslass")
        };
        let mut board = empty_board();
        board[0] = froslass;
        board[OWN_BENCH] = basic("Munkidori"); // activated Ability
        board[OWN_BENCH + 1] = basic("Psyduck"); // passive Ability
        board[OWN_BENCH + 2] = basic("Rellor"); // no Ability
        board[OPP_ACTIVE] = basic("Fezandipiti ex"); // activated Ability, opposing Active
        board[OPP_BENCH] = SettledBoardSlot {
            root: Some((pid("MEG", "54"), 0)),
            turn_entered: 1,
            ..SettledBoardSlot::default()
        }; // Abra (MEG/54): no Ability
        board[OPP_BENCH + 1] = SettledBoardSlot {
            root: Some((pid("TWM", "80"), 0)),
            turn_entered: 1,
            ..SettledBoardSlot::default()
        }; // Abra (TWM/80): has an Ability
        board[OPP_BENCH + 2] = basic("Snorunt");

        let expect = |g: &Game, per: u16| {
            assert_eq!(g.damage(0), 0, "Froslass never counts itself");
            assert_eq!(g.damage(OWN_BENCH), 10 * per);
            assert_eq!(g.damage(OWN_BENCH + 1), 10 * per);
            assert_eq!(g.damage(OWN_BENCH + 2), 0);
            assert_eq!(g.damage(OPP_ACTIVE), 10 * per);
            assert_eq!(g.damage(OPP_BENCH), 0);
            assert_eq!(g.damage(OPP_BENCH + 1), 10 * per);
            assert_eq!(g.damage(OPP_BENCH + 2), 0);
        };
        let mut g = Game::new(&board);
        g.act(Action::EndTurn);
        expect(&g, 1);

        // A second Froslass adds its own counter; neither Froslass is hit by the other.
        board[OWN_BENCH + 3] = froslass;
        let mut g = Game::new(&board);
        g.act(Action::EndTurn);
        expect(&g, 2);
        assert_eq!(g.damage(OWN_BENCH + 3), 0);
    }

    #[test]
    fn froslass_attack_needs_water_plus_one_and_hits_for_60() {
        let snorunt = [card("Snorunt")];
        let water = [card("Water Energy")];
        let mut board = empty_board();
        board[0] = SettledBoardSlot {
            under_evolutions: &snorunt,
            attached_energy: &water,
            ..basic("Froslass")
        };
        board[OPP_ACTIVE] = basic("Dhelmise");
        assert!(!Game::new(&board).legal(ATTACK));
        let two = [card("Water Energy"), card("Psychic Energy")];
        board[0].attached_energy = &two;
        let mut g = Game::new(&board);
        g.act(ATTACK);
        assert_eq!(g.damage(OPP_ACTIVE), 60);
    }

    #[test]
    fn brave_bangle_boosts_non_rule_box_hosts_against_an_ex_only() {
        let bangle = [card("Brave Bangle")];
        let one = [card("Psychic Energy")];
        let two = [card("Lightning Energy"); 2];
        let mut board = empty_board();
        board[0] = SettledBoardSlot {
            attached_energy: &one,
            attached_tools: &bangle,
            ..basic("Rellor")
        };
        board[OPP_ACTIVE] = basic("Mega Kangaskhan ex");
        let mut g = Game::new(&board);
        g.act(ATTACK);
        assert_eq!(g.damage(OPP_ACTIVE), 30 + 30);

        // Not an ex: no bonus.
        board[OPP_ACTIVE] = basic("Dhelmise");
        let mut g = Game::new(&board);
        g.act(ATTACK);
        assert_eq!(g.damage(OPP_ACTIVE), 30);

        // A Rule Box host gains nothing even against an ex.
        board[0] = SettledBoardSlot {
            attached_energy: &two,
            attached_tools: &bangle,
            ..basic("Tapu Koko ex")
        };
        board[OPP_ACTIVE] = basic("Mega Kangaskhan ex");
        let mut g = Game::new(&board);
        g.act(ATTACK);
        assert_eq!(g.damage(OPP_ACTIVE), 60);
    }

    #[test]
    fn maximum_belt_boosts_any_host_against_an_ex_only() {
        let belt = [card("Maximum Belt")];
        let one = [card("Psychic Energy")];
        let two = [card("Lightning Energy"); 2];
        let mut board = empty_board();
        board[0] = SettledBoardSlot {
            attached_energy: &one,
            attached_tools: &belt,
            ..basic("Rellor")
        };
        board[OPP_ACTIVE] = basic("Mega Kangaskhan ex");
        let mut g = Game::new(&board);
        g.act(ATTACK);
        assert_eq!(g.damage(OPP_ACTIVE), 30 + 50);

        board[OPP_ACTIVE] = basic("Dhelmise");
        let mut g = Game::new(&board);
        g.act(ATTACK);
        assert_eq!(g.damage(OPP_ACTIVE), 30);

        board[0] = SettledBoardSlot {
            attached_energy: &two,
            attached_tools: &belt,
            ..basic("Tapu Koko ex")
        };
        board[OPP_ACTIVE] = basic("Mega Kangaskhan ex");
        let mut g = Game::new(&board);
        g.act(ATTACK);
        assert_eq!(g.damage(OPP_ACTIVE), 60 + 50);
    }

    #[test]
    fn counter_gain_discounts_one_colorless_only_while_behind_on_prizes_taken() {
        let snorunt = [card("Snorunt")];
        let gain = [card("Counter Gain")];
        let water = [card("Water Energy")];
        let mut board = empty_board();
        board[0] = SettledBoardSlot {
            under_evolutions: &snorunt,
            attached_energy: &water,
            attached_tools: &gain,
            ..basic("Froslass")
        };
        board[OPP_ACTIVE] = basic("Dhelmise");
        for (prizes, legal) in [
            ([6, 6], false),
            ([6, 5], true),
            ([4, 5], false),
            ([2, 1], true),
        ] {
            let g = Game::with(
                &board,
                &Setup {
                    prizes,
                    ..Setup::default()
                },
            );
            assert_eq!(g.legal(ATTACK), legal, "prizes left {prizes:?}");
        }

        // The typed [W] requirement is never discounted.
        board[0].attached_energy = &[];
        let g = Game::with(
            &board,
            &Setup {
                prizes: [6, 1],
                ..Setup::default()
            },
        );
        assert!(!g.legal(ATTACK));
        let cost =
            g.state
                .effective_attack_cost(&g.spec, 0, EnergyCost::single(Element::Water, 1, 1));
        assert_eq!(cost, EnergyCost::single(Element::Water, 1, 0));

        // Attacking with the discount still deals the printed 60.
        board[0].attached_energy = &water;
        let mut g = Game::with(
            &board,
            &Setup {
                prizes: [6, 5],
                ..Setup::default()
            },
        );
        g.act(ATTACK);
        assert_eq!(g.damage(OPP_ACTIVE), 60);
    }
}
