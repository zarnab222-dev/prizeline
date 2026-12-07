# contributing to prizeline

small, checkable PRs are easiest to review: one card, one rules fix with a failing regression test, or one pinned benchmark reproduction. by participating you agree to the [code of conduct](CODE_OF_CONDUCT.md) and [provenance contract](docs/PROVENANCE.md).

## adding a Standard card

1. check existing printings via `cargo run -p prizeline-cli -- export-catalog`.
2. add the canonical printing, reprints, and `define_set!` entry in [`crates/prizeline-cards-standard/src/sets/YYYY-<code>.rs`](crates/prizeline-cards-standard/src/sets/mod.rs) (see [`src/sets/2025-blk.rs`](crates/prizeline-cards-standard/src/sets/2025-blk.rs) and [`src/author.rs`](crates/prizeline-cards-standard/src/author.rs)). cite the exact `SET/NUM` printing and paraphrase the effect in `ruling_ref`.
3. test decklist import (canonical + aliases) and in-game ruling edge cases; never hard-code numeric `CardDefId`s.
4. if a printed rule needs a new engine primitive, add it cleanly to `prizeline-core` + `prizeline-dsl` and test it on `prizeline-cards-micro` first rather than approximating the card.

## rules & measurements

- match local formatting; do not run `cargo fmt --all` on unrelated files.
- any new observation path needs a noninterference test (`clone_with_permuted_hidden`) and a canary leak test.
- benchmarks must follow [docs/BENCHMARKS.md](docs/BENCHMARKS.md) (measurement tag, pinned host/toolchain/commit/seed/command, multi-launch spread).
- CI enforces `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace` (including `ip_firewall` and `workspace_policy`), `soak`, and Miri on `prizeline-ffi`.

contributions are dual-licensed under MIT OR Apache-2.0. report security or provenance issues privately via [SECURITY.md](SECURITY.md).
