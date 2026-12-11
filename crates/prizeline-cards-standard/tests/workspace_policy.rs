//! Mechanically enforced workspace policies (replaces prose rules in
//! `AGENTS.md` / `CONTRIBUTING.md`):
//!
//! - Zero external crate dependencies across all workspace manifests.
//! - Every workspace crate inherits `[lints] workspace = true` (`unsafe_code = "deny"`).
//! - No `unsafe` or `allow(unsafe_code)` outside `prizeline-ffi`.
//! - No `#[ignore]` test attributes anywhere in `crates/`.
//! - Every Standard registry entry compiles, verifies, renders non-empty text,
//!   resolves every printing alias, and (when `Verified`) cites its `SET/NUM`
//!   and non-empty provenance note.

use std::fs;
use std::path::{Path, PathBuf};

use prizeline_cards_standard::sets::SETS;
use prizeline_cards_standard::worlds_2026::render_card_text;
use prizeline_cards_standard::{
    CardVerificationStatus, PrintingId, all_standard_cards, compile_standard_card_pool,
    lookup_card, resolve_printing,
};
use prizeline_core::ProgramId;
use prizeline_dsl::{render_program_text, verify_program};

const WORKSPACE_CRATES: [&str; 7] = [
    "prizeline-core",
    "prizeline-dsl",
    "prizeline-cards-micro",
    "prizeline-cards-standard",
    "prizeline-env",
    "prizeline-ffi",
    "prizeline-cli",
];

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
}

fn collect_rs_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let entries = fs::read_dir(dir).unwrap_or_else(|e| panic!("read_dir {}: {e}", dir.display()));
    for entry in entries {
        let path = entry.expect("dir entry").path();
        if path.is_dir() {
            collect_rs_files(&path, out);
        } else if path.extension().is_some_and(|x| x == "rs") {
            out.push(path);
        }
    }
}

/// Strip `//` line comments and string literals on a single line so doc prose
/// mentioning `unsafe` or `#[ignore]` does not trigger false positives.
fn strip_comments_and_strings(line: &str) -> String {
    let bytes = line.as_bytes();
    let mut out = String::with_capacity(line.len());
    let mut i = 0;
    let mut in_str = false;
    while i < bytes.len() {
        if !in_str && i + 1 < bytes.len() && bytes[i] == b'/' && bytes[i + 1] == b'/' {
            break;
        }
        if bytes[i] == b'"' && (i == 0 || bytes[i - 1] != b'\\') {
            in_str = !in_str;
            out.push(' ');
            i += 1;
            continue;
        }
        if !in_str {
            out.push(bytes[i] as char);
        }
        i += 1;
    }
    out
}

fn has_unsafe_code_token(line: &str) -> bool {
    let code = strip_comments_and_strings(line);
    if code.contains("unsafe_code") && code.contains("allow") {
        return true;
    }
    // Tokenize identifiers to detect standalone `unsafe` keyword in code.
    code.split(|c: char| !c.is_ascii_alphanumeric() && c != '_')
        .any(|tok| tok == "unsafe")
}

fn has_ignore_attr(line: &str) -> bool {
    let code = strip_comments_and_strings(line);
    let compact: String = code.chars().filter(|c| !c.is_whitespace()).collect();
    compact.contains("#[ignore") || compact.contains("#![ignore")
}

#[test]
fn canary_policy_matchers_catch_violations() {
    assert!(has_unsafe_code_token("    unsafe { ptr::read(p) }"));
    assert!(has_unsafe_code_token("#![allow(unsafe_code)]"));
    assert!(has_unsafe_code_token("pub unsafe fn raw() {}"));
    assert!(!has_unsafe_code_token("// unsafe is confined to ffi"));
    assert!(!has_unsafe_code_token("let s = \"unsafe\";"));
    assert!(!has_unsafe_code_token("#![forbid(unsafe_code)]"));

    assert!(has_ignore_attr("#[ignore]"));
    assert!(has_ignore_attr("  #[ ignore = \"slow\" ]"));
    assert!(!has_ignore_attr("// #[ignore] is banned"));
    assert!(!has_ignore_attr("assert!(s.contains(\"#[ignore\"));"));
}

#[test]
fn workspace_has_zero_external_deps_and_inherits_lints() {
    let root = repo_root();
    let crates_dir = root.join("crates");
    let mut found = Vec::new();
    for entry in fs::read_dir(&crates_dir).expect("read crates dir") {
        let path = entry.expect("dir entry").path();
        if path.is_dir() && path.join("Cargo.toml").is_file() {
            found.push(path.file_name().unwrap().to_str().unwrap().to_string());
        }
    }
    found.sort();
    let mut expected: Vec<String> = WORKSPACE_CRATES.iter().map(|s| (*s).to_string()).collect();
    expected.sort();
    assert_eq!(
        found, expected,
        "update WORKSPACE_CRATES in workspace_policy.rs when adding/removing crates"
    );

    for krate in WORKSPACE_CRATES {
        let toml_path = crates_dir.join(krate).join("Cargo.toml");
        let text = fs::read_to_string(&toml_path)
            .unwrap_or_else(|e| panic!("read {}: {e}", toml_path.display()));
        let mut has_lints_section = false;
        let mut inherits_workspace_lints = false;
        let mut section = "";
        for line in text.lines() {
            let s = line.trim();
            if s.is_empty() || s.starts_with('#') {
                continue;
            }
            if s.starts_with('[') && s.ends_with(']') {
                section = s;
                if section == "[lints]" {
                    has_lints_section = true;
                }
                continue;
            }
            if section == "[lints]" && s.replace(' ', "") == "workspace=true" {
                inherits_workspace_lints = true;
            }
            if matches!(
                section,
                "[dependencies]" | "[dev-dependencies]" | "[build-dependencies]"
            ) && let Some((dep, _)) = s.split_once('=')
            {
                let dep = dep.trim();
                assert!(
                    WORKSPACE_CRATES.contains(&dep),
                    "{krate}: external dependency `{dep}` violates zero-dependency policy"
                );
            }
        }
        assert!(
            has_lints_section && inherits_workspace_lints,
            "{krate}/Cargo.toml must declare `[lints] workspace = true`"
        );
    }
}

#[test]
fn unsafe_confined_to_ffi_and_no_ignored_tests() {
    let crates_dir = repo_root().join("crates");
    let mut unsafe_hits = Vec::new();
    let mut ignore_hits = Vec::new();

    for krate in WORKSPACE_CRATES {
        let mut files = Vec::new();
        let src = crates_dir.join(krate).join("src");
        if src.is_dir() {
            collect_rs_files(&src, &mut files);
        }
        let tests = crates_dir.join(krate).join("tests");
        if tests.is_dir() {
            collect_rs_files(&tests, &mut files);
        }
        for file in files {
            let text =
                fs::read_to_string(&file).unwrap_or_else(|e| panic!("read {}: {e}", file.display()));
            for (idx, line) in text.lines().enumerate() {
                if krate != "prizeline-ffi" && has_unsafe_code_token(line) {
                    unsafe_hits.push(format!("{}:{}: {}", file.display(), idx + 1, line.trim()));
                }
                if has_ignore_attr(line) {
                    ignore_hits.push(format!("{}:{}: {}", file.display(), idx + 1, line.trim()));
                }
            }
        }
    }

    assert!(
        unsafe_hits.is_empty(),
        "unsafe code or allow(unsafe_code) found outside prizeline-ffi:\n{}",
        unsafe_hits.join("\n")
    );
    assert!(
        ignore_hits.is_empty(),
        "#[ignore] test attributes are banned:\n{}",
        ignore_hits.join("\n")
    );
}

#[test]
fn standard_registry_provenance_programs_and_aliases_are_valid() {
    let pool = compile_standard_card_pool().expect("standard pool compiles");
    let all = all_standard_cards();
    assert_eq!(pool.card_defs.len(), all.len());

    let draft_count = all
        .iter()
        .filter(|e| e.provenance.status != CardVerificationStatus::Verified)
        .count();
    assert!(
        draft_count <= 79,
        "new cards must be Verified; legacy Draft count must not exceed 79 (got {draft_count})"
    );

    for entry in all {
        let name = entry.canonical_name;
        let idx = resolve_printing(&PrintingId::new(
            entry.canonical_set,
            entry.canonical_number,
        ))
        .unwrap_or_else(|| {
            panic!(
                "canonical printing {}/{} ({name}) unresolved",
                entry.canonical_set, entry.canonical_number
            )
        });
        let def = &pool.card_defs[idx];

        if entry.provenance.status == CardVerificationStatus::Verified {
            let printing = format!("{}/{}", entry.canonical_set, entry.canonical_number);
            let dash = format!("{}-{}", entry.canonical_set, entry.canonical_number);
            assert!(
                entry.provenance.ruling.source.contains(&printing)
                    || entry.provenance.ruling.source.contains(&dash),
                "{name} ({printing}): Verified entry must cite its printing in ruling.source, got {:?}",
                entry.provenance.ruling.source
            );
            assert!(
                !entry.provenance.ruling.note.trim().is_empty(),
                "{name} ({printing}): Verified entry must have a non-empty ruling.note"
            );
        }

        let mut pids: Vec<ProgramId> = def
            .attacks
            .iter()
            .flatten()
            .filter_map(|a| a.program)
            .collect();
        pids.extend(def.ability.and_then(|a| a.program));
        pids.extend(def.stadium_ability.and_then(|a| a.program));
        pids.extend(def.trainer_program);
        pids.extend(def.trigger.map(|t| t.program));
        for pid in pids {
            let prog = &pool.programs[pid.0 as usize];
            verify_program(prog).unwrap_or_else(|e| panic!("{name}: {e:?}"));
            assert!(!render_program_text(prog).trim().is_empty(), "{name}");
        }

        let text = &pool.card_text[idx];
        assert_eq!(text, &render_card_text(entry, def, &pool.programs));
        assert!(!text.trim().is_empty(), "{name}: non-empty rendered text");
    }

    for set in SETS {
        for a in set.aliases {
            let target = lookup_card(&PrintingId::new(a.set, a.number))
                .unwrap_or_else(|| panic!("alias {} {} unresolved", a.set, a.number));
            assert_eq!(
                (target.canonical_set, target.canonical_number),
                (a.canonical_set, a.canonical_number),
                "alias {} {} pointed to unexpected canonical printing",
                a.set,
                a.number
            );
        }
    }
}
