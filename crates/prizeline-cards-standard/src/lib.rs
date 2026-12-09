//! Separable Standard competitive card definitions, mechanic-category registry,
//! and Limitless / PTCGL decklist import boundary.
//!
//! See `docs/PROVENANCE.md` for independent authoring and `ruling_ref` gates. This is the
//! only crate allowed to contain real card names (enforced by `tests/ip_firewall.rs`).
//!
//! # Layout
//!
//! - [`sets`]: one module per official expansion code, prefixed uniformly by English release
//!   year (`sets/2024-twm.rs`, `sets/2025-mee.rs`, `sets/2026-30c.rs`, ...), each declaring
//!   its cards with `define_set!`: one declaration per canonical printing (registry entry,
//!   provenance, reprints, authored behavior). `sets/shared.rs` holds entry constructors and
//!   authoring helpers; `sets/tests/` holds behavior suites.
//! - [`author`]: `CardDraft`, the builder helpers, and pool compilation
//!   ([`compile_standard_card_pool`]).
//! - [`worlds_2026`]: the pinned 42-printing 2026 Worlds finals pool and its `MatchSpec`.
//! - [`decklist`]: Limitless / PTCGL decklist parsing and validation.
//!
//! # Adding a card or set
//!
//! Add the card's `define_set!` declaration to the `sets/YYYY-<code>.rs` module of its canonical
//! printing (listing identical reprints there) and add tests under `sets/tests/`. A new
//! expansion is a new `sets/YYYY-<code>.rs` file plus a row in [`sets::SETS`].
//!
//! Dense [`CardDefId`](prizeline_core::CardDefId) order is the 42 pinned Worlds printings
//! first, then every other canonical printing in set release order and collector-number
//! order. Never hard-code numeric ids; resolve them with [`resolve_printing`].

pub mod author;
pub mod decklist;
pub mod sets;
#[cfg(test)]
pub(crate) mod test_harness;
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
    /// Printed name contains "Legendary" (pinned by `legendary_trait_tracks_printed_names`).
    pub const TRAIT_LEGENDARY: u32 = 1 << 15;
}

pub use decklist::{
    DecklistError, DecklistLine, ResolvedDeck, WORLDS_2026_CASSIRAGA_ALAKAZAM_DECKLIST,
    WORLDS_2026_HEDRICK_DRAGAPULT_DECKLIST, parse_and_validate_standard_deck, parse_decklist,
    resolve_card_index,
};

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

pub(crate) const fn card_ref(source: &'static str, note: &'static str) -> CardProvenance {
    CardProvenance {
        status: CardVerificationStatus::Draft,
        ruling: RulingRef { source, note },
    }
}

pub(crate) const fn verified(source: &'static str, note: &'static str) -> CardProvenance {
    CardProvenance {
        status: CardVerificationStatus::Verified,
        ruling: RulingRef { source, note },
    }
}

/// Functional reprint of a specific canonical printing.
pub struct PrintingAlias {
    pub set: &'static str,
    pub number: &'static str,
    pub canonical_set: &'static str,
    pub canonical_number: &'static str,
}

pub(crate) const fn alias(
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

/// Every canonical printing in dense `CardDefId` order.
///
/// The 42 pinned Worlds 2026 printings come first, so their indices match the pinned Worlds
/// pool (`worlds_2026::compile_worlds_2026_card_pool`); every other printing follows in
/// [`sets::SETS`] order, then collector-number order within its set.
pub fn all_standard_cards() -> &'static [StandardCardEntry] {
    static CARDS: std::sync::OnceLock<Vec<StandardCardEntry>> = std::sync::OnceLock::new();
    CARDS.get_or_init(|| {
        let pinned = worlds_2026::WORLDS_2026_PRINTINGS;
        let in_sets = || sets::SETS.iter().flat_map(|set| set.entries);
        let pinned_entry = |&(set, number): &(&str, &str)| {
            in_sets()
                .find(|e| e.canonical_set == set && e.canonical_number == number)
                .expect("pinned Worlds 2026 printing is registered")
        };
        pinned
            .iter()
            .map(pinned_entry)
            .chain(in_sets().filter(|e| !pinned.contains(&(e.canonical_set, e.canonical_number))))
            .cloned()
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
    if let Some(idx) = canonical_index(&printing.set_code, &printing.collector_number) {
        return Some(idx);
    }
    let alias = sets::all_aliases().find(|a| {
        a.set.eq_ignore_ascii_case(&printing.set_code)
            && a.number.eq_ignore_ascii_case(&printing.collector_number)
    })?;
    canonical_index(alias.canonical_set, alias.canonical_number)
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
        .chain(sets::all_aliases().map(|a| (a.set, a.number)));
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
        assert_eq!(worlds_2026::worlds_2026_cards().len(), 42);
    }

    #[test]
    fn printing_catalog_covers_canonicals_and_aliases_and_agrees_with_lookup() {
        let catalog = printing_catalog();
        for entry in all_standard_cards() {
            let key = format!("{}-{}", entry.canonical_set.to_ascii_uppercase(), entry.canonical_number);
            assert!(catalog.contains_key(&key), "{key}");
        }
        let alias_count = sets::all_aliases().count();
        assert!(alias_count > 0);
        for (set, number) in sets::all_aliases().map(|a| (a.set, a.number)) {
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
