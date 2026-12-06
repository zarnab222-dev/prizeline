//! Separable Standard competitive card definitions, mechanic-category registry,
//! and Limitless / PTCGL decklist import boundary.
//!
//! See `docs/PROVENANCE.md` for independent authoring and `ruling_ref` gates.

pub mod author;
pub mod tier1a_dragapult_alakazam;
pub mod tier1b_dark_psychic_techs;
pub mod tier1b_fighting_rock_mega;
pub mod tier1b_grass_tera_box;
pub mod tier2a_dusknoir_psychic_techs;
pub mod tier2b_talonflame_rayquaza_fighting;
pub mod tier2c_basic_box_dhelmise;
pub mod tier2d_zoroark_sharpedo_dark;
pub mod tier3a_rayquaza_zoroark_dark;
pub mod tier3b_basic_box_bolt;
pub mod tier3c_meganium_hydrapple_grass;
pub mod tier3d_excadrill_metal_techs;
pub mod tier3e_crustle_water_festival;
pub mod tier3f_beedrill_grimmsnarl_support;
pub mod tier3g_charizard_ceruledge_yanmega;
pub mod tier3h_ethan_cynthia_core;
pub mod tier3i_rocket_core;
pub mod tier3j_trainers_and_techs;
pub mod tier3k_hop_iono_lightning;
pub mod tier3l_mega_and_misc_techs;
pub mod tier4a_rocket_and_festival_m7b;
pub mod tier4b_special_energy_and_checkup_m7b;
pub mod tier4c_arboliva_okidogi_lopunny_gengar;
pub mod tier4d_chandelure_noctowl_eevee_trainers;
pub mod tier4e_bellibolt_dragonite_hydreigon_abomasnow;
pub mod tier4f_archaludon_mamoswine_doublade_cinccino;
pub mod tier4g_decidueye_palafin_eelektross_sinistcha;
pub mod tier4h_azumarill_slaking_slowking;
pub mod tier4i_misc_basics_and_evos;
pub mod tier4j_remaining_trainers;
pub mod worlds_2026;

pub use author::compile_standard_card_pool;

pub mod traits {
    pub const TRAIT_N: u32 = 1 << 0;
    pub const TRAIT_TEAM_ROCKET: u32 = 1 << 1;
    pub const TRAIT_MEGA: u32 = 1 << 2;
    pub const TRAIT_TERA: u32 = 1 << 3;
    pub const TRAIT_ANCIENT: u32 = 1 << 4;
    pub const TRAIT_FUTURE: u32 = 1 << 5;
    pub const TRAIT_HIDE_N_SNEAK: u32 = 1 << 6;
    pub const TRAIT_ETHAN: u32 = 1 << 7;
    pub const TRAIT_HOP: u32 = 1 << 8;
    pub const TRAIT_IONO: u32 = 1 << 9;
    pub const TRAIT_LILLIE: u32 = 1 << 10;
    pub const TRAIT_MARNIE: u32 = 1 << 11;
    pub const TRAIT_STEVEN: u32 = 1 << 12;
    pub const TRAIT_CYNTHIA: u32 = 1 << 13;
    pub const TRAIT_FESTIVAL: u32 = 1 << 14;
}

use std::collections::HashMap;
use std::fmt;

use prizeline_dsl::{
    CardSupertype, CreatureStage, EffectCategory, ElementType, EnergyKind, RulingRef, TrainerKind,
};

/// Canonical printing identity parsed from Limitless / PTCGL decklist lines.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct PrintingId {
    pub set_code: String,
    pub collector_number: String,
}

impl PrintingId {
    pub fn new(set_code: impl Into<String>, collector_number: impl Into<String>) -> Self {
        Self {
            set_code: set_code.into().to_ascii_uppercase(),
            collector_number: collector_number.into(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CardVerificationStatus {
    Draft,
    Verified,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CardProvenance {
    pub status: CardVerificationStatus,
    pub ruling: RulingRef,
}

/// Structural descriptor for a canonical Standard card in the v0.1 registry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StandardCardEntry {
    pub canonical_name: &'static str,
    pub canonical_set: &'static str,
    pub canonical_number: &'static str,
    pub supertype: CardSupertype,
    pub stage: Option<CreatureStage>,
    pub trainer_kind: Option<TrainerKind>,
    pub energy_kind: Option<EnergyKind>,
    pub element: Option<ElementType>,
    pub hp: u16,
    pub prize_value: u8,
    pub trait_mask: u32,
    pub has_rule_box: bool,
    pub is_ace_spec: bool,
    pub is_tera: bool,
    pub categories: &'static [EffectCategory],
    pub provenance: CardProvenance,
}

impl StandardCardEntry {
    pub fn is_basic_energy(&self) -> bool {
        self.supertype == CardSupertype::Energy && self.energy_kind == Some(EnergyKind::Basic)
    }

    pub fn is_basic_pokemon(&self) -> bool {
        self.supertype == CardSupertype::Creature && self.stage == Some(CreatureStage::Basic)
    }
}

/// Parsed raw line from a Limitless or PTCGL clipboard decklist.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DecklistLine {
    pub count: u8,
    pub name: String,
    pub printing: PrintingId,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DecklistError {
    InvalidLine { line_no: usize, raw: String },
    ZeroCount { line_no: usize, raw: String },
    UnsupportedPrinting { name: String, printing: PrintingId },
    WrongCardCount { total: usize },
    NoBasicPokemon,
    TooManyCopies { card_name: String, count: usize },
    TooManyAceSpecs { count: usize },
}

impl fmt::Display for DecklistError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidLine { line_no, raw } => {
                write!(f, "line {line_no}: cannot parse decklist entry '{raw}'")
            }
            Self::ZeroCount { line_no, raw } => {
                write!(f, "line {line_no}: card count must be >= 1 in '{raw}'")
            }
            Self::UnsupportedPrinting { name, printing } => write!(
                f,
                "unsupported printing: {name} ({} {})",
                printing.set_code, printing.collector_number
            ),
            Self::WrongCardCount { total } => {
                write!(
                    f,
                    "standard deck must contain exactly 60 cards, got {total}"
                )
            }
            Self::NoBasicPokemon => write!(f, "deck must include at least 1 Basic Pokemon"),
            Self::TooManyCopies { card_name, count } => {
                write!(f, "deck has {count} copies of '{card_name}' (max 4)")
            }
            Self::TooManyAceSpecs { count } => {
                write!(f, "deck has {count} ACE SPEC cards (max 1)")
            }
        }
    }
}

impl std::error::Error for DecklistError {}

/// Validated 60-card Standard deck resolved to canonical registry indices.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolvedDeck {
    pub entries: Vec<(usize, u8)>,
}

impl ResolvedDeck {
    pub fn total_cards(&self) -> usize {
        self.entries.iter().map(|&(_, c)| c as usize).sum()
    }
}

/// Parse Limitless TCG or PTCGL clipboard decklists into structured lines.
///
/// Accepts `#` comments, blank lines, section headers (`Pokémon: 19`,
/// `Pokémon (19)`, `Trainer: 32`, `Energy: 9`, `Total Cards: 60`), Limitless
/// lines (`4 Dreepy TWM 128`), and PTCGL lines (`3 Basic {R} Energy SVE 10`
/// with optional trailing `PH` foil marker).
pub fn parse_decklist(input: &str) -> Result<Vec<DecklistLine>, DecklistError> {
    let mut out = Vec::new();
    for (idx, raw_line) in input.lines().enumerate() {
        let line_no = idx + 1;
        let line = raw_line.trim();
        if line.is_empty() || line.starts_with('#') || is_section_header(line) {
            continue;
        }

        let mut tokens: Vec<&str> = line.split_whitespace().collect();
        if tokens.len() < 4 {
            return Err(DecklistError::InvalidLine {
                line_no,
                raw: line.to_string(),
            });
        }

        // Strip trailing PTCGL foil suffix (e.g. "PH") if present.
        if tokens.len() >= 5 && tokens.last().is_some_and(|t| t.eq_ignore_ascii_case("PH")) {
            tokens.pop();
        }

        let count: u8 = tokens[0].parse().map_err(|_| DecklistError::InvalidLine {
            line_no,
            raw: line.to_string(),
        })?;
        if count == 0 {
            return Err(DecklistError::ZeroCount {
                line_no,
                raw: line.to_string(),
            });
        }

        let collector_number = tokens.pop().unwrap().to_string();
        let set_code = tokens.pop().unwrap().to_ascii_uppercase();
        let name = tokens[1..].join(" ");
        if name.is_empty() {
            return Err(DecklistError::InvalidLine {
                line_no,
                raw: line.to_string(),
            });
        }

        out.push(DecklistLine {
            count,
            name,
            printing: PrintingId {
                set_code,
                collector_number,
            },
        });
    }
    Ok(out)
}

fn is_section_header(line: &str) -> bool {
    let lower = line.to_ascii_lowercase();
    lower.starts_with("pokémon:")
        || lower.starts_with("pokemon:")
        || lower.starts_with("pokémon (")
        || lower.starts_with("pokemon (")
        || lower.starts_with("trainer:")
        || lower.starts_with("trainer (")
        || lower.starts_with("energy:")
        || lower.starts_with("energy (")
        || lower.starts_with("total cards:")
}

/// Resolve a parsed line via exact `(set, collector_number)` match or Basic
/// Energy / reprint alias rules.
pub fn resolve_card_index(line: &DecklistLine) -> Option<usize> {
    if let Some(idx) = resolve_printing(&line.printing) {
        return Some(idx);
    }

    // 2. Basic Energy aliases across any set code (SVE, MEE, Energy, etc.).
    let lower = line.name.to_ascii_lowercase();
    let target = match lower.as_str() {
        "basic {g} energy" => "grass energy",
        "basic {r} energy" => "fire energy",
        "basic {w} energy" => "water energy",
        "basic {l} energy" => "lightning energy",
        "basic {p} energy" => "psychic energy",
        "basic {f} energy" => "fighting energy",
        "basic {d} energy" => "darkness energy",
        "basic {m} energy" => "metal energy",
        name => name,
    };
    all_standard_cards().iter().position(|entry| {
        entry.is_basic_energy() && entry.canonical_name.eq_ignore_ascii_case(target)
    })
}

/// Parse, resolve, and validate a 60-card Standard decklist against official
/// deck construction rules (60 cards, >=1 Basic Pokemon, <=4 per name except
/// Basic Energy, <=1 ACE SPEC).
pub fn parse_and_validate_standard_deck(input: &str) -> Result<ResolvedDeck, DecklistError> {
    let lines = parse_decklist(input)?;
    let mut entries = Vec::with_capacity(lines.len());
    let mut name_counts: HashMap<&'static str, usize> = HashMap::new();
    let mut total = 0usize;
    let mut basic_pokemon_count = 0usize;
    let mut ace_spec_count = 0usize;

    for line in &lines {
        let idx = resolve_card_index(line).ok_or_else(|| DecklistError::UnsupportedPrinting {
            name: line.name.clone(),
            printing: line.printing.clone(),
        })?;
        let card = &all_standard_cards()[idx];
        let count = line.count as usize;
        total += count;
        if card.is_basic_pokemon() {
            basic_pokemon_count += count;
        }
        if card.is_ace_spec {
            ace_spec_count += count;
        }
        if !card.is_basic_energy() {
            let entry = name_counts.entry(card.canonical_name).or_insert(0);
            *entry += count;
            if *entry > 4 {
                return Err(DecklistError::TooManyCopies {
                    card_name: card.canonical_name.to_string(),
                    count: *entry,
                });
            }
        }
        entries.push((idx, line.count));
    }

    if total != 60 {
        return Err(DecklistError::WrongCardCount { total });
    }
    if basic_pokemon_count == 0 {
        return Err(DecklistError::NoBasicPokemon);
    }
    if ace_spec_count > 1 {
        return Err(DecklistError::TooManyAceSpecs {
            count: ace_spec_count,
        });
    }

    Ok(ResolvedDeck { entries })
}

/// Functional reprint printing aliases (set, collector_number, canonical_name).
pub const PRINTING_ALIASES: &[(&str, &str, &str)] = &[
    ("PAL", "172", "Boss's Orders"),
    ("BRS", "132", "Boss's Orders"),
    ("SVI", "196", "Ultra Ball"),
    ("PAF", "91", "Ultra Ball"),
    ("SVI", "191", "Rare Candy"),
    ("PAF", "89", "Rare Candy"),
    ("SFA", "61", "Night Stretcher"),
    ("SFA", "38", "Fezandipiti ex"),
    ("PRE", "4", "Budew"),
    ("SVI", "168", "Crushing Hammer"),
    ("SCR", "133", "Crispin"),
];

const fn card_ref(source: &'static str, note: &'static str) -> CardProvenance {
    CardProvenance {
        status: CardVerificationStatus::Draft,
        ruling: RulingRef { source, note },
    }
}

/// Pinned 2026 World Championships Masters Finals decklists (raw text).
pub const WORLDS_2026_HEDRICK_DRAGAPULT_DECKLIST: &str =
    include_str!("../decks/worlds-2026-finals-01-andrew-hedrick-dragapult.txt");
pub const WORLDS_2026_CASSIRAGA_ALAKAZAM_DECKLIST: &str =
    include_str!("../decks/worlds-2026-finals-02-diego-cassiraga-alakazam.txt");

/// Complete 42-card unique registry covering both 2026 Worlds Finals decklists
/// (Limitless lists #28752 and #28753), tagged with reusable `EffectCategory`
/// building blocks and `ruling_ref` provenance.
pub const V01_WORLDS_2026_CARDS: &[StandardCardEntry] = &[
    // --- Shared & Hedrick (Dragapult ex) Pokemon ---
    StandardCardEntry {
        canonical_name: "Dreepy",
        canonical_set: "TWM",
        canonical_number: "128",
        supertype: CardSupertype::Creature,
        stage: Some(CreatureStage::Basic),
        trainer_kind: None,
        energy_kind: None,
        element: Some(ElementType::Dragon),
        hp: 70,
        prize_value: 1,
        trait_mask: 0,
        has_rule_box: false,
        is_ace_spec: false,
        is_tera: false,
        categories: &[EffectCategory::ActiveAttackDamage],
        provenance: card_ref(
            "limitless:TWM/128; official-rulebook-2026-02",
            "Basic Dragon Pokemon; two vanilla attacks",
        ),
    },
    StandardCardEntry {
        canonical_name: "Drakloak",
        canonical_set: "TWM",
        canonical_number: "129",
        supertype: CardSupertype::Creature,
        stage: Some(CreatureStage::Stage1),
        trainer_kind: None,
        energy_kind: None,
        element: Some(ElementType::Dragon),
        hp: 90,
        prize_value: 1,
        trait_mask: 0,
        has_rule_box: false,
        is_ace_spec: false,
        is_tera: false,
        categories: &[
            EffectCategory::TopDeckSplit,
            EffectCategory::ActiveAttackDamage,
        ],
        provenance: card_ref(
            "limitless:TWM/129; official-rulebook-2026-02",
            "Once-per-turn top-2 peek: 1 to hand, 1 to bottom of deck",
        ),
    },
    StandardCardEntry {
        canonical_name: "Dragapult ex",
        canonical_set: "TWM",
        canonical_number: "130",
        supertype: CardSupertype::Creature,
        stage: Some(CreatureStage::Stage2),
        trainer_kind: None,
        energy_kind: None,
        element: Some(ElementType::Dragon),
        hp: 320,
        prize_value: 2,
        trait_mask: traits::TRAIT_TERA,
        has_rule_box: true,
        is_ace_spec: false,
        is_tera: true,
        categories: &[
            EffectCategory::PreventBenchAttackDamage,
            EffectCategory::ActiveAttackDamage,
            EffectCategory::PlaceDamageCounters,
        ],
        provenance: card_ref(
            "limitless:TWM/130; official-rulebook-2026-02",
            "Tera bench attack-damage prevention + 200 active + 6 bench counters",
        ),
    },
    StandardCardEntry {
        canonical_name: "Munkidori",
        canonical_set: "TWM",
        canonical_number: "95",
        supertype: CardSupertype::Creature,
        stage: Some(CreatureStage::Basic),
        trainer_kind: None,
        energy_kind: None,
        element: Some(ElementType::Psychic),
        hp: 110,
        prize_value: 1,
        trait_mask: 0,
        has_rule_box: false,
        is_ace_spec: false,
        is_tera: false,
        categories: &[
            EffectCategory::MoveDamageCounters,
            EffectCategory::ActiveAttackDamage,
            EffectCategory::ApplySpecialCondition,
        ],
        provenance: card_ref(
            "limitless:TWM/95; official-rulebook-2026-02",
            "Darkness-gated once-per-turn move up to 3 counters + Confused attack",
        ),
    },
    StandardCardEntry {
        canonical_name: "Budew",
        canonical_set: "ASC",
        canonical_number: "16",
        supertype: CardSupertype::Creature,
        stage: Some(CreatureStage::Basic),
        trainer_kind: None,
        energy_kind: None,
        element: Some(ElementType::Grass),
        hp: 30,
        prize_value: 1,
        trait_mask: 0,
        has_rule_box: false,
        is_ace_spec: false,
        is_tera: false,
        categories: &[
            EffectCategory::ActiveAttackDamage,
            EffectCategory::PlayRestrictionLock,
        ],
        provenance: card_ref(
            "limitless:ASC/16; official-rulebook-2026-02",
            "Zero-energy attack applying next-turn opponent Item lock",
        ),
    },
    StandardCardEntry {
        canonical_name: "Dunsparce",
        canonical_set: "JTG",
        canonical_number: "120",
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
        categories: &[
            EffectCategory::SwitchActive,
            EffectCategory::ActiveAttackDamage,
        ],
        provenance: card_ref(
            "limitless:JTG/120; official-rulebook-2026-02",
            "Self-switch attack and vanilla attack",
        ),
    },
    StandardCardEntry {
        canonical_name: "Dudunsparce",
        canonical_set: "TEF",
        canonical_number: "129",
        supertype: CardSupertype::Creature,
        stage: Some(CreatureStage::Stage1),
        trainer_kind: None,
        energy_kind: None,
        element: Some(ElementType::Colorless),
        hp: 140,
        prize_value: 1,
        trait_mask: 0,
        has_rule_box: false,
        is_ace_spec: false,
        is_tera: false,
        categories: &[
            EffectCategory::DrawCards,
            EffectCategory::SelfBounceOrShuffle,
            EffectCategory::ActiveAttackDamage,
        ],
        provenance: card_ref(
            "limitless:TEF/129; official-rulebook-2026-02",
            "Draw 3 then shuffle self + attached into deck (incarnation reset)",
        ),
    },
    StandardCardEntry {
        canonical_name: "Meowth ex",
        canonical_set: "POR",
        canonical_number: "62",
        supertype: CardSupertype::Creature,
        stage: Some(CreatureStage::Basic),
        trainer_kind: None,
        energy_kind: None,
        element: Some(ElementType::Colorless),
        hp: 170,
        prize_value: 2,
        trait_mask: 0,
        has_rule_box: true,
        is_ace_spec: false,
        is_tera: false,
        categories: &[
            EffectCategory::ReactiveTrigger,
            EffectCategory::DeckSearchAndShuffle,
            EffectCategory::ActiveAttackDamage,
            EffectCategory::SelfBounceOrShuffle,
        ],
        provenance: card_ref(
            "limitless:POR/62; official-rulebook-2026-02",
            "On-bench named-group-limited Supporter search + self-bounce attack",
        ),
    },
    StandardCardEntry {
        canonical_name: "Fezandipiti ex",
        canonical_set: "ASC",
        canonical_number: "142",
        supertype: CardSupertype::Creature,
        stage: Some(CreatureStage::Basic),
        trainer_kind: None,
        energy_kind: None,
        element: Some(ElementType::Darkness),
        hp: 210,
        prize_value: 2,
        trait_mask: 0,
        has_rule_box: true,
        is_ace_spec: false,
        is_tera: false,
        categories: &[EffectCategory::DrawCards, EffectCategory::BenchSnipeDamage],
        provenance: card_ref(
            "limitless:ASC/142; official-rulebook-2026-02",
            "Last-turn-KO gated named-group draw 3 + 100 snipe to any opp slot",
        ),
    },
    // --- Cassiraga (Alakazam / Dudunsparce) Pokemon ---
    StandardCardEntry {
        canonical_name: "Abra",
        canonical_set: "MEG",
        canonical_number: "54",
        supertype: CardSupertype::Creature,
        stage: Some(CreatureStage::Basic),
        trainer_kind: None,
        energy_kind: None,
        element: Some(ElementType::Psychic),
        hp: 50,
        prize_value: 1,
        trait_mask: 0,
        has_rule_box: false,
        is_ace_spec: false,
        is_tera: false,
        categories: &[
            EffectCategory::ActiveAttackDamage,
            EffectCategory::SwitchActive,
        ],
        provenance: card_ref(
            "limitless:MEG/54; official-rulebook-2026-02",
            "10 active damage plus mandatory switch with own bench if available",
        ),
    },
    StandardCardEntry {
        canonical_name: "Kadabra",
        canonical_set: "MEG",
        canonical_number: "55",
        supertype: CardSupertype::Creature,
        stage: Some(CreatureStage::Stage1),
        trainer_kind: None,
        energy_kind: None,
        element: Some(ElementType::Psychic),
        hp: 80,
        prize_value: 1,
        trait_mask: 0,
        has_rule_box: false,
        is_ace_spec: false,
        is_tera: false,
        categories: &[
            EffectCategory::ReactiveTrigger,
            EffectCategory::DrawCards,
            EffectCategory::ActiveAttackDamage,
        ],
        provenance: card_ref(
            "limitless:MEG/55; official-rulebook-2026-02",
            "On-evolve-from-hand optional draw 2 + 30 damage",
        ),
    },
    StandardCardEntry {
        canonical_name: "Alakazam",
        canonical_set: "MEG",
        canonical_number: "56",
        supertype: CardSupertype::Creature,
        stage: Some(CreatureStage::Stage2),
        trainer_kind: None,
        energy_kind: None,
        element: Some(ElementType::Psychic),
        hp: 140,
        prize_value: 1,
        trait_mask: 0,
        has_rule_box: false,
        is_ace_spec: false,
        is_tera: false,
        categories: &[
            EffectCategory::ReactiveTrigger,
            EffectCategory::DrawCards,
            EffectCategory::PlaceDamageCounters,
        ],
        provenance: card_ref(
            "limitless:MEG/56; official-rulebook-2026-02",
            "On-evolve-from-hand draw 3 (triggers on Rare Candy) + 2 counters/hand card",
        ),
    },
    StandardCardEntry {
        canonical_name: "Genesect",
        canonical_set: "SFA",
        canonical_number: "40",
        supertype: CardSupertype::Creature,
        stage: Some(CreatureStage::Basic),
        trainer_kind: None,
        energy_kind: None,
        element: Some(ElementType::Metal),
        hp: 110,
        prize_value: 1,
        trait_mask: 0,
        has_rule_box: false,
        is_ace_spec: false,
        is_tera: false,
        categories: &[
            EffectCategory::PlayRestrictionLock,
            EffectCategory::ActiveAttackDamage,
        ],
        provenance: card_ref(
            "limitless:SFA/40; official-rulebook-2026-02",
            "Continuous ACE SPEC hand-play lock while Tool attached",
        ),
    },
    StandardCardEntry {
        canonical_name: "Dedenne",
        canonical_set: "SSP",
        canonical_number: "87",
        supertype: CardSupertype::Creature,
        stage: Some(CreatureStage::Basic),
        trainer_kind: None,
        energy_kind: None,
        element: Some(ElementType::Psychic),
        hp: 70,
        prize_value: 1,
        trait_mask: 0,
        has_rule_box: false,
        is_ace_spec: false,
        is_tera: false,
        categories: &[
            EffectCategory::DiscardRecovery,
            EffectCategory::ActiveAttackDamage,
        ],
        provenance: card_ref(
            "limitless:SSP/87; official-rulebook-2026-02",
            "Attack recovering 1 Trainer from discard to hand + vanilla attack",
        ),
    },
    StandardCardEntry {
        canonical_name: "Shaymin",
        canonical_set: "DRI",
        canonical_number: "10",
        supertype: CardSupertype::Creature,
        stage: Some(CreatureStage::Basic),
        trainer_kind: None,
        energy_kind: None,
        element: Some(ElementType::Grass),
        hp: 80,
        prize_value: 1,
        trait_mask: 0,
        has_rule_box: false,
        is_ace_spec: false,
        is_tera: false,
        categories: &[
            EffectCategory::PreventBenchAttackDamage,
            EffectCategory::ActiveAttackDamage,
        ],
        provenance: card_ref(
            "limitless:DRI/10; official-rulebook-2026-02",
            "Prevents opp attack damage to non-Rule-Box bench (does not stop counters)",
        ),
    },
    // --- Trainers (Supporters, Items, Tools, Stadiums) ---
    StandardCardEntry {
        canonical_name: "Lillie's Determination",
        canonical_set: "MEG",
        canonical_number: "119",
        supertype: CardSupertype::Trainer,
        stage: None,
        trainer_kind: Some(TrainerKind::Supporter),
        energy_kind: None,
        element: None,
        hp: 0,
        prize_value: 1,
        trait_mask: 0,
        has_rule_box: false,
        is_ace_spec: false,
        is_tera: false,
        categories: &[EffectCategory::HandShuffleDraw],
        provenance: card_ref(
            "limitless:MEG/119; official-rulebook-2026-02",
            "Shuffle hand into deck; draw 6 (or 8 if exactly 6 prizes remain)",
        ),
    },
    StandardCardEntry {
        canonical_name: "Boss's Orders",
        canonical_set: "MEG",
        canonical_number: "114",
        supertype: CardSupertype::Trainer,
        stage: None,
        trainer_kind: Some(TrainerKind::Supporter),
        energy_kind: None,
        element: None,
        hp: 0,
        prize_value: 1,
        trait_mask: 0,
        has_rule_box: false,
        is_ace_spec: false,
        is_tera: false,
        categories: &[EffectCategory::SwitchActive],
        provenance: card_ref(
            "limitless:MEG/114; official-rulebook-2026-02",
            "Caster chooses 1 opponent Benched Pokemon to switch with Active",
        ),
    },
    StandardCardEntry {
        canonical_name: "Crispin",
        canonical_set: "SCR",
        canonical_number: "133",
        supertype: CardSupertype::Trainer,
        stage: None,
        trainer_kind: Some(TrainerKind::Supporter),
        energy_kind: None,
        element: None,
        hp: 0,
        prize_value: 1,
        trait_mask: 0,
        has_rule_box: false,
        is_ace_spec: false,
        is_tera: false,
        categories: &[EffectCategory::DeckSearchAndShuffle],
        provenance: card_ref(
            "limitless:SCR/133; official-rulebook-2026-02",
            "Search up to 2 different-type Basic Energy: 1 to hand, 1 attach",
        ),
    },
    StandardCardEntry {
        canonical_name: "Rosa's Encouragement",
        canonical_set: "POR",
        canonical_number: "84",
        supertype: CardSupertype::Trainer,
        stage: None,
        trainer_kind: Some(TrainerKind::Supporter),
        energy_kind: None,
        element: None,
        hp: 0,
        prize_value: 1,
        trait_mask: 0,
        has_rule_box: false,
        is_ace_spec: false,
        is_tera: false,
        categories: &[EffectCategory::DiscardRecovery],
        provenance: card_ref(
            "limitless:POR/84; official-rulebook-2026-02",
            "Playable only if more prizes than opp; attach up to 2 Basic Energy from discard to 1 Stage 2",
        ),
    },
    StandardCardEntry {
        canonical_name: "Dawn",
        canonical_set: "PFL",
        canonical_number: "87",
        supertype: CardSupertype::Trainer,
        stage: None,
        trainer_kind: Some(TrainerKind::Supporter),
        energy_kind: None,
        element: None,
        hp: 0,
        prize_value: 1,
        trait_mask: 0,
        has_rule_box: false,
        is_ace_spec: false,
        is_tera: false,
        categories: &[EffectCategory::DeckSearchAndShuffle],
        provenance: card_ref(
            "limitless:PFL/87; official-rulebook-2026-02",
            "Search deck for up to 1 Basic, 1 Stage 1, and 1 Stage 2 Pokemon to hand",
        ),
    },
    StandardCardEntry {
        canonical_name: "Hilda",
        canonical_set: "WHT",
        canonical_number: "84",
        supertype: CardSupertype::Trainer,
        stage: None,
        trainer_kind: Some(TrainerKind::Supporter),
        energy_kind: None,
        element: None,
        hp: 0,
        prize_value: 1,
        trait_mask: 0,
        has_rule_box: false,
        is_ace_spec: false,
        is_tera: false,
        categories: &[EffectCategory::DeckSearchAndShuffle],
        provenance: card_ref(
            "limitless:WHT/84; official-rulebook-2026-02",
            "Search deck for 1 Evolution Pokemon and 1 Energy card to hand",
        ),
    },
    StandardCardEntry {
        canonical_name: "Lana's Aid",
        canonical_set: "TWM",
        canonical_number: "155",
        supertype: CardSupertype::Trainer,
        stage: None,
        trainer_kind: Some(TrainerKind::Supporter),
        energy_kind: None,
        element: None,
        hp: 0,
        prize_value: 1,
        trait_mask: 0,
        has_rule_box: false,
        is_ace_spec: false,
        is_tera: false,
        categories: &[EffectCategory::DiscardRecovery],
        provenance: card_ref(
            "limitless:TWM/155; official-rulebook-2026-02",
            "Recover up to 3 non-Rule-Box Pokemon and/or Basic Energy from discard to hand",
        ),
    },
    StandardCardEntry {
        canonical_name: "Eri",
        canonical_set: "TEF",
        canonical_number: "146",
        supertype: CardSupertype::Trainer,
        stage: None,
        trainer_kind: Some(TrainerKind::Supporter),
        energy_kind: None,
        element: None,
        hp: 0,
        prize_value: 1,
        trait_mask: 0,
        has_rule_box: false,
        is_ace_spec: false,
        is_tera: false,
        categories: &[EffectCategory::OpponentHandRevealDiscard],
        provenance: card_ref(
            "limitless:TEF/146; official-rulebook-2026-02",
            "Opponent reveals hand; caster discards up to 2 Item cards found",
        ),
    },
    StandardCardEntry {
        canonical_name: "Poké Pad",
        canonical_set: "POR",
        canonical_number: "81",
        supertype: CardSupertype::Trainer,
        stage: None,
        trainer_kind: Some(TrainerKind::Item),
        energy_kind: None,
        element: None,
        hp: 0,
        prize_value: 1,
        trait_mask: 0,
        has_rule_box: false,
        is_ace_spec: false,
        is_tera: false,
        categories: &[EffectCategory::DeckSearchAndShuffle],
        provenance: card_ref(
            "limitless:POR/81; official-rulebook-2026-02",
            "Search deck for 1 non-Rule-Box Pokemon to hand and shuffle",
        ),
    },
    StandardCardEntry {
        canonical_name: "Crushing Hammer",
        canonical_set: "POR",
        canonical_number: "71",
        supertype: CardSupertype::Trainer,
        stage: None,
        trainer_kind: Some(TrainerKind::Item),
        energy_kind: None,
        element: None,
        hp: 0,
        prize_value: 1,
        trait_mask: 0,
        has_rule_box: false,
        is_ace_spec: false,
        is_tera: false,
        categories: &[
            EffectCategory::CoinFlipChance,
            EffectCategory::EnergyRemoval,
        ],
        provenance: card_ref(
            "limitless:POR/71; official-rulebook-2026-02",
            "Flip coin; on heads discard 1 Energy from 1 opponent Pokemon",
        ),
    },
    StandardCardEntry {
        canonical_name: "Buddy-Buddy Poffin",
        canonical_set: "TEF",
        canonical_number: "144",
        supertype: CardSupertype::Trainer,
        stage: None,
        trainer_kind: Some(TrainerKind::Item),
        energy_kind: None,
        element: None,
        hp: 0,
        prize_value: 1,
        trait_mask: 0,
        has_rule_box: false,
        is_ace_spec: false,
        is_tera: false,
        categories: &[EffectCategory::DeckSearchAndShuffle],
        provenance: card_ref(
            "limitless:TEF/144; official-rulebook-2026-02",
            "Search deck for up to 2 Basic Pokemon with <=70 HP onto Bench; triggers Risky Ruins",
        ),
    },
    StandardCardEntry {
        canonical_name: "Night Stretcher",
        canonical_set: "ASC",
        canonical_number: "196",
        supertype: CardSupertype::Trainer,
        stage: None,
        trainer_kind: Some(TrainerKind::Item),
        energy_kind: None,
        element: None,
        hp: 0,
        prize_value: 1,
        trait_mask: 0,
        has_rule_box: false,
        is_ace_spec: false,
        is_tera: false,
        categories: &[EffectCategory::DiscardRecovery],
        provenance: card_ref(
            "limitless:ASC/196; official-rulebook-2026-02",
            "Recover 1 Pokemon or Basic Energy from discard to hand",
        ),
    },
    StandardCardEntry {
        canonical_name: "Ultra Ball",
        canonical_set: "MEG",
        canonical_number: "131",
        supertype: CardSupertype::Trainer,
        stage: None,
        trainer_kind: Some(TrainerKind::Item),
        energy_kind: None,
        element: None,
        hp: 0,
        prize_value: 1,
        trait_mask: 0,
        has_rule_box: false,
        is_ace_spec: false,
        is_tera: false,
        categories: &[EffectCategory::DeckSearchAndShuffle],
        provenance: card_ref(
            "limitless:MEG/131; official-rulebook-2026-02",
            "Requires discarding 2 other hand cards; search deck for any 1 Pokemon",
        ),
    },
    StandardCardEntry {
        canonical_name: "Unfair Stamp",
        canonical_set: "TWM",
        canonical_number: "165",
        supertype: CardSupertype::Trainer,
        stage: None,
        trainer_kind: Some(TrainerKind::Item),
        energy_kind: None,
        element: None,
        hp: 0,
        prize_value: 1,
        trait_mask: 0,
        has_rule_box: false,
        is_ace_spec: true,
        is_tera: false,
        categories: &[EffectCategory::HandShuffleDraw],
        provenance: card_ref(
            "limitless:TWM/165; official-rulebook-2026-02",
            "ACE SPEC; gated on opp KO last turn; both shuffle hand, draw 5 / 2",
        ),
    },
    StandardCardEntry {
        canonical_name: "Special Red Card",
        canonical_set: "CRI",
        canonical_number: "82",
        supertype: CardSupertype::Trainer,
        stage: None,
        trainer_kind: Some(TrainerKind::Item),
        energy_kind: None,
        element: None,
        hp: 0,
        prize_value: 1,
        trait_mask: 0,
        has_rule_box: false,
        is_ace_spec: false,
        is_tera: false,
        categories: &[EffectCategory::HandShuffleDraw],
        provenance: card_ref(
            "limitless:CRI/82; official-rulebook-2026-02",
            "Non-ACE-SPEC Item; gated on opp <=3 prizes; opp shuffles hand to deck bottom, if >=1 draws 3",
        ),
    },
    StandardCardEntry {
        canonical_name: "Rare Candy",
        canonical_set: "MEG",
        canonical_number: "125",
        supertype: CardSupertype::Trainer,
        stage: None,
        trainer_kind: Some(TrainerKind::Item),
        energy_kind: None,
        element: None,
        hp: 0,
        prize_value: 1,
        trait_mask: 0,
        has_rule_box: false,
        is_ace_spec: false,
        is_tera: false,
        categories: &[EffectCategory::EvolutionSkip],
        provenance: card_ref(
            "limitless:MEG/125; official-rulebook-2026-02",
            "Evolve Basic directly to Stage 2 (not turn 1, not played this turn); triggers on-evolve",
        ),
    },
    StandardCardEntry {
        canonical_name: "Enhanced Hammer",
        canonical_set: "TWM",
        canonical_number: "148",
        supertype: CardSupertype::Trainer,
        stage: None,
        trainer_kind: Some(TrainerKind::Item),
        energy_kind: None,
        element: None,
        hp: 0,
        prize_value: 1,
        trait_mask: 0,
        has_rule_box: false,
        is_ace_spec: false,
        is_tera: false,
        categories: &[EffectCategory::EnergyRemoval],
        provenance: card_ref(
            "limitless:TWM/148; official-rulebook-2026-02",
            "Discard 1 Special Energy attached to 1 opponent Pokemon",
        ),
    },
    StandardCardEntry {
        canonical_name: "Sacred Ash",
        canonical_set: "DRI",
        canonical_number: "168",
        supertype: CardSupertype::Trainer,
        stage: None,
        trainer_kind: Some(TrainerKind::Item),
        energy_kind: None,
        element: None,
        hp: 0,
        prize_value: 1,
        trait_mask: 0,
        has_rule_box: false,
        is_ace_spec: false,
        is_tera: false,
        categories: &[EffectCategory::DiscardRecovery],
        provenance: card_ref(
            "limitless:DRI/168; official-errata-2026-01",
            "Shuffle 1 to 5 Pokemon of the player's choice from discard pile into deck (2026-01 erratum)",
        ),
    },
    StandardCardEntry {
        canonical_name: "Air Balloon",
        canonical_set: "ASC",
        canonical_number: "181",
        supertype: CardSupertype::Trainer,
        stage: None,
        trainer_kind: Some(TrainerKind::Tool),
        energy_kind: None,
        element: None,
        hp: 0,
        prize_value: 1,
        trait_mask: 0,
        has_rule_box: false,
        is_ace_spec: false,
        is_tera: false,
        categories: &[EffectCategory::ContinuousStatModifier],
        provenance: card_ref(
            "limitless:ASC/181; official-rulebook-2026-02",
            "Tool reducing attached Pokemon Retreat Cost by 2",
        ),
    },
    StandardCardEntry {
        canonical_name: "Lucky Helmet",
        canonical_set: "TWM",
        canonical_number: "158",
        supertype: CardSupertype::Trainer,
        stage: None,
        trainer_kind: Some(TrainerKind::Tool),
        energy_kind: None,
        element: None,
        hp: 0,
        prize_value: 1,
        trait_mask: 0,
        has_rule_box: false,
        is_ace_spec: false,
        is_tera: false,
        categories: &[EffectCategory::ReactiveTrigger, EffectCategory::DrawCards],
        provenance: card_ref(
            "limitless:TWM/158; official-rulebook-2026-02",
            "Tool: when Active host is damaged by opp attack (even if KO'd), draw 2",
        ),
    },
    StandardCardEntry {
        canonical_name: "Risky Ruins",
        canonical_set: "MEG",
        canonical_number: "127",
        supertype: CardSupertype::Trainer,
        stage: None,
        trainer_kind: Some(TrainerKind::Stadium),
        energy_kind: None,
        element: None,
        hp: 0,
        prize_value: 1,
        trait_mask: 0,
        has_rule_box: false,
        is_ace_spec: false,
        is_tera: false,
        categories: &[
            EffectCategory::ReactiveTrigger,
            EffectCategory::PlaceDamageCounters,
        ],
        provenance: card_ref(
            "limitless:MEG/127; official-rulebook-2026-02",
            "Stadium: placing Basic non-Darkness Pokemon onto bench during turn puts 2 counters on it",
        ),
    },
    StandardCardEntry {
        canonical_name: "Battle Cage",
        canonical_set: "PFL",
        canonical_number: "85",
        supertype: CardSupertype::Trainer,
        stage: None,
        trainer_kind: Some(TrainerKind::Stadium),
        energy_kind: None,
        element: None,
        hp: 0,
        prize_value: 1,
        trait_mask: 0,
        has_rule_box: false,
        is_ace_spec: false,
        is_tera: false,
        categories: &[EffectCategory::PreventBenchCounters],
        provenance: card_ref(
            "limitless:PFL/85; official-rulebook-2026-02",
            "Stadium: prevents opp attack/ability damage counters on either bench",
        ),
    },
    // --- Energy ---
    StandardCardEntry {
        canonical_name: "Fire Energy",
        canonical_set: "MEE",
        canonical_number: "10",
        supertype: CardSupertype::Energy,
        stage: None,
        trainer_kind: None,
        energy_kind: Some(EnergyKind::Basic),
        element: Some(ElementType::Fire),
        hp: 0,
        prize_value: 1,
        trait_mask: 0,
        has_rule_box: false,
        is_ace_spec: false,
        is_tera: false,
        categories: &[],
        provenance: card_ref(
            "limitless:MEE/10; official-rulebook-2026-02",
            "Basic Fire Energy",
        ),
    },
    StandardCardEntry {
        canonical_name: "Darkness Energy",
        canonical_set: "MEE",
        canonical_number: "15",
        supertype: CardSupertype::Energy,
        stage: None,
        trainer_kind: None,
        energy_kind: Some(EnergyKind::Basic),
        element: Some(ElementType::Darkness),
        hp: 0,
        prize_value: 1,
        trait_mask: 0,
        has_rule_box: false,
        is_ace_spec: false,
        is_tera: false,
        categories: &[],
        provenance: card_ref(
            "limitless:MEE/15; official-rulebook-2026-02",
            "Basic Darkness Energy",
        ),
    },
    StandardCardEntry {
        canonical_name: "Psychic Energy",
        canonical_set: "MEE",
        canonical_number: "13",
        supertype: CardSupertype::Energy,
        stage: None,
        trainer_kind: None,
        energy_kind: Some(EnergyKind::Basic),
        element: Some(ElementType::Psychic),
        hp: 0,
        prize_value: 1,
        trait_mask: 0,
        has_rule_box: false,
        is_ace_spec: false,
        is_tera: false,
        categories: &[],
        provenance: card_ref(
            "limitless:MEE/13; official-rulebook-2026-02",
            "Basic Psychic Energy",
        ),
    },
    StandardCardEntry {
        canonical_name: "Telepathic Psychic Energy",
        canonical_set: "POR",
        canonical_number: "88",
        supertype: CardSupertype::Energy,
        stage: None,
        trainer_kind: None,
        energy_kind: Some(EnergyKind::Special),
        element: Some(ElementType::Psychic),
        hp: 0,
        prize_value: 1,
        trait_mask: 0,
        has_rule_box: false,
        is_ace_spec: false,
        is_tera: false,
        categories: &[
            EffectCategory::SpecialEnergyAttachTrigger,
            EffectCategory::DeckSearchAndShuffle,
        ],
        provenance: card_ref(
            "limitless:POR/88; official-rulebook-2026-02",
            "Provides [P]; on attach from hand to [P] Pokemon, bench up to 2 Basic [P] from deck",
        ),
    },
    StandardCardEntry {
        canonical_name: "Enriching Energy",
        canonical_set: "SSP",
        canonical_number: "191",
        supertype: CardSupertype::Energy,
        stage: None,
        trainer_kind: None,
        energy_kind: Some(EnergyKind::Special),
        element: Some(ElementType::Colorless),
        hp: 0,
        prize_value: 1,
        trait_mask: 0,
        has_rule_box: false,
        is_ace_spec: true,
        is_tera: false,
        categories: &[
            EffectCategory::SpecialEnergyAttachTrigger,
            EffectCategory::DrawCards,
        ],
        provenance: card_ref(
            "limitless:SSP/191; official-rulebook-2026-02",
            "ACE SPEC Special Energy; provides [C]; on attach from hand draw 4",
        ),
    },
];

/// Functional reprint of a specific canonical printing.
pub struct PrintingAlias {
    pub set: &'static str,
    pub number: &'static str,
    pub canonical_set: &'static str,
    pub canonical_number: &'static str,
}

struct CardShard {
    entries: &'static [StandardCardEntry],
    aliases: &'static [PrintingAlias],
    author_card:
        fn(&StandardCardEntry) -> Option<Result<author::CardDraft, prizeline_dsl::BuildError>>,
}

const SHARDS: &[CardShard] = &[
    CardShard {
        entries: V01_WORLDS_2026_CARDS,
        aliases: &[],
        author_card: worlds_2026::author_card,
    },
    CardShard {
        entries: tier1a_dragapult_alakazam::ENTRIES,
        aliases: tier1a_dragapult_alakazam::PRINTING_ALIASES,
        author_card: tier1a_dragapult_alakazam::author_card,
    },
    CardShard {
        entries: tier1b_fighting_rock_mega::ENTRIES,
        aliases: tier1b_fighting_rock_mega::PRINTING_ALIASES,
        author_card: tier1b_fighting_rock_mega::author_card,
    },
    CardShard {
        entries: tier1b_grass_tera_box::ENTRIES,
        aliases: tier1b_grass_tera_box::PRINTING_ALIASES,
        author_card: tier1b_grass_tera_box::author_card,
    },
    CardShard {
        entries: tier1b_dark_psychic_techs::ENTRIES,
        aliases: tier1b_dark_psychic_techs::PRINTING_ALIASES,
        author_card: tier1b_dark_psychic_techs::author_card,
    },
    CardShard {
        entries: tier2a_dusknoir_psychic_techs::ENTRIES,
        aliases: tier2a_dusknoir_psychic_techs::PRINTING_ALIASES,
        author_card: tier2a_dusknoir_psychic_techs::author_card,
    },
    CardShard {
        entries: tier2b_talonflame_rayquaza_fighting::ENTRIES,
        aliases: tier2b_talonflame_rayquaza_fighting::PRINTING_ALIASES,
        author_card: tier2b_talonflame_rayquaza_fighting::author_card,
    },
    CardShard {
        entries: tier2c_basic_box_dhelmise::ENTRIES,
        aliases: tier2c_basic_box_dhelmise::PRINTING_ALIASES,
        author_card: tier2c_basic_box_dhelmise::author_card,
    },
    CardShard {
        entries: tier2d_zoroark_sharpedo_dark::ENTRIES,
        aliases: tier2d_zoroark_sharpedo_dark::PRINTING_ALIASES,
        author_card: tier2d_zoroark_sharpedo_dark::author_card,
    },
    CardShard {
        entries: tier3a_rayquaza_zoroark_dark::ENTRIES,
        aliases: tier3a_rayquaza_zoroark_dark::PRINTING_ALIASES,
        author_card: tier3a_rayquaza_zoroark_dark::author_card,
    },
    CardShard {
        entries: tier3b_basic_box_bolt::ENTRIES,
        aliases: tier3b_basic_box_bolt::PRINTING_ALIASES,
        author_card: tier3b_basic_box_bolt::author_card,
    },
    CardShard {
        entries: tier3c_meganium_hydrapple_grass::ENTRIES,
        aliases: tier3c_meganium_hydrapple_grass::PRINTING_ALIASES,
        author_card: tier3c_meganium_hydrapple_grass::author_card,
    },
    CardShard {
        entries: tier3d_excadrill_metal_techs::ENTRIES,
        aliases: tier3d_excadrill_metal_techs::PRINTING_ALIASES,
        author_card: tier3d_excadrill_metal_techs::author_card,
    },
    CardShard {
        entries: tier3e_crustle_water_festival::ENTRIES,
        aliases: tier3e_crustle_water_festival::PRINTING_ALIASES,
        author_card: tier3e_crustle_water_festival::author_card,
    },
    CardShard {
        entries: tier3f_beedrill_grimmsnarl_support::ENTRIES,
        aliases: tier3f_beedrill_grimmsnarl_support::PRINTING_ALIASES,
        author_card: tier3f_beedrill_grimmsnarl_support::author_card,
    },
    CardShard {
        entries: tier3g_charizard_ceruledge_yanmega::ENTRIES,
        aliases: tier3g_charizard_ceruledge_yanmega::PRINTING_ALIASES,
        author_card: tier3g_charizard_ceruledge_yanmega::author_card,
    },
    CardShard {
        entries: tier3h_ethan_cynthia_core::ENTRIES,
        aliases: tier3h_ethan_cynthia_core::PRINTING_ALIASES,
        author_card: tier3h_ethan_cynthia_core::author_card,
    },
    CardShard {
        entries: tier3i_rocket_core::ENTRIES,
        aliases: tier3i_rocket_core::PRINTING_ALIASES,
        author_card: tier3i_rocket_core::author_card,
    },
    CardShard {
        entries: tier3j_trainers_and_techs::ENTRIES,
        aliases: tier3j_trainers_and_techs::PRINTING_ALIASES,
        author_card: tier3j_trainers_and_techs::author_card,
    },
    CardShard {
        entries: tier3k_hop_iono_lightning::ENTRIES,
        aliases: tier3k_hop_iono_lightning::PRINTING_ALIASES,
        author_card: tier3k_hop_iono_lightning::author_card,
    },
    CardShard {
        entries: tier3l_mega_and_misc_techs::ENTRIES,
        aliases: tier3l_mega_and_misc_techs::PRINTING_ALIASES,
        author_card: tier3l_mega_and_misc_techs::author_card,
    },
    CardShard {
        entries: tier4a_rocket_and_festival_m7b::ENTRIES,
        aliases: tier4a_rocket_and_festival_m7b::PRINTING_ALIASES,
        author_card: tier4a_rocket_and_festival_m7b::author_card,
    },
    CardShard {
        entries: tier4b_special_energy_and_checkup_m7b::ENTRIES,
        aliases: tier4b_special_energy_and_checkup_m7b::PRINTING_ALIASES,
        author_card: tier4b_special_energy_and_checkup_m7b::author_card,
    },
    CardShard {
        entries: tier4c_arboliva_okidogi_lopunny_gengar::ENTRIES,
        aliases: tier4c_arboliva_okidogi_lopunny_gengar::PRINTING_ALIASES,
        author_card: tier4c_arboliva_okidogi_lopunny_gengar::author_card,
    },
    CardShard {
        entries: tier4d_chandelure_noctowl_eevee_trainers::ENTRIES,
        aliases: tier4d_chandelure_noctowl_eevee_trainers::PRINTING_ALIASES,
        author_card: tier4d_chandelure_noctowl_eevee_trainers::author_card,
    },
    CardShard {
        entries: tier4e_bellibolt_dragonite_hydreigon_abomasnow::ENTRIES,
        aliases: tier4e_bellibolt_dragonite_hydreigon_abomasnow::PRINTING_ALIASES,
        author_card: tier4e_bellibolt_dragonite_hydreigon_abomasnow::author_card,
    },
    CardShard {
        entries: tier4f_archaludon_mamoswine_doublade_cinccino::ENTRIES,
        aliases: tier4f_archaludon_mamoswine_doublade_cinccino::PRINTING_ALIASES,
        author_card: tier4f_archaludon_mamoswine_doublade_cinccino::author_card,
    },
    CardShard {
        entries: tier4g_decidueye_palafin_eelektross_sinistcha::ENTRIES,
        aliases: tier4g_decidueye_palafin_eelektross_sinistcha::PRINTING_ALIASES,
        author_card: tier4g_decidueye_palafin_eelektross_sinistcha::author_card,
    },
    CardShard {
        entries: tier4h_azumarill_slaking_slowking::ENTRIES,
        aliases: tier4h_azumarill_slaking_slowking::PRINTING_ALIASES,
        author_card: tier4h_azumarill_slaking_slowking::author_card,
    },
    CardShard {
        entries: tier4i_misc_basics_and_evos::ENTRIES,
        aliases: tier4i_misc_basics_and_evos::PRINTING_ALIASES,
        author_card: tier4i_misc_basics_and_evos::author_card,
    },
    CardShard {
        entries: tier4j_remaining_trainers::ENTRIES,
        aliases: tier4j_remaining_trainers::PRINTING_ALIASES,
        author_card: tier4j_remaining_trainers::author_card,
    },
];

/// The dense definition index follows shard order, starting with the Worlds pool.
pub fn all_standard_cards() -> &'static [StandardCardEntry] {
    static CARDS: std::sync::OnceLock<Vec<StandardCardEntry>> = std::sync::OnceLock::new();
    CARDS.get_or_init(|| {
        SHARDS
            .iter()
            .flat_map(|shard| shard.entries.iter().cloned())
            .collect()
    })
}

pub fn resolve_printing(printing: &PrintingId) -> Option<usize> {
    let cards = all_standard_cards();
    let canonical_index = |set: &str, number: &str| {
        cards.iter().position(|entry| {
            entry.canonical_set.eq_ignore_ascii_case(set)
                && entry.canonical_number.eq_ignore_ascii_case(number)
        })
    };
    let matches = |set: &str, number: &str| {
        set.eq_ignore_ascii_case(&printing.set_code)
            && number.eq_ignore_ascii_case(&printing.collector_number)
    };
    if let Some(idx) = canonical_index(&printing.set_code, &printing.collector_number) {
        return Some(idx);
    }
    if let Some(alias) = SHARDS
        .iter()
        .flat_map(|shard| shard.aliases)
        .find(|a| matches(a.set, a.number))
    {
        return canonical_index(alias.canonical_set, alias.canonical_number);
    }
    let &(_, _, name) = PRINTING_ALIASES
        .iter()
        .find(|&&(set, number, _)| matches(set, number))?;
    V01_WORLDS_2026_CARDS
        .iter()
        .position(|entry| entry.canonical_name == name)
}

pub fn lookup_card(printing: &PrintingId) -> Option<&'static StandardCardEntry> {
    resolve_printing(printing).map(|idx| &all_standard_cards()[idx])
}

/// Every supported printing as `"SET-NUM"` mapped to the `"SET-NUM"` of the canonical
/// printing it resolves to: canonical entries map to themselves, reprint aliases to their
/// target. Resolution goes through `resolve_printing`, so the map agrees with deck import.
pub fn printing_catalog() -> std::collections::BTreeMap<String, String> {
    let keys = all_standard_cards()
        .iter()
        .map(|e| (e.canonical_set, e.canonical_number))
        .chain(SHARDS.iter().flat_map(|s| s.aliases).map(|a| (a.set, a.number)))
        .chain(PRINTING_ALIASES.iter().map(|&(set, number, _)| (set, number)));
    let mut out = std::collections::BTreeMap::new();
    for (set, number) in keys {
        let printing = PrintingId::new(set, number);
        let target = lookup_card(&printing).expect("catalog printing must resolve");
        out.insert(
            format!("{}-{}", printing.set_code, printing.collector_number),
            format!("{}-{}", target.canonical_set, target.canonical_number),
        );
    }
    out
}

/// `printing_catalog` as a JSON object with keys in sorted order.
pub fn printing_catalog_json() -> String {
    fn quoted(s: &str) -> String {
        let mut out = String::with_capacity(s.len() + 2);
        out.push('"');
        for c in s.chars() {
            match c {
                '"' => out.push_str("\\\""),
                '\\' => out.push_str("\\\\"),
                c if c.is_control() => out.push_str(&format!("\\u{:04x}", c as u32)),
                c => out.push(c),
            }
        }
        out.push('"');
        out
    }
    let body: Vec<String> = printing_catalog()
        .iter()
        .map(|(k, v)| format!("  {}: {}", quoted(k), quoted(v)))
        .collect();
    format!("{{\n{}\n}}", body.join(",\n"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn verification_status_distinguishes_draft_and_verified() {
        let p = CardProvenance {
            status: CardVerificationStatus::Draft,
            ruling: RulingRef {
                source: "official-rulebook-2026-02",
                note: "placeholder provenance contract",
            },
        };
        assert_ne!(p.status, CardVerificationStatus::Verified);
    }

    #[test]
    fn pinned_worlds_2026_finals_decklists_parse_and_validate() {
        let hedrick = parse_and_validate_standard_deck(WORLDS_2026_HEDRICK_DRAGAPULT_DECKLIST)
            .expect("Hedrick Dragapult ex decklist must validate");
        assert_eq!(hedrick.total_cards(), 60);
        assert_eq!(hedrick.entries.len(), 24);

        let cassiraga = parse_and_validate_standard_deck(WORLDS_2026_CASSIRAGA_ALAKAZAM_DECKLIST)
            .expect("Cassiraga Alakazam/Dudunsparce decklist must validate");
        assert_eq!(cassiraga.total_cards(), 60);
        assert_eq!(cassiraga.entries.len(), 25);

        // Verify exact union size (42 unique canonical cards across both decks).
        let mut union = HashSet::new();
        for &(idx, _) in hedrick.entries.iter().chain(cassiraga.entries.iter()) {
            union.insert(idx);
        }
        assert_eq!(union.len(), 42);
        assert_eq!(V01_WORLDS_2026_CARDS.len(), 42);
    }

    #[test]
    fn printing_catalog_covers_canonicals_and_aliases_and_agrees_with_lookup() {
        let catalog = printing_catalog();
        for entry in all_standard_cards() {
            let key = format!("{}-{}", entry.canonical_set.to_ascii_uppercase(), entry.canonical_number);
            assert!(catalog.contains_key(&key), "{key}");
        }
        let alias_count = SHARDS.iter().map(|s| s.aliases.len()).sum::<usize>() + PRINTING_ALIASES.len();
        assert!(alias_count > 0);
        for (set, number) in SHARDS
            .iter()
            .flat_map(|s| s.aliases)
            .map(|a| (a.set, a.number))
            .chain(PRINTING_ALIASES.iter().map(|&(set, number, _)| (set, number)))
        {
            assert!(catalog.contains_key(&format!("{}-{number}", set.to_ascii_uppercase())));
        }
        for (key, value) in &catalog {
            let (set, number) = key.split_once('-').expect("SET-NUM key");
            let (cset, cnum) = value.split_once('-').expect("SET-NUM value");
            let entry = lookup_card(&PrintingId::new(set, number)).expect("key resolves");
            assert_eq!((entry.canonical_set, entry.canonical_number), (cset, cnum), "{key}");
            // Canonical targets are fixed points.
            assert_eq!(catalog.get(value), Some(value), "{value}");
        }
        let json = printing_catalog_json();
        assert!(json.starts_with("{\n") && json.ends_with("\n}"));
        assert_eq!(json.matches("\": \"").count(), catalog.len());
    }

    #[test]
    fn ptcgl_energy_and_reprint_aliases_resolve() {
        let sample = "\
Pokémon: 1
4 Dreepy TWM 128

Trainer: 4
4 Boss's Orders PAL 172 PH

Energy: 52
20 Basic {R} Energy SVE 10
20 Basic {D} Energy Energy 15
12 Basic {P} Energy MEE 13
Total Cards: 60
";
        let deck = parse_and_validate_standard_deck(sample).expect("PTCGL alias deck validates");
        assert_eq!(deck.total_cards(), 60);
    }

    #[test]
    fn validator_rejects_two_ace_specs_and_five_of_same_name() {
        let two_ace_specs = "\
4 Dreepy TWM 128
1 Unfair Stamp TWM 165
1 Enriching Energy SSP 191
54 Psychic Energy MEE 13
";
        assert_eq!(
            parse_and_validate_standard_deck(two_ace_specs),
            Err(DecklistError::TooManyAceSpecs { count: 2 })
        );

        let five_copies = "\
4 Dreepy TWM 128
3 Boss's Orders MEG 114
2 Boss's Orders PAL 172
51 Psychic Energy MEE 13
";
        assert_eq!(
            parse_and_validate_standard_deck(five_copies),
            Err(DecklistError::TooManyCopies {
                card_name: "Boss's Orders".to_string(),
                count: 5,
            })
        );
    }

    #[test]
    fn every_registered_card_has_printing_specific_ruling_ref() {
        for card in all_standard_cards() {
            let expected_printing = format!("{}/{}", card.canonical_set, card.canonical_number);
            assert!(
                card.provenance.ruling.source.contains(&expected_printing),
                "card {} missing specific printing citation {}",
                card.canonical_name,
                expected_printing
            );
            assert!(!card.provenance.ruling.note.is_empty());
        }
    }
}
