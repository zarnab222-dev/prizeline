# prizeline

[![license: MIT OR Apache-2.0](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue)](#license-and-provenance)
[![rust: edition 2024](https://img.shields.io/badge/rust-edition%202024-informational)](Cargo.toml)
[![dependencies: none](https://img.shields.io/badge/dependencies-none-informational)](Cargo.toml)
[![status: pre-release](https://img.shields.io/badge/status-pre--release%20v0.1.0--dev-lightgrey)](docs/ROADMAP.md)

a zero-dependency Rust rules engine, vectorized RL environment, and imperfect-information search toolkit for the competitive Pokémon Trading Card Game. every rule and card is authored independently from public rules and printed cards, every card carries a citation, and every optimization must clear a pre-registered gate before staying in the tree.

priority order: **rules fidelity, then information safety, then speed.**

> **pre-release · 12 December 2026.** [C header](include/prizeline.h) · [linked consumer](crates/prizeline-ffi/tests/consumer.c) · [benchmarks and gates](docs/BENCHMARKS.md). existing constructors retain v1 observations and rules. select v2 explicitly for a new training cohort.

## card coverage

**measurement** at `d38780f` using `cargo run --release -p prizeline-cli -- coverage` on the built-in Standard registry.

| metric | count | notes |
|---|---:|---|
| **canonical definitions** | `480` | `453` distinct names across `314` Pokémon, `142` Trainers and `24` Energy definitions |
| **supported printings** | `907` | distinct registry keys, including reprints. the Basic Energy fallback by name is excluded |
| **provenance status** | `401` `Verified` / `79` `Draft` | both can enter a game. status tracks author review and citations |
| **verified bytecode programs** | `604` | exercises `96 / 101` VM opcodes |

the two [2026 Worlds Masters Finals lists](crates/prizeline-cards-standard/decks) import and play end to end. [set modules](crates/prizeline-cards-standard/src/sets/) define the catalog. a successful lookup establishes the printing the engine will use. a separate rules fixture must check its behavior.

## key properties

- **pointer-free state.** `MatchState` is a single `#[repr(C, align(64))]` struct of `2,816` bytes (44 cache lines) with no heap pointers; branching is an explicit `.snapshot()`.
- **verified bytecode effects.** card effects are built with `ProgramBuilder` and statically checked (`verify_program`) for termination, valid selection bounds, no hidden-zone precondition reads, balanced hand reveals, and opponent-resamplable private picks.
- **strict information boundary.** observations and legal-action masks read only `PlayerView` / `VisibleCardRefs`. noninterference tests resample hidden zones (`clone_with_permuted_hidden`) and assert identical encodings; canary tests inject deliberate leaks and must fail. full-state simulation (`SearchPool`) and `ctde_priv` centralized-critic bags are explicit opt-ins.
- **explicit chance.** `advance()` stops at `Decision | Chance | Terminal`; simulators sample via counter-based RNG `(seed, episode, domain, counter)` and solvers enumerate the exact same chance nodes.
- **batched runtime.** `prizeline-env` shares admitted rules across slots and keeps physical decks, RNG streams and mutable state separate. only `prizeline-ffi` permits `unsafe`.
- **crate-boundary ip firewall.** real card names live only inside `prizeline-cards-standard`; `ip_firewall` scans all other crates and fails on any leak.

## quickstart

requires a stable Rust toolchain (`rustc 1.100.1`; zero external crate dependencies):

```sh
git clone https://github.com/zarnab222-dev/prizeline
cd prizeline

# full suite: rules, conservation, noninterference, canaries, puzzles, ip firewall
cargo test --workspace

# ruleset, MatchState layout, and opcode count
cargo run -p prizeline-cli

# machine-readable Standard card-coverage summary
cargo run -p prizeline-cli -- coverage

# JSON map of every supported printing ("SET-NUM" -> canonical "SET-NUM")
cargo run -p prizeline-cli -- export-catalog

# 20,000 random legal games with conservation and noninterference checks
cargo run --release -p prizeline-cli -- soak --games 20000 --threads 4

# vectorized pool throughput on the pinned Worlds 2026 Finals pair
cargo run --release -p prizeline-cli -- bench-env --workload worlds2026 --slots 256 --threads 12 --groups 2 --api fused --obs-mode masked

# keep those decks and load the full Standard registry for continuous refill
cargo run --release -p prizeline-cli -- bench-env --workload worlds2026-full --slots 256 --threads 8 --groups 1 --api split --obs-mode masked --seconds 30 --seed 202602

# build C ABI shared library and check unsafe boundary under Miri
cargo build --release -p prizeline-ffi
cargo +nightly miri test -p prizeline-ffi --lib
```

## training and search consumers

the [C11/C++ header](include/prizeline.h) and [linked example](crates/prizeline-ffi/tests/consumer.c) define the buffer contract. ABI version 2 supports both simulation versions.

- **existing runs** use `*_create` or `*_create_scaled`. to isolate the search decision clock, pair a v1 pool with `PRIZELINE_SEARCH_LEGACY_EPISODE_CLOCK`. a schema with no `ReadoutDecisionIndex` slot receives the corrected index in metadata only.
- **new runs** can select `PRIZELINE_V2` on both versioned constructors. Items and Supporters stay public until their effects finish. the spectator JSON reports the source and seat in `resolvingTrainer` while the card is in play. printed Ability presence, critic printing ids and search decision counts change. keep checkpoint versions separate. record artifact, card map and schema hashes alongside `prizeline_pool_info` and `prizeline_search_info`. handle fingerprints compare configurations within a build.
- **delivery** is independent of rules. one group can fuse step and encode with group `-1`. optional ticketed delivery groups ready rows by frozen policy. keep the privileged bags and spectator snapshot away from actor inputs. submit once per ticket. release its host buffer only after the final transfer finishes. on a short wait output, keep the returned finishes and retry encode only. on worker failure, discard the affected rollout and reset every slot in that group.
- **Rust migration** — `MatchSpec` shares registry fields through `Arc`. borrow them or clone to take ownership. struct literals for `PlayerView` and `VisibleCardRefs` now include `resolving_trainer`, and exhaustive zone matches must handle `Zone::Resolving`.

## architecture

arrows point from a crate to its dependencies; the double-bordered crate is the only one permitted to name real cards.

```mermaid
flowchart TD
    cli["prizeline-cli<br/>soak · bench-env · bench-search · coverage · export-catalog"]
    ffi["prizeline-ffi<br/>C ABI (cdylib + rlib)"]
    env["prizeline-env<br/>vectorized pool · observation packer · search pool"]
    standard[["prizeline-cards-standard<br/>real-card registry · decklist import"]]
    micro["prizeline-cards-micro<br/>synthetic card set · reference oracle"]
    dsl["prizeline-dsl<br/>program builder · static verifier · registry · text renderer"]
    core["prizeline-core<br/>MatchState · rules kernel · bytecode VM · PlayerView · replay · puzzle solver"]

    cli --> env
    cli --> standard
    cli --> micro
    cli --> core
    ffi --> env
    ffi --> standard
    ffi --> core
    env --> core
    standard --> dsl
    standard --> core
    micro --> dsl
    micro --> core
    dsl --> core
```

| crate | contents | real cards? |
|---|---|---|
| [`prizeline-core`](crates/prizeline-core) | `MatchState`, rules kernel (`advance`, `legal_actions`, `apply_action`, `apply_chance`), bytecode VM, `PlayerView`, replay/rewind, exact puzzle solver | no |
| [`prizeline-dsl`](crates/prizeline-dsl) | `ProgramBuilder`, static admission verifier, `ProgramRegistry` + opcode saturation, IR text renderer | no |
| [`prizeline-cards-micro`](crates/prizeline-cards-micro) | synthetic card set, slow independent reference oracle, `10` tactical puzzles | no |
| [`prizeline-cards-standard`](crates/prizeline-cards-standard) | Standard registry (`sets/YYYY-<code>.rs`; live counts via `coverage`), Limitless/PTCGL decklist parser & validator, `12` Worlds 2026 tactical puzzles, IP firewall & workspace policy | **yes, only here** |
| [`prizeline-env`](crates/prizeline-env) | `VecEnvPool`, `ObsPacker`, `SearchPool`, action adapters (`#![forbid(unsafe_code)]`) | no |
| [`prizeline-ffi`](crates/prizeline-ffi) | `extern "C"` handles for registry, vectorized pool, and search pool | no |
| [`prizeline-cli`](crates/prizeline-cli) | `soak`, `bench-env`, `bench-search`, `coverage`, `export-catalog` | no |

## measured results

every row is a **measurement** pinned in [docs/BENCHMARKS.md](docs/BENCHMARKS.md) on one host (AMD Ryzen 7 5800X, Windows 11 Pro N `10.0.26300`, `rustc 1.100.1`, `--release`, `RulesetVersion::Standard2026_02`).

| workload | result | pins | command (`cargo run --release -p prizeline-cli -- ...`) |
|---|---|---|---|
| random-play soak over full 2026 Standard pool | `1,000,000` games in `126.57 s` (`7,901` games/s, `1.336M` dec/s, alongside background GPU load); `6.77M` invariant checks & `30,176` noninterference checks, `0` failures/leaks; **`458/458`** defs exercised | `a70c11b`, `8` threads, seed `20261206` | `soak --corpus standard-all --games 1000000 --threads 8 --seed 20261206 --decision-limit 512 --verify-every 32 --noninterference-every 1000` |
| masked Finals play with all 480 Standard definitions loaded, split API | 218,474 → 293,699 decisions/s, **1.344×** [1.336, 1.354] in a supplemental comparison | `2334ad2` → `d38780f`, 8 workers, seed 202602, 10 pairs | `bench-env --workload worlds2026-full --slots 256 --threads 8 --groups 1 --api split --obs-mode masked --seconds 30 --seed 202602` (workload option added in `b61cd7d`) |
| masked Finals play with the 42-definition registry, split → fused | 301,445 → 313,850 decisions/s, **1.041×** [1.037, 1.045] | `d38780f`, 8 workers, seed 202602, 10 pairs | `bench-env --workload worlds2026 --slots 256 --threads 8 --groups 1 --api fused --obs-mode masked --seconds 30 --seed 202602` |
| single-core snapshot restore vs undo journal | `~7.0M–7.7M` dec/s (micro), `~3.0M–3.7M` dec/s (Worlds Finals); snapshots retained after two complete launches | `274a9a6`, seed `202602`, 1 pinned core | `bench-undo` (removed after the gate; run at `274a9a6`) |

the [historical RTX 3080 comparison](docs/BENCHMARKS.md) measured a `2.110×` learner rate ratio across three paired launches. it changed slot count, trainer settings and backend together. the [current CPU results](docs/BENCHMARKS.md#paired-cpu-results) include 95% paired bootstrap intervals, the false positive in the first A/A check and [raw launch data](docs/bench-rl-20261212.csv). GPU and learner throughput remain unmeasured for this change.

## documentation

| document | contents |
|---|---|
| [CONTRIBUTING.md](CONTRIBUTING.md) | local checks, Standard card authoring, engine/FFI rules, PR checklist |
| [docs/BENCHMARKS.md](docs/BENCHMARKS.md) | pinned measurements, correctness gates, and optimization keep/prune rules |
| [docs/PROVENANCE.md](docs/PROVENANCE.md) | independent-authoring contract, author disclosure, crate-boundary IP firewall |
| [docs/ROADMAP.md](docs/ROADMAP.md) | locked scope decisions and v0.1–v0.4 milestones |
| [SECURITY.md](SECURITY.md) | private reporting for security or provenance issues |
| [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md) | community standards |

## license and provenance

dual-licensed under [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), at your option.

prizeline is an independent project unaffiliated with Nintendo, Creatures Inc., GAME FREAK inc., or The Pokémon Company. it distributes no card images, artwork, or official card text; display text is rendered from compiled IR, and real card names are confined to `prizeline-cards-standard`. see [docs/PROVENANCE.md](docs/PROVENANCE.md) (engineering contract, not legal advice).
