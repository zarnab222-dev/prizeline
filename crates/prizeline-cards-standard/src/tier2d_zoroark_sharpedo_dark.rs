//! Tier 2D Standard shard: N's Zoroark ex, Mega Sharpedo ex, and Darkness techs.

use crate::author::CardDraft;
use crate::{PrintingAlias, StandardCardEntry};
use prizeline_dsl::BuildError;

pub const ENTRIES: &[StandardCardEntry] = &[];
pub const PRINTING_ALIASES: &[PrintingAlias] = &[];

pub fn author_card(_entry: &StandardCardEntry) -> Option<Result<CardDraft, BuildError>> {
    None
}
