//! Independently verified Standard printings for Wave 4c (Arboliva / Okidogi / Lopunny / Gengar).

use crate::{PrintingAlias, StandardCardEntry, author::CardDraft};
use prizeline_dsl::BuildError;

pub const ENTRIES: &[StandardCardEntry] = &[];
pub const PRINTING_ALIASES: &[PrintingAlias] = &[];

pub fn author_card(_entry: &StandardCardEntry) -> Option<Result<CardDraft, BuildError>> {
    None
}
