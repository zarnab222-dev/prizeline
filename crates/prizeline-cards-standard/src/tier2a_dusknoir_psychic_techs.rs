//! Tier 2A Standard shard: Dusknoir line, Psychic & bench techs.

use crate::author::CardDraft;
use crate::{PrintingAlias, StandardCardEntry};
use prizeline_dsl::BuildError;

pub const ENTRIES: &[StandardCardEntry] = &[];
pub const PRINTING_ALIASES: &[PrintingAlias] = &[];

pub fn author_card(_entry: &StandardCardEntry) -> Option<Result<CardDraft, BuildError>> {
    None
}
