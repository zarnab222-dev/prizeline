# contributing to prizeline

small, checkable contributions are easiest to review: one card, one rules bug with a minimal failing test, or one pinned benchmark reproduction. by participating you agree to the [code of conduct](CODE_OF_CONDUCT.md).

## non-negotiable rules

1. **provenance ([docs/PROVENANCE.md](docs/PROVENANCE.md)).** author every rule and card independently from public official rules, rulings, and printed cards. never bring in decompiled game clients, other simulators' source code, card scans/artwork, verbatim card text, or private datasets.
2. **correctness before speed.** never weaken, skip, or ignore conservation, noninterference, oracle, or canary tests. optimizations must clear their pre-registered gate in [docs/BENCHMARKS.md](docs/BENCHMARKS.md).
3. **honest numbers.** label empirical numbers as **measurement**, **prediction**, or **simulation**, and pin CPU, OS, toolchain, commit, seed, and command on every measurement.

## local checks

the workspace uses only the Rust standard library (developed on `rustc 1.100.1`).

```sh
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo test -p prizeline-cards-standard --test ip_firewall
cargo run -p prizeline-cli -- coverage
cargo run --release -p prizeline-cli -- soak --games 20000 --threads 4
cargo +nightly miri test -p prizeline-ffi --lib   # required when touching prizeline-ffi
```

match the formatting around your change; do not run `cargo fmt --all` on unrelated files.

## authoring a Standard card

all real card identifiers live strictly inside [`crates/prizeline-cards-standard`](crates/prizeline-cards-standard) (enforced by `ip_firewall`).

1. **check existing coverage:** run `cargo run -p prizeline-cli -- export-catalog` (Basic Energy imports by name from any set).
2. **add entry + reprints:** add a `StandardCardEntry` to `ENTRIES` in the `src/sets/<code>.rs` module of its canonical printing's set, with `verified(url, note)` — `url` names the exact `SET/NUM` printing, and `note` paraphrases the effect in your own words with any ruling links. add functionally identical reprints to that module's `PRINTING_ALIASES`. a new expansion gets a new module and a row in `SETS` ([`src/sets/mod.rs`](crates/prizeline-cards-standard/src/sets/mod.rs)). see [`src/sets/svi.rs`](crates/prizeline-cards-standard/src/sets/svi.rs) for a compact example and [`src/author.rs`](crates/prizeline-cards-standard/src/author.rs) for builder helpers.
3. **author the effect:** add a match arm keyed by collector number in that module's `author_card` returning a `CardDraft` built with `ProgramBuilder` ([`crates/prizeline-dsl/src/builder.rs`](crates/prizeline-dsl/src/builder.rs)). continuous modifiers go in `CardDraft::passive` (`PassiveEffect`). `verify_program` enforces termination, visibility, and resampling invariants at pool compile time.
4. **test it** (in `src/sets/tests/`, grouped by deck archetype): verify decklist import (canonical + aliases), compiled printed stats, in-game behavior including ruling edge cases, and `verify_invariants()`.
5. **missing primitive?** open an issue citing the rule/ruling instead of adding card-specific hacks in `prizeline-core`. new primitives belong in `prizeline-core` + `prizeline-dsl` and are tested on the synthetic set in `prizeline-cards-micro`.

note: never hard-code numeric `CardDefId`s — definition indices follow the pinned Worlds printings, then set release order; look cards up by `PrintingId`.

## engine, dsl, env, and ffi changes

- open an issue before large refactors or new VM opcodes.
- keep `prizeline-core`, `prizeline-dsl`, `prizeline-env`, `prizeline-ffi`, and `prizeline-cli` free of real card names and franchise terms.
- any new observation path must pass noninterference (`clone_with_permuted_hidden`) and a canary leak test.
- `unsafe` is confined to `prizeline-ffi` and must pass Miri.
- rules-bug fixes include a failing test citing the rule/ruling, the fix, and affected cards.

## reporting a benchmark

include: `kind: measurement`, CPU model/cores, OS, `rustc --version`, clean commit SHA, `--release`, exact command (including `--seed` and `--threads`), raw JSON output, and spread across multiple independent launches.

## pull-request checklist

- [ ] `cargo test --workspace` and `cargo clippy --workspace --all-targets -- -D warnings` pass.
- [ ] no test was weakened, skipped, or ignored.
- [ ] new cards carry `Verified` citations with `SET/NUM`, paraphrased notes, and import/stats/behavior tests; soak smoke passed.
- [ ] zero copied client/simulator code, scans, or verbatim card text; `ip_firewall` passes.
- [ ] `prizeline-ffi` changes pass `cargo +nightly miri test -p prizeline-ffi --lib`.

## licensing & security

contributions are dual-licensed under MIT or Apache-2.0. report security or provenance issues privately via [SECURITY.md](SECURITY.md).
