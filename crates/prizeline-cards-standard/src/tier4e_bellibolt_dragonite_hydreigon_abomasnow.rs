//! Independently verified Standard printings for Wave 4e (Bellibolt / Dragonite / Hydreigon / Abomasnow).

use crate::{PrintingAlias, StandardCardEntry, author::CardDraft};
use prizeline_dsl::BuildError;

pub const ENTRIES: &[StandardCardEntry] = &[];
pub const PRINTING_ALIASES: &[PrintingAlias] = &[];

pub fn author_card(_entry: &StandardCardEntry) -> Option<Result<CardDraft, BuildError>> {
    None
}
