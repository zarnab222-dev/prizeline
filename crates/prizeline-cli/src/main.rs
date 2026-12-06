use prizeline_cards_micro::TIER_0A_TARGET_MAX_NODES;
use prizeline_cards_standard::CardVerificationStatus;
use prizeline_core::{MatchState, RulesetVersion};
use std::mem::{align_of, size_of};

fn main() {
    println!(
        "prizeline v0.1 scaffold | ruleset={:?} | MatchState={} bytes (align={}) | micro_node_cap={} | import_default={:?}",
        RulesetVersion::Standard2026_02,
        size_of::<MatchState>(),
        align_of::<MatchState>(),
        TIER_0A_TARGET_MAX_NODES,
        CardVerificationStatus::Verified,
    );
}
