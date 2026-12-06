mod bench_env;
mod bench_undo;

use prizeline_cards_micro::TIER_0A_TARGET_MAX_NODES;
use prizeline_cards_standard::CardVerificationStatus;
use prizeline_core::{MatchState, RulesetVersion};
use std::mem::{align_of, size_of};

fn main() {
    let mut args = std::env::args().skip(1);
    if let Some(command) = args.next() {
        let result = match command.as_str() {
            "bench-undo" => bench_undo::run(args),
            "bench-env" => bench_env::run(args),
            _ => Err(format!("unknown command {command:?}; expected bench-env or bench-undo")),
        };
        if let Err(error) = result {
            eprintln!("{error}");
            std::process::exit(2);
        }
        return;
    }
    println!(
        "prizeline v0.1 scaffold | ruleset={:?} | MatchState={} bytes (align={}) | micro_node_cap={} | import_default={:?}",
        RulesetVersion::Standard2026_02,
        size_of::<MatchState>(),
        align_of::<MatchState>(),
        TIER_0A_TARGET_MAX_NODES,
        CardVerificationStatus::Verified,
    );
}
