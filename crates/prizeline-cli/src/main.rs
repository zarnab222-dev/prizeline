mod bench_env;
mod bench_search;
mod bench_undo;
mod paired;
mod soak;

use prizeline_cards_micro::TIER_0A_TARGET_MAX_NODES;
use prizeline_cards_standard::{
    CardVerificationStatus, all_standard_cards, compile_standard_card_pool, printing_catalog,
};
use prizeline_core::{Instr, MatchState, RulesetVersion, Supertype};
use std::collections::{BTreeMap, BTreeSet};
use std::mem::{align_of, size_of};

fn main() {
    let mut args = std::env::args().skip(1);
    if let Some(command) = args.next() {
        let result = match command.as_str() {
            "bench-undo" => bench_undo::run(args),
            "bench-env" => bench_env::run(args),
            "bench-search" => bench_search::run(args),
            "coverage" => coverage_json(args).map(|json| println!("{json}")),
            "export-catalog" => export_catalog(args).map(|json| println!("{json}")),
            "soak" => soak::run(args),
            _ => Err(format!(
                "unknown command {command:?}; expected bench-env, bench-search, bench-undo, coverage, export-catalog, or soak"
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

/// `coverage`: one-line JSON summary of compiled Standard definitions, printings, provenance, and opcode usage.
fn coverage_json(mut args: impl Iterator<Item = String>) -> Result<String, String> {
    if let Some(extra) = args.next() {
        return Err(format!("coverage takes no arguments, got {extra:?}"));
    }
    let cards = all_standard_cards();
    let catalog = printing_catalog();
    let pool = compile_standard_card_pool().map_err(|e| e.to_string())?;
    let distinct_names: BTreeSet<&str> = cards.iter().map(|c| c.canonical_name).collect();
    let verified = cards
        .iter()
        .filter(|c| c.provenance.status == CardVerificationStatus::Verified)
        .count();
    let draft = cards.len() - verified;
    let creatures = pool
        .card_defs
        .iter()
        .filter(|c| c.supertype == Supertype::Creature)
        .count();
    let trainers = pool
        .card_defs
        .iter()
        .filter(|c| c.supertype == Supertype::Trainer)
        .count();
    let energy = pool
        .card_defs
        .iter()
        .filter(|c| c.supertype == Supertype::Energy)
        .count();
    let mut by_set: BTreeMap<&str, usize> = BTreeMap::new();
    for card in cards {
        *by_set.entry(card.canonical_set).or_insert(0) += 1;
    }
    let set_entries: Vec<String> = by_set
        .iter()
        .map(|(set, count)| format!("\"{set}\":{count}"))
        .collect();
    Ok(format!(
        "{{\"definitions\":{},\"distinct_names\":{},\"printings\":{},\"verified\":{},\"draft\":{},\"creatures\":{},\"trainers\":{},\"energy\":{},\"programs\":{},\"opcodes_used\":{},\"opcodes_total\":{},\"by_set\":{{{}}}}}",
        cards.len(),
        distinct_names.len(),
        catalog.len(),
        verified,
        draft,
        creatures,
        trainers,
        energy,
        pool.programs.len(),
        pool.op_saturation.total_distinct_ops,
        Instr::OPCODE_COUNT,
        set_entries.join(","),
    ))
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

    #[test]
    fn coverage_json_matches_compiled_standard_registry() {
        let json = coverage_json(std::iter::empty()).unwrap();
        assert!(json.contains(&format!("\"definitions\":{}", all_standard_cards().len())));
        assert!(json.contains(&format!("\"printings\":{}", printing_catalog().len())));
        assert!(coverage_json(std::iter::once("x".to_owned())).is_err());
    }
}
