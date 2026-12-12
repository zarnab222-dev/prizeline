//! Shared admission and physical deck binding for actor and search pools.
use std::sync::{Arc, OnceLock};

use prizeline_core::{
    CardDef, CardDefId, CompiledProgram, FormatConfig, MAX_CARDS, MatchSpec, SharedRegistry,
};

use crate::EnvError;

/// Admitted card definitions + programs + format shared by every match.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CardPool {
    pub predicates: prizeline_core::predicates::Predicates,
    pub format: FormatConfig,
    pub card_defs: Vec<CardDef>,
    pub programs: Vec<CompiledProgram>,
    /// Optional display labels for the dense definition order. This is consumed
    /// only by presentation exports; it is deliberately not part of game state.
    pub display_names: Vec<String>,
}

impl CardPool {
    /// Physical cards per match (`2 * deck_size_per_seat`).
    pub fn match_cards(&self) -> usize {
        2 * self.format.deck_size_per_seat as usize
    }

    pub fn display_name(&self, def: prizeline_core::CardDefId) -> &str {
        self.display_names
            .get(usize::from(def.0))
            .map(String::as_str)
            .unwrap_or("Card")
    }

    /// Build a `MatchSpec` from `[seat0 deck, seat1 deck]` definition ids.
    /// Validates and copies the whole registry; `prepare` once and bind many
    /// decks to share it instead.
    pub fn match_spec(&self, decks_def: &[u16]) -> Result<MatchSpec, EnvError> {
        with_deck_ids(self.format, self.card_defs.len(), decks_def, |p0, p1| {
            MatchSpec::with_predicates(
                self.format,
                self.card_defs.clone(),
                self.programs.clone(),
                self.predicates.clone(),
                p0,
                p1,
            )
        })
    }

    /// Validate the registry once for sharing across every match of this pool.
    pub fn prepare(&self) -> Result<PreparedCards, EnvError> {
        let rules = SharedRegistry::new(
            self.card_defs.clone(),
            self.programs.clone(),
            self.predicates.clone(),
        )
        .map_err(EnvError::InvalidArg)?;
        Ok(PreparedCards {
            format: self.format,
            rules,
        })
    }
}

/// A `CardPool`'s validated registry plus its format: binds decks to one
/// shared registry with the same checks and errors as `CardPool::match_spec`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PreparedCards {
    format: FormatConfig,
    rules: SharedRegistry,
}

impl PreparedCards {
    pub fn format(&self) -> FormatConfig {
        self.format
    }

    pub fn registry(&self) -> &SharedRegistry {
        &self.rules
    }

    /// `CardPool::match_spec` against the shared registry.
    pub fn match_spec(&self, decks_def: &[u16]) -> Result<MatchSpec, EnvError> {
        with_deck_ids(
            self.format,
            self.rules.card_defs.len(),
            decks_def,
            |p0, p1| MatchSpec::bind(&self.rules, self.format, p0, p1),
        )
    }
}

/// Clone this handle to use the same validated rules in multiple pools. Game
/// state, deck bindings, display labels and simulation versions stay separate.
#[derive(Clone, Debug)]
pub struct CardCatalog(Arc<Catalog>);

#[derive(Debug)]
struct Catalog {
    prepared: Option<PreparedCards>,
    names: Vec<String>,
    // Compatibility with the original cards() accessor. Invalid input stays
    // here too, so reset still reports admission errors in their old order.
    raw: OnceLock<CardPool>,
}

impl From<CardPool> for CardCatalog {
    fn from(mut cards: CardPool) -> Self {
        let prepared = cards.prepare().ok();
        let names = std::mem::take(&mut cards.display_names);
        let raw = if prepared.is_some() {
            OnceLock::new()
        } else {
            cards.display_names.clone_from(&names);
            OnceLock::from(cards)
        };
        Self(Arc::new(Catalog {
            prepared,
            names,
            raw,
        }))
    }
}

impl CardCatalog {
    /// Build-local equality check on the rules and format, independent of
    /// addresses, deck order and presentation. Zero indicates failed admission.
    pub fn fingerprint(&self) -> u64 {
        use std::hash::{DefaultHasher, Hash, Hasher};
        let Some(p) = &self.0.prepared else { return 0 };
        let mut h = DefaultHasher::new();
        p.format.hash(&mut h);
        p.rules.hash(&mut h);
        h.finish()
    }

    pub fn format(&self) -> FormatConfig {
        self.0
            .prepared
            .as_ref()
            .map_or_else(|| self.raw().format, PreparedCards::format)
    }

    pub fn match_cards(&self) -> usize {
        2 * usize::from(self.format().deck_size_per_seat)
    }

    pub fn card_defs(&self) -> &[CardDef] {
        match &self.0.prepared {
            Some(p) => &p.rules.card_defs,
            None => &self.raw().card_defs,
        }
    }

    pub fn display_name(&self, def: CardDefId) -> &str {
        self.0
            .names
            .get(usize::from(def.0))
            .map(String::as_str)
            .unwrap_or("Card")
    }

    pub(crate) fn compatible(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
            || match (&self.0.prepared, &other.0.prepared) {
                (Some(a), Some(b)) => a == b,
                _ => false,
            }
    }

    pub(crate) fn raw(&self) -> &CardPool {
        self.0.raw.get_or_init(|| {
            let p = self
                .0
                .prepared
                .as_ref()
                .expect("raw input retained on admission failure");
            CardPool {
                format: p.format,
                card_defs: p.rules.card_defs.clone(),
                programs: p.rules.programs().to_vec(),
                predicates: p.rules.predicates.clone(),
                display_names: self.0.names.clone(),
            }
        })
    }

    pub fn match_spec(&self, decks_def: &[u16]) -> Result<MatchSpec, EnvError> {
        match &self.0.prepared {
            Some(p) => p.match_spec(decks_def),
            None => self.raw().match_spec(decks_def),
        }
    }
}

/// Shape and id checks shared by both binding paths, then `bind(seat0, seat1)`.
fn with_deck_ids(
    format: FormatConfig,
    n_defs: usize,
    decks_def: &[u16],
    bind: impl FnOnce(&[CardDefId], &[CardDefId]) -> Result<MatchSpec, &'static str>,
) -> Result<MatchSpec, EnvError> {
    let per_seat = format.deck_size_per_seat as usize;
    if decks_def.len() != 2 * per_seat {
        return Err(EnvError::InvalidArg(
            "deck must hold 2 * deck_size_per_seat ids",
        ));
    }
    if let Some(&bad) = decks_def.iter().find(|&&d| d as usize >= n_defs) {
        return Err(EnvError::UnsupportedCard { def_id: bad });
    }
    let mut buf = [CardDefId(0); MAX_CARDS];
    let ids = buf.get_mut(..decks_def.len()).ok_or(EnvError::InvalidArg(
        "combined deck size exceeds MAX_CARDS (120)",
    ))?;
    for (out, &d) in ids.iter_mut().zip(decks_def) {
        *out = CardDefId(d);
    }
    bind(&ids[..per_seat], &ids[per_seat..]).map_err(EnvError::InvalidArg)
}
