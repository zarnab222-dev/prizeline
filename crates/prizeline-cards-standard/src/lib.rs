//! Separable Standard competitive card definitions and Limitless/PTCGL decklist
//! import boundary.
//!
//! See `docs/PROVENANCE.md` for independent authoring and `ruling_ref` gates.

use prizeline_dsl::RulingRef;

/// Canonical printing identity parsed from Limitless / PTCGL decklist lines.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct PrintingId {
    pub set_code: String,
    pub collector_number: String,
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

#[cfg(test)]
mod tests {
    use super::*;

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
}
