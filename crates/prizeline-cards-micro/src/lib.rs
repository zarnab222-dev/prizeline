//! Synthetic Tier 0a/0b Micro-TCG card set.
//!
//! Completely IP-free: designed for fast unit/property tests, exact CFR+/DCFR
//! solving, and OpenSpiel `.efg` cross-checks.

use prizeline_dsl::RulingRef;

pub const TIER_0A_TARGET_MAX_NODES: u64 = 1_000_000;

pub const MICRO_RULES_REF: RulingRef = RulingRef {
    source: "prizeline-micro-spec-v0.1",
    note: "synthetic tier-0a exact-solvable benchmark ruleset",
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tier_0a_node_cap_is_nonzero() {
        assert_eq!(TIER_0A_TARGET_MAX_NODES, 1_000_000);
        assert!(!MICRO_RULES_REF.source.is_empty());
    }
}
