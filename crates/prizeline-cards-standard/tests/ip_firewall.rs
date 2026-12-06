//! Mechanical IP firewall: real card names and franchise terms may only appear
//! inside `prizeline-cards-standard`. Every IP-free crate (`prizeline-core`,
//! `prizeline-dsl`, `prizeline-cards-micro`, `prizeline-cli`, `prizeline-env`)
//! must stay free of them under case, accent, camelCase, and snake_case
//! normalization. Separately, no tracked crate or doc text may embed a private
//! local filesystem path (public repo hygiene).

use std::fs;
use std::path::{Path, PathBuf};

use prizeline_cards_standard::all_standard_cards;
use prizeline_dsl::EnergyKind;

/// Crates whose sources must contain zero real card names or franchise terms.
const IP_FREE_CRATES: [&str; 6] = [
    "prizeline-core",
    "prizeline-dsl",
    "prizeline-cards-micro",
    "prizeline-cli",
    "prizeline-env",
    "prizeline-ffi",
];

/// Franchise vocabulary banned outside the Standard card crate.
const FRANCHISE_TERMS: [&str; 4] = ["pokemon", "pikachu", "pokeball", "charizard"];

/// Longest needle, in normalized tokens, that a joined window must cover.
const MAX_WINDOW_TOKENS: usize = 6;

fn rust_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let entries = fs::read_dir(dir).unwrap_or_else(|e| panic!("read_dir {}: {e}", dir.display()));
    for entry in entries {
        let path = entry.expect("dir entry").path();
        if path.is_dir() {
            rust_files(&path, out);
        } else if path.extension().is_some_and(|x| x == "rs") {
            out.push(path);
        }
    }
}

/// Strip Latin diacritics to their ASCII base letter (`é` -> `e`); other chars pass through.
fn fold_accent(c: char) -> char {
    match c {
        'à' | 'á' | 'â' | 'ã' | 'ä' | 'å' | 'ā' => 'a',
        'À' | 'Á' | 'Â' | 'Ã' | 'Ä' | 'Å' | 'Ā' => 'A',
        'ç' | 'ć' | 'č' => 'c',
        'Ç' | 'Ć' | 'Č' => 'C',
        'è' | 'é' | 'ê' | 'ë' | 'ē' | 'ė' | 'ę' => 'e',
        'È' | 'É' | 'Ê' | 'Ë' | 'Ē' | 'Ė' | 'Ę' => 'E',
        'ì' | 'í' | 'î' | 'ï' | 'ī' => 'i',
        'Ì' | 'Í' | 'Î' | 'Ï' | 'Ī' => 'I',
        'ñ' | 'ń' => 'n',
        'Ñ' | 'Ń' => 'N',
        'ò' | 'ó' | 'ô' | 'õ' | 'ö' | 'ø' | 'ō' => 'o',
        'Ò' | 'Ó' | 'Ô' | 'Õ' | 'Ö' | 'Ø' | 'Ō' => 'O',
        'ù' | 'ú' | 'û' | 'ü' | 'ū' => 'u',
        'Ù' | 'Ú' | 'Û' | 'Ü' | 'Ū' => 'U',
        'ý' | 'ÿ' => 'y',
        'Ý' => 'Y',
        _ => c,
    }
}

/// Normalize text into lowercase ASCII-folded word tokens, splitting on every
/// non-alphanumeric char (spaces, `_`, `'`, punctuation), camelCase humps
/// (`DragapultEffect` -> `dragapult`, `effect`; `HTTPServer` -> `http`, `server`),
/// and letter/digit boundaries. A U+0301 combining acute (decomposed `é`) is dropped.
fn tokens(text: &str) -> Vec<String> {
    let chars: Vec<char> = text
        .chars()
        .filter(|&c| c != '\u{0301}' && c != '\u{0300}' && c != '\u{0308}')
        .map(fold_accent)
        .collect();
    let mut out = Vec::new();
    let mut cur = String::new();
    for (i, &c) in chars.iter().enumerate() {
        if !c.is_alphanumeric() {
            if !cur.is_empty() {
                out.push(std::mem::take(&mut cur));
            }
            continue;
        }
        if let Some(&prev) = i.checked_sub(1).and_then(|j| chars.get(j))
            && !cur.is_empty()
        {
            let next = chars.get(i + 1).copied();
            let hump = (prev.is_lowercase() || prev.is_ascii_digit()) && c.is_uppercase();
            let acronym_end =
                prev.is_uppercase() && c.is_uppercase() && next.is_some_and(char::is_lowercase);
            let digit_edge = prev.is_ascii_digit() != c.is_ascii_digit();
            if hump || acronym_end || digit_edge {
                out.push(std::mem::take(&mut cur));
            }
        }
        cur.extend(c.to_lowercase());
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    out
}

/// A banned term in normalized form: its token sequence joined without separators,
/// so `Poké Pad`, `poke_pad`, `PokePad`, and `pokepad` all reduce to `pokepad`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
struct Needle {
    joined: String,
    display: String,
    allow_plural: bool,
}

fn needle(display: &str, allow_plural: bool) -> Needle {
    Needle {
        joined: tokens(display).concat(),
        display: display.to_string(),
        allow_plural,
    }
}

/// True iff some run of consecutive normalized tokens in `text` joins exactly to
/// the needle (optionally with a plural `s`). Whole-token only: `Eri` never matches
/// `verify_program`, `VerifyError`, or `Erika`.
fn matches_needle(text_tokens: &[String], n: &Needle) -> bool {
    for start in 0..text_tokens.len() {
        let mut acc = String::new();
        for tok in text_tokens.iter().skip(start).take(MAX_WINDOW_TOKENS) {
            acc.push_str(tok);
            if acc == n.joined
                || (n.allow_plural
                    && acc.len() == n.joined.len() + 1
                    && acc.ends_with('s')
                    && acc.starts_with(n.joined.as_str()))
            {
                return true;
            }
            if acc.len() > n.joined.len() + 1 || !n.joined.starts_with(acc.as_str()) {
                break;
            }
        }
    }
    false
}

fn contains_banned(text: &str, n: &Needle) -> bool {
    matches_needle(&tokens(text), n)
}

/// Generic single-word English game-mechanic nouns/verbs that also happen to be
/// single-word Trainer card names and legitimately appear in IP-free engine IR
/// (e.g. `Instr::SwitchActive`). Multi-word card names containing them (like
/// `Energy Switch`) remain banned.
const GENERIC_SINGLE_WORD_MECHANICS: &[&str] = &["Switch"];

/// Forbidden needles: every canonical non-basic-energy card name, the bare species
/// stem of `... ex` cards, the leading owner token of possessive Supporter names
/// (when `>= 3` chars so single-letter owners like `N's ...` don't ban `let n`),
/// and franchise vocabulary. Basic Energy names (`Fire Energy`, ...) are generic
/// element vocabulary, not IP.
fn forbidden_needles() -> Vec<Needle> {
    let mut out = Vec::new();
    for card in all_standard_cards() {
        if card.energy_kind == Some(EnergyKind::Basic) {
            continue;
        }
        let n = card.canonical_name;
        if GENERIC_SINGLE_WORD_MECHANICS.contains(&n) {
            continue;
        }
        out.push(needle(n, false));
        if let Some(stem) = n.strip_suffix(" ex") {
            out.push(needle(stem, false));
        }
        if let Some((owner, _)) = n.split_once("'s ")
            && owner.len() >= 3
        {
            out.push(needle(owner, false));
        }
    }
    for term in FRANCHISE_TERMS {
        out.push(needle(term, true));
    }
    out.sort();
    out.dedup_by(|a, b| a.joined == b.joined);
    out
}

fn banned_by_any(text: &str) -> Vec<String> {
    let toks = tokens(text);
    forbidden_needles()
        .into_iter()
        .filter(|n| matches_needle(&toks, n))
        .map(|n| n.display)
        .collect()
}

#[test]
fn tokenizer_normalizes_case_accents_camel_and_snake() {
    assert_eq!(tokens("DragapultEffect"), ["dragapult", "effect"]);
    assert_eq!(tokens("munkidori_effect"), ["munkidori", "effect"]);
    assert_eq!(tokens("Poké Pad"), ["poke", "pad"]);
    assert_eq!(tokens("Poke\u{301} Pad"), ["poke", "pad"]);
    assert_eq!(tokens("HTTPServer v2"), ["http", "server", "v", "2"]);
    assert_eq!(tokens("Boss's Orders"), ["boss", "s", "orders"]);
}

#[test]
fn canary_matcher_catches_snake_camel_accent_and_franchise_forms() {
    // Required canaries: each must be flagged by the production needle set.
    for (src, expect) in [
        ("fn munkidori_effect() {}", "Munkidori"),
        ("struct DragapultEffect;", "Dragapult"),
        ("// searches like Poké Pad", "Poké Pad"),
        ("// a Pokemon on the bench", "pokemon"),
    ] {
        let hits = banned_by_any(src);
        assert!(
            hits.iter().any(|h| h == expect),
            "canary {src:?} must flag {expect:?}, got {hits:?}"
        );
    }
    // Additional normalization forms of the same leaks.
    for src in [
        "MUNKIDORI",
        "munkidoriEffect",
        "poke_pad",
        "PokePad",
        "pokepad",
        "POKÉMON",
        "pokémons",
        "PokeBall",
        "poke_ball",
        "PikachuEffect",
        "charizard_ex",
        "ultra_ball_search",
        "lillie_draw",
        "BossOrders",
        "eri_reveal",
        "DragapultExAttack",
    ] {
        assert!(!banned_by_any(src).is_empty(), "canary {src:?} not flagged");
    }
}

#[test]
fn matcher_respects_token_boundaries() {
    let eri = needle("Eri", false);
    assert!(contains_banned("use Eri here", &eri));
    assert!(contains_banned("ERI", &eri));
    assert!(!contains_banned("fn verify_program", &eri));
    assert!(!contains_banned("VerifyError", &eri));
    assert!(!contains_banned("Erika", &eri));
    assert!(!contains_banned("series", &eri));
    let helmet = needle("Lucky Helmet", false);
    assert!(contains_banned("(Lucky Helmet)", &helmet));
    assert!(contains_banned("lucky_helmet_trigger", &helmet));
    assert!(!contains_banned("lucky draw; helmet", &helmet));
    // Generic engine vocabulary must stay legal.
    for clean in [
        "fn apply_active_attack_damage(&mut self)",
        "PassiveEffect::PreventBenchCountersStadium",
        "Condition::HandNonEmpty(RelSeat::Opponent)",
        "BasicCreature { max_hp: Some(70) }",
        "bench creature retreat energy",
    ] {
        let hits = banned_by_any(clean);
        assert!(hits.is_empty(), "false positive on {clean:?}: {hits:?}");
    }
}

#[test]
fn ip_free_crate_sources_contain_zero_real_card_names_or_franchise_terms() {
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut files = Vec::new();
    for krate in IP_FREE_CRATES {
        let src = manifest.join("..").join(krate).join("src");
        let before = files.len();
        rust_files(&src, &mut files);
        let tests = manifest.join("..").join(krate).join("tests");
        if tests.is_dir() {
            rust_files(&tests, &mut files);
        }
        assert!(
            files.len() > before,
            "expected at least one source file in {}",
            src.display()
        );
    }
    assert!(
        files.len() >= 20,
        "expected to scan all 5 IP-free crates, got {} files",
        files.len()
    );

    let needles = forbidden_needles();
    let has = |s: &str| needles.iter().any(|n| n.joined == s);
    assert!(has("dragapult") && has("eri") && has("unfairstamp") && has("pokepad"));
    assert!(FRANCHISE_TERMS.iter().all(|t| has(t)));
    assert!(
        !has("fireenergy"),
        "basic energy names are generic vocabulary"
    );

    let mut leaks = Vec::new();
    for file in &files {
        let text =
            fs::read_to_string(file).unwrap_or_else(|e| panic!("read {}: {e}", file.display()));
        for (line_no, line) in text.lines().enumerate() {
            let toks = tokens(line);
            for n in &needles {
                if matches_needle(&toks, n) {
                    leaks.push(format!(
                        "{}:{}: '{}'",
                        file.display(),
                        line_no + 1,
                        n.display
                    ));
                }
            }
        }
    }
    assert!(
        leaks.is_empty(),
        "IP FIREWALL: real card names / franchise terms found outside prizeline-cards-standard:\n{}",
        leaks.join("\n")
    );
}

/// Private local path prefixes that must never appear in tracked crate or doc
/// text (compared lowercase). Assembled with `concat!` so this file does not
/// match its own scan.
const PRIVATE_PATH_NEEDLES: [&str; 8] = [
    concat!("d:", "\\", "projects", "\\", "ditto"),
    concat!("d:", "/", "projects", "/", "ditto"),
    concat!("d:", "\\", "86agent"),
    concat!("d:", "/", "86agent"),
    concat!("c:", "\\", "users", "\\"),
    concat!("c:", "/", "users", "/"),
    concat!("/", "users", "/"),
    concat!("/", "home", "/"),
];

fn text_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let entries = fs::read_dir(dir).unwrap_or_else(|e| panic!("read_dir {}: {e}", dir.display()));
    for entry in entries {
        let path = entry.expect("dir entry").path();
        let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
        if path.is_dir() {
            if name != "target" && !name.starts_with('.') {
                text_files(&path, out);
            }
        } else if path.extension().and_then(|x| x.to_str()).is_some_and(|x| {
            matches!(x, "rs" | "md" | "toml" | "txt" | "json" | "yml" | "yaml")
        }) {
            out.push(path);
        }
    }
}

fn private_path_hits(text: &str) -> Vec<&'static str> {
    let lower = text.to_lowercase();
    PRIVATE_PATH_NEEDLES
        .iter()
        .copied()
        .filter(|n| lower.contains(n))
        .collect()
}

#[test]
fn canary_private_path_matcher_catches_both_separators_and_case() {
    let win = ["C:", "Users", "someone", "x.rs"].join("\\");
    assert_eq!(private_path_hits(&win), [PRIVATE_PATH_NEEDLES[4]]);
    let ditto = ["D:", "Projects", "ditto", ".local_engine"].join("/");
    assert_eq!(private_path_hits(&ditto), [PRIVATE_PATH_NEEDLES[1]]);
    let unix = ["", "home", "someone", "repo"].join("/");
    assert_eq!(private_path_hits(&unix), [PRIVATE_PATH_NEEDLES[7]]);
    assert!(private_path_hits("crates/prizeline-env/src/pool.rs").is_empty());
    // This file's needles are split by `concat!` and never appear literally.
    let me = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests").join("ip_firewall.rs");
    assert!(private_path_hits(&fs::read_to_string(me).expect("read self")).is_empty());
}

#[test]
fn crates_and_docs_contain_no_private_local_paths() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..");
    let mut files = Vec::new();
    text_files(&root.join("crates"), &mut files);
    text_files(&root.join("docs"), &mut files);
    let github_dir = root.join(".github");
    if github_dir.is_dir() {
        text_files(&github_dir, &mut files);
    }
    for entry in fs::read_dir(&root).expect("read repo root") {
        let path = entry.expect("dir entry").path();
        if path.is_file()
            && path
                .extension()
                .and_then(|x| x.to_str())
                .is_some_and(|x| matches!(x, "md" | "toml"))
        {
            files.push(path);
        }
    }
    assert!(files.len() >= 40, "scanned only {} files", files.len());
    let mut leaks = Vec::new();
    for file in &files {
        let Ok(text) = fs::read_to_string(file) else {
            continue;
        };
        for (line_no, line) in text.lines().enumerate() {
            for hit in private_path_hits(line) {
                leaks.push(format!("{}:{}: '{hit}'", file.display(), line_no + 1));
            }
        }
    }
    assert!(
        leaks.is_empty(),
        "PUBLIC REPO HYGIENE: private local paths found:\n{}",
        leaks.join("\n")
    );
}
