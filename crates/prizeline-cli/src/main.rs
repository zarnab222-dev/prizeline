mod bench_env;
mod bench_undo;
mod soak;

use prizeline_cards_micro::TIER_0A_TARGET_MAX_NODES;
use prizeline_cards_standard::CardVerificationStatus;
use prizeline_core::{Instr, MatchState, RulesetVersion};
use std::mem::{align_of, size_of};

fn main() {
    let mut args = std::env::args().skip(1);
    if let Some(command) = args.next() {
        let result = match command.as_str() {
            "bench-undo" => bench_undo::run(args),
            "bench-env" => bench_env::run(args),
            "export-catalog" => export_catalog(args).map(|json| println!("{json}")),
            "soak" => soak::run(args),
            _ => Err(format!(
                "unknown command {command:?}; expected bench-env, bench-undo, export-catalog, or soak"
            )),
        };
        if let Err(error) = result {
            eprintln!("{error}");
            std::process::exit(2);
        }
        return;
    }
    println!(
        "prizeline v0.1 scaffold | ruleset={:?} | MatchState={} bytes (align={}) | vm_opcodes={} | micro_node_cap={} | import_default={:?}",
        RulesetVersion::Standard2026_02,
        size_of::<MatchState>(),
        align_of::<MatchState>(),
        Instr::OPCODE_COUNT,
        TIER_0A_TARGET_MAX_NODES,
        CardVerificationStatus::Verified,
    );
}

/// `export-catalog`: JSON map of every supported printing id to its canonical printing id.
fn export_catalog(mut args: impl Iterator<Item = String>) -> Result<String, String> {
    if let Some(extra) = args.next() {
        return Err(format!("export-catalog takes no arguments, got {extra:?}"));
    }
    Ok(prizeline_cards_standard::printing_catalog_json())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn export_catalog_prints_the_standard_catalog_and_rejects_arguments() {
        let json = export_catalog(std::iter::empty()).unwrap();
        assert_eq!(json, prizeline_cards_standard::printing_catalog_json());
        assert_eq!(
            json.lines().count(),
            prizeline_cards_standard::printing_catalog().len() + 2
        );
        assert!(export_catalog(std::iter::once("x".to_owned())).is_err());
    }
}
