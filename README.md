# prizeline

[![license: MIT OR Apache-2.0](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue)](#license-and-provenance)
[![rust: edition 2024](https://img.shields.io/badge/rust-edition%202024-informational)](Cargo.toml)
[![dependencies: none](https://img.shields.io/badge/dependencies-none-informational)](Cargo.toml)
[![status: pre-release](https://img.shields.io/badge/status-pre--release%20v0.1.0--dev-lightgrey)](docs/ROADMAP.md)

a zero-dependency Rust rules engine, vectorized RL environment, and imperfect-information search toolkit for the competitive Pokémon Trading Card Game. every rule and card is authored independently from public rules and printed cards, every card carries a citation, and every optimization must clear a pre-registered gate before staying in the tree.

priority order: **rules fidelity, then information safety, then speed.**

> **status at `a70c11b` (2026-12-06).** pre-release, building in public. `1,032` workspace tests pass across `18` test binaries with `0` clippy warnings (`cargo test --workspace` and `cargo clippy --workspace --all-targets -- -D warnings`, **measurement**, local run; CI workflow in [.github/workflows/ci.yml](.github/workflows/ci.yml)). the Standard registry holds **`458` card definitions** (`434` distinct names) covering **`856` printings** (`359` `Verified`, `99` `Draft`), compiled into `568` verified programs using `95` of `100` VM opcodes (see [card coverage](#card-coverage)). nothing is published to crates.io yet.

## card coverage

live registry inventory is machine-checkable via `cargo run -p prizeline-cli -- coverage` (**measurement** at `a70c11b`):

| metric | count | notes |
|---|---:|---|
| **canonical definitions** | `458` | `434` distinct names (`295` Pokémon, `139` Trainers, `24` Energy) |
| **supported printings** | `856` | canonical printings + reprint aliases (Basic Energy also imports by name from any set) |
| **provenance status** | `359` `Verified` / `99` `Draft` | every entry passes static verification and carries a `SET/NUM` citation; `workspace_policy` caps legacy `Draft` entries at `<= 99` |
| **verified bytecode programs** | `568` | exercises `95 / 100` VM opcodes |

**by set (canonical definitions, organized in [`crates/prizeline-cards-standard/src/sets/`](crates/prizeline-cards-standard/src/sets) as `YYYY-<code>.rs`):** `TWM` `51`, `DRI` `48`, `MEG` `46`, `JTG` `38`, `ASC` `33`, `SSP` `32`, `POR` `31`, `TEF` `28`, `PBL` `25`, `PFL` `24`, `CRI` `21`, `SCR` `20`, `PRE` `15`, `DLR` `11`, `SFA` `11`, `MEE` `8`, `WHT` `5`, `30C` `4`, `BLK` `3`, `SVI` `2`, `MEP` `1`, `SVP` `1`.

**2026 Standard tournament-pool progress (measurement, external 147-deck / 453-card Limitless-weighted pool):**
- **unique pool cards covered:** `453 / 453` (**`100.00%`**; `0` missing; `5` additional canonical definitions are out-of-pool pre-evolutions)
- **deck-slot coverage:** `8,820 / 8,820` unweighted slots (**`100.00%`**), **`100.00%`** weighted by Limitless meta points
- **complete playable decklists:** `147 / 147` (**`100.00%`**) covering **`100.00%`** (`9,108.0 / 9,108.0`) of Limitless meta points across `98 / 98` archetype families
- the two pinned 2026 World Championships Masters Finals lists under [`crates/prizeline-cards-standard/decks`](crates/prizeline-cards-standard/decks) import and play end to end. the broader 147-deck Limitless pool lives outside this repository, so treat the tournament-pool percentages above as author measurements. unsupported printings fail import explicitly rather than guessing.

## key properties

- **pointer-free state.** `MatchState` is a single `#[repr(C, align(64))]` struct of `2,816` bytes (44 cache lines) with no heap pointers; branching is an explicit `.snapshot()`.
- **verified bytecode effects.** card effects are built with `ProgramBuilder` and statically checked (`verify_program`) for termination, valid selection bounds, no hidden-zone precondition reads, balanced hand reveals, and opponent-resamplable private picks.
- **strict information boundary.** observations and legal-action masks read only `PlayerView` / `VisibleCardRefs`. noninterference tests resample hidden zones (`clone_with_permuted_hidden`) and assert identical encodings; canary tests inject deliberate leaks and must fail. full-state simulation (`SearchPool`) and `ctde_priv` centralized-critic bags are explicit opt-ins.
- **explicit chance.** `advance()` stops at `Decision | Chance | Terminal`; simulators sample via counter-based RNG `(seed, episode, domain, counter)` and solvers enumerate the exact same chance nodes.
- **safe batched runtime & narrow C ABI.** `prizeline-env` (`#![forbid(unsafe_code)]`) runs `N` match slots across `W` workers into flat caller-owned buffers with identical trace hashes across `1`, `8`, and `12` workers. `prizeline-ffi` is the only crate allowing `unsafe` and passes Miri (**measurement**, [docs/BENCHMARKS.md](docs/BENCHMARKS.md)).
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

# build C ABI shared library and check unsafe boundary under Miri
cargo build --release -p prizeline-ffi
cargo +nightly miri test -p prizeline-ffi --lib
```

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
| [`prizeline-cards-standard`](crates/prizeline-cards-standard) | Standard registry (`458` definitions, `856` printings across `sets/YYYY-<code>.rs`), Limitless/PTCGL decklist parser & validator, `12` Worlds 2026 tactical puzzles, IP firewall & workspace policy | **yes, only here** |
| [`prizeline-env`](crates/prizeline-env) | `VecEnvPool`, `ObsPacker`, `SearchPool`, action adapters (`#![forbid(unsafe_code)]`) | no |
| [`prizeline-ffi`](crates/prizeline-ffi) | `extern "C"` handles for registry, vectorized pool, and search pool | no |
| [`prizeline-cli`](crates/prizeline-cli) | `soak`, `bench-env`, `bench-search`, `coverage`, `export-catalog` | no |

## measured results

every row is a **measurement** pinned in [docs/BENCHMARKS.md](docs/BENCHMARKS.md) on one host (AMD Ryzen 7 5800X, Windows 11 Pro N `10.0.26300`, `rustc 1.100.1`, `--release`, `RulesetVersion::Standard2026_02`).

| workload | result | pins | command (`cargo run --release -p prizeline-cli -- ...`) |
|---|---|---|---|
| random-play soak over full 2026 Standard pool | `1,000,000` games in `126.57 s` (`7,901` games/s, `1.336M` dec/s, alongside background GPU load); `6.77M` invariant checks & `30,176` noninterference checks, `0` failures/leaks; **`458/458`** defs exercised | `a70c11b`, `8` threads, seed `20261206` | `soak --corpus standard-all --games 1000000 --threads 8 --seed 20261206 --decision-limit 512 --verify-every 32 --noninterference-every 1000` |
| vectorized pool, Worlds 2026 Finals, random masked policy | `187,289` dec/s (`groups=1, split`) · `229,687` dec/s (`groups=2, fused`); identical trace hash `41fe4e39897de30e` | `c9f07b9`, `256` slots, `12` threads, seed `202602`, `3.0 s` | `bench-env --workload worlds2026 --slots 256 --threads 12 --groups 2 --api fused --obs-mode masked --seconds 3` |
| single-core snapshot restore vs undo journal | `~7.0M–7.7M` dec/s (micro), `~3.0M–3.7M` dec/s (Worlds Finals); snapshots retained pending 3rd launch | `274a9a6`, seed `202602`, 1 pinned core | `bench-undo` (removed after the gate; run at `274a9a6`) |

[docs/BENCHMARKS.md](docs/BENCHMARKS.md) also records an external RTX 3080 PyTorch PPO comparison (`2.110×` paired gmean speedup in learner decisions/s, 95% CI `[2.080, 2.142]`, `1,152` vs `256` slots; out-of-repo trainer, author measurement).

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
