//! The Standard card registry: one module per official expansion code.
//!
//! Every `sets/<code>.rs` module owns three things for its expansion:
//!
//! - `ENTRIES`: the canonical [`StandardCardEntry`] printings, in collector-number order.
//!   Each cites its exact `SET/NUM` printing in its `ruling_ref` provenance.
//! - `PRINTING_ALIASES`: functionally identical reprints (from any set code) that resolve to
//!   one of this module's canonical printings.
//! - `author_card`: the independently authored engine behavior for each canonical printing,
//!   keyed by collector number.
//!
//! To add a card, add its entry to the module of its canonical printing's set, author it in
//! that module's `author_card`, and list identical reprints in `PRINTING_ALIASES`. A new
//! expansion gets a new module and a row in [`SETS`] (release order).

use crate::author::CardDraft;
use crate::{PrintingAlias, StandardCardEntry, verified};
use prizeline_dsl::{BuildError, CardSupertype, CreatureStage};

mod asc;
mod blk;
mod c30;
mod cri;
mod dlr;
mod dri;
mod energy;
mod jtg;
mod meg;
mod mep;
mod pbl;
mod pfl;
mod por;
mod pre;
mod scr;
mod sfa;
mod shared;
mod ssp;
mod svi;
mod svp;
mod tef;
#[cfg(test)]
mod tests;
mod twm;
mod wht;

/// Authors one canonical printing of a set; `None` when the printing is not in that set.
pub(crate) type AuthorFn = fn(&StandardCardEntry) -> Option<Result<CardDraft, BuildError>>;

/// One official expansion and the printings it contributes to the registry.
pub struct CardSet {
    /// Official set code as printed in decklists (`TWM`, `30C`, ...).
    pub code: &'static str,
    /// Canonical printings in collector-number order.
    pub entries: &'static [StandardCardEntry],
    /// Reprints that resolve to one of `entries`.
    pub aliases: &'static [PrintingAlias],
    pub(crate) author_card: AuthorFn,
}

/// Every supported expansion, in release order.
pub static SETS: &[CardSet] = &[
    set("SVI", svi::ENTRIES, svi::PRINTING_ALIASES, svi::author_card),
    set("SVP", svp::ENTRIES, svp::PRINTING_ALIASES, svp::author_card),
    set("TEF", tef::ENTRIES, tef::PRINTING_ALIASES, tef::author_card),
    set("TWM", twm::ENTRIES, twm::PRINTING_ALIASES, twm::author_card),
    set("SFA", sfa::ENTRIES, sfa::PRINTING_ALIASES, sfa::author_card),
    set("SCR", scr::ENTRIES, scr::PRINTING_ALIASES, scr::author_card),
    set("SSP", ssp::ENTRIES, ssp::PRINTING_ALIASES, ssp::author_card),
    set("PRE", pre::ENTRIES, pre::PRINTING_ALIASES, pre::author_card),
    set("JTG", jtg::ENTRIES, jtg::PRINTING_ALIASES, jtg::author_card),
    set("DRI", dri::ENTRIES, dri::PRINTING_ALIASES, dri::author_card),
    set("BLK", blk::ENTRIES, blk::PRINTING_ALIASES, blk::author_card),
    set("WHT", wht::ENTRIES, wht::PRINTING_ALIASES, wht::author_card),
    set("MEG", meg::ENTRIES, meg::PRINTING_ALIASES, meg::author_card),
    set(
        "MEE",
        energy::ENTRIES,
        energy::PRINTING_ALIASES,
        energy::author_card,
    ),
    set("MEP", mep::ENTRIES, mep::PRINTING_ALIASES, mep::author_card),
    set("PFL", pfl::ENTRIES, pfl::PRINTING_ALIASES, pfl::author_card),
    set("ASC", asc::ENTRIES, asc::PRINTING_ALIASES, asc::author_card),
    set("POR", por::ENTRIES, por::PRINTING_ALIASES, por::author_card),
    set("CRI", cri::ENTRIES, cri::PRINTING_ALIASES, cri::author_card),
    set("PBL", pbl::ENTRIES, pbl::PRINTING_ALIASES, pbl::author_card),
    set("DLR", dlr::ENTRIES, dlr::PRINTING_ALIASES, dlr::author_card),
    set("30C", c30::ENTRIES, c30::PRINTING_ALIASES, c30::author_card),
];

const fn set(
    code: &'static str,
    entries: &'static [StandardCardEntry],
    aliases: &'static [PrintingAlias],
    author_card: AuthorFn,
) -> CardSet {
    CardSet {
        code,
        entries,
        aliases,
        author_card,
    }
}

/// Every reprint alias across all sets.
pub(crate) fn all_aliases() -> impl Iterator<Item = &'static PrintingAlias> {
    SETS.iter().flat_map(|s| s.aliases)
}

/// Author `entry` with its set's `author_card`.
pub(crate) fn author_card(entry: &StandardCardEntry) -> Option<Result<CardDraft, BuildError>> {
    let set = SETS.iter().find(|s| s.code == entry.canonical_set)?;
    (set.author_card)(entry)
}

/// Field defaults for creature entries; each entry overrides what its printing needs.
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
    categories: &[],
    provenance: verified("", ""),
};

/// Field defaults for trainer entries.
const TRAINER: StandardCardEntry = StandardCardEntry {
    supertype: CardSupertype::Trainer,
    stage: None,
    ..CREATURE
};

/// Field defaults for energy entries.
const ENERGY: StandardCardEntry = StandardCardEntry {
    supertype: CardSupertype::Energy,
    stage: None,
    ..CREATURE
};
