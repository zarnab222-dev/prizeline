# provenance and ip firewall

this document defines the intellectual-property, licensing, and sourcing boundaries for `prizeline`. this is an engineering provenance contract, not legal advice.

## 1. disclosure and independent-authoring standard

the repository author previously inspected decompiled third-party simulator artifacts (`MatchLogic.dll`) and AGPL simulator code (`deckpal`) in separate private research repositories (`tcg-autoresearch`, `rocket-labs`). accordingly, `prizeline` **does not** claim a legally isolated "Chinese-wall clean room."

instead, `prizeline` enforces a strict **independent-authoring and zero-copy provenance contract**:

1. **allowed primary sources only:** every rule, timing window, and card effect is authored independently from:
   - official public Pokemon TCG rulebooks and tournament rules (pinned by revision, starting with the February 2026 rules update),
   - official public rulings / Compendium entries,
   - printed cards and observable public tournament play.
2. **mandatory ruling citations:** every non-trivial kernel mechanic, regression fixture, and real card definition must carry a `ruling_ref` pointing to its public rule or ruling source.
3. **strictly prohibited material:**
   - zero decompiled C#/IL code, proprietary `$type` AST schemas, or enum numbering copied from `MatchLogic.dll` or any proprietary client,
   - zero AGPL or third-party simulator source copied from `deckpal`, `ryuu-play`, `twinleaf`, or `cabt`,
   - zero copyrighted card scans, artwork, logos, or verbatim marketing/rules prose (UI/CLI card descriptions are auto-rendered from the typed effect IR),
   - zero proprietary binaries, model weights, or private dataset paths.
4. **agent context hygiene:** coding agents working in `prizeline` must not be given other simulators' source files or decompiled dumps in context.

## 2. crate-boundary ip firewall

| crate | allowed content | license |
|---|---|---|
| `prizeline-core` | generic game-state engine, rules FSM, bytecode interpreter, `PlayerView`, replay/rewind — **zero franchise names or real cards** | MIT / Apache-2.0 |
| `prizeline-dsl` | typed effect IR, program builder, static validator, text renderer — **zero real cards** | MIT / Apache-2.0 |
| `prizeline-cards-micro` | synthetic Tier 0a/0b card set (original invented names/mechanics) | MIT / Apache-2.0 |
| `prizeline-env`, `prizeline-ffi`, `prizeline-cli` (and future `infoset`, `prizeline-belief`, `prizeline-wasm`) | generic tooling, RL runtime, C ABI, solvers, search, typographic viewer | MIT / Apache-2.0 |
| `prizeline-cards-standard` | nominative card identifiers `(set, collector_number)` for Limitless/PTCGL decklist import + independently authored IR effects + `ruling_ref` citations | separable crate / repository |

keeping real-card data isolated inside `prizeline-cards-standard` ensures the flagship engine, RL runtime, and imperfect-information solver crates remain completely self-contained and redistributable regardless of any future card-data policy changes.

## 3. enforcement and reporting

- **mechanical check:** `cargo test -p prizeline-cards-standard --test ip_firewall` scans the rust sources of every other crate for registered card names and a short list of franchise terms (under case, accent, camelCase, and snake_case normalization), and scans tracked text files across `crates/`, `docs/`, `.github/`, and root `.md`/`.toml` files for private local filesystem paths. it runs in CI as part of `cargo test --workspace`. it cannot catch a card name that is not yet in the registry, so it supplements review and does not replace it.
- **contributors:** the sourcing rules above apply to every pull request; [CONTRIBUTING.md](../CONTRIBUTING.md) turns them into a checklist.
- **reporting:** if you believe the repository contains material that breaks this contract, report it privately as described in [SECURITY.md](../SECURITY.md) so that a public issue does not spread the material further.
