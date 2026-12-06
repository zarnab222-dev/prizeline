//! The Standard card registry: one module per official expansion code.
//!
//! Each `sets/<code>.rs` module declares its expansion's cards with one `define_set!`
//! declaration per canonical printing, in collector-number order. A declaration carries the
//! printing's registry metadata, its `ruling_ref` provenance (citing the exact `SET/NUM`
//! printing), its functionally identical reprints (from any set code), and its independently
//! authored engine behavior.
//!
//! To add a card, add its declaration to the module of its canonical printing's set. A new
//! expansion gets a new module and a row in [`SETS`] (release order).

use crate::author::CardDraft;
use crate::{PrintingAlias, StandardCardEntry};
use prizeline_dsl::BuildError;

/// Declares a set module's `SET` (its `ENTRIES`, `PRINTING_ALIASES`, and `author_card`):
///
/// ```text
/// define_set! {
///     "SFA";
///     prelude { /* `use`s and `let`s shared by every body below */ }
///
///     "39" basic("Pecharunt ex", Darkness, 190).ex().cats(&[SwitchActive, ActiveAttackDamage])
///         .verified("ruling note"), reprints [("SFA", "85"), ("PRE", "163")]
///     => creature(Fighting, 1).ability(...).attacks(vec![...]);
/// }
/// ```
///
/// Each declaration is a collector number, the printing's [`StandardCardEntry`] (built with the
/// `sets::shared` entry constructors; `.verified(note)` / `.draft(note)` cite the printing's
/// Limitless URL / id unless given an explicit source), optional reprints, and the
/// [`CardDraft`] body (`?` propagates [`BuildError`]).
macro_rules! define_set {
    (
        $code:literal;
        $(prelude { $($prelude:tt)* })?
        $(
            $num:literal $entry:expr
            $(, reprints [$(($alias_set:literal, $alias_num:literal)),* $(,)?])?
            => $body:expr;
        )*
    ) => {
        pub(super) const SET: super::CardSet = super::CardSet {
            code: $code,
            entries: ENTRIES,
            aliases: PRINTING_ALIASES,
            author_card,
        };

        pub(super) const ENTRIES: &[$crate::StandardCardEntry] = {
            #[allow(unused_imports)]
            use {prizeline_dsl::EffectCategory::*, prizeline_dsl::ElementType::*, $crate::traits::*};
            &[$($entry.printing(
                $code,
                $num,
                concat!("https://limitlesstcg.com/cards/", $code, "/", $num),
                concat!("limitless:", $code, "/", $num, "; official-rulebook-2026-02"),
            )),*]
        };

        pub(super) const PRINTING_ALIASES: &[$crate::PrintingAlias] =
            &[$($($($crate::alias($alias_set, $alias_num, $code, $num),)*)?)*];

        pub(super) fn author_card(
            entry: &$crate::StandardCardEntry,
        ) -> Option<Result<$crate::author::CardDraft, prizeline_dsl::BuildError>> {
            $($($prelude)*)?
            let build = || -> Result<Option<$crate::author::CardDraft>, prizeline_dsl::BuildError> {
                Ok(Some(match entry.canonical_number {
                    $($num => $body,)*
                    _ => return Ok(None),
                }))
            };
            build().transpose()
        }
    };
}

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
    svi::SET, svp::SET, tef::SET, twm::SET, sfa::SET, scr::SET, ssp::SET, pre::SET, jtg::SET,
    dri::SET, blk::SET, wht::SET, meg::SET, energy::SET, mep::SET, pfl::SET, asc::SET, por::SET,
    cri::SET, pbl::SET, dlr::SET, c30::SET,
];

/// Every reprint alias across all sets.
pub(crate) fn all_aliases() -> impl Iterator<Item = &'static PrintingAlias> {
    SETS.iter().flat_map(|s| s.aliases)
}

/// Author `entry` with its set's `author_card`.
pub(crate) fn author_card(entry: &StandardCardEntry) -> Option<Result<CardDraft, BuildError>> {
    let set = SETS.iter().find(|s| s.code == entry.canonical_set)?;
    (set.author_card)(entry)
}
