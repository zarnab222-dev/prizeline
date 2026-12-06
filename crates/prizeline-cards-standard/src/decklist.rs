//! Limitless TCG / PTCGL clipboard decklist parsing and Standard legality validation.

use std::collections::HashMap;
use std::fmt;

use crate::{PrintingId, all_standard_cards, resolve_printing};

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


/// Pinned 2026 World Championships Masters Finals decklists (raw text).
pub const WORLDS_2026_HEDRICK_DRAGAPULT_DECKLIST: &str =
    include_str!("../decks/worlds-2026-finals-01-andrew-hedrick-dragapult.txt");
pub const WORLDS_2026_CASSIRAGA_ALAKAZAM_DECKLIST: &str =
    include_str!("../decks/worlds-2026-finals-02-diego-cassiraga-alakazam.txt");

