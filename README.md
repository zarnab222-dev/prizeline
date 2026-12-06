# prizeline

[![license: MIT OR Apache-2.0](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue)](#license-and-provenance)
[![rust: edition 2024](https://img.shields.io/badge/rust-edition%202024-informational)](Cargo.toml)
[![dependencies: none](https://img.shields.io/badge/dependencies-none-informational)](Cargo.toml)
[![status: pre-release](https://img.shields.io/badge/status-pre--release%20v0.1.0--dev-lightgrey)](docs/ROADMAP.md)

a rust rules engine, rl environment, and imperfect-information search toolkit for the competitive pokemon trading card game. every rule and card is authored independently from public rules and printed cards, every card carries a citation, and every optimization has to clear a pre-registered gate before it stays in the tree.

prizeline exists because self-play data is only as good as the rules that produced it. a simulator that quietly leaks hidden cards to a policy, or mis-times one trigger, produces games that are worthless as training data, however fast it runs. so the order of priorities here is fixed: rules fidelity, then information safety, then speed.

> **status at `55b402b` (2026-12-06).** pre-release, building in public. `415` workspace tests pass with `0` clippy warnings (**measurement**, `cargo test --workspace` and `cargo clippy --workspace --all-targets`; host and toolchain pins are in [docs/BENCHMARKS.md](docs/BENCHMARKS.md)). there is no CI yet, so these are local runs. the Standard registry holds `144` card definitions covering `305` printings; `45` of them carry `Verified` provenance status and `99` earlier entries are still flagged `Draft` (see [card status](#card-status)). nothing is published to crates.io yet.

## who this is for

| you are | what you get | where to start |
|---|---|---|
| **a card author** who knows the game and some rust | a typed builder for card effects, a static verifier that rejects unsafe programs, and a soak harness that puts your card into thousands of random games | [contribute a card](#contribute-a-card) |
| **an engine or rl hacker** | a pointer-free `2,816`-byte match state, a vectorized rollout pool with caller-owned buffers, a search pool with common-random-number rollouts, and a C ABI | [architecture](#architecture) |
| **a benchmarker** | deterministic, seeded `soak` and `bench-env` workloads that print one JSON line each, and a protocol for reporting numbers that others can check | [measured results](#measured-results) |

## key properties

- **pointer-free state.** `MatchState` is one `#[repr(C, align(64))]` struct of `2,816` bytes (44 cache lines): no `Vec`, no `HashMap`, no heap pointers. branching in search is an explicit `snapshot()`, a plain copy of the struct. the size is asserted in the test suite, so it cannot drift silently.
- **card effects are verified bytecode, not rust callbacks.** a card's effect is a small program built with `ProgramBuilder` and interpreted by the engine (`60` opcodes; the current Standard pool uses `49` of them across `159` programs). before a program is admitted, a static verifier rejects backward jumps (so every program terminates), out-of-range selections, hidden-zone reads in preconditions, unbalanced hand reveals, and private picks that an opponent could not resample consistently.
- **one information boundary for policies.** observations and legal-action masks are built from what a seat can see: its `PlayerView` (own zones, the public board, public events). noninterference tests resample everything hidden from a seat (`clone_with_permuted_hidden`) and assert the encoded observation is unchanged; canary tests inject deliberate leaks and must be caught. two things sit outside that boundary on purpose and are opt-in: the search pool simulates on full states, and resamples the chooser's hidden information before a step only when the caller sets `honest`; and `ctde_priv` (off by default) packs the opponent's hand and the seat's own prizes for a centralized critic, never for a policy.
- **explicit chance.** the kernel's step boundary is `Decision | Chance | Terminal`. coin flips and shuffles are typed chance nodes, so the puzzle solver can enumerate what a simulator samples (coin flips always, shuffles up to `5,040` distinct orderings; larger shuffles count conservatively as a loss). RNG is counter-based and keyed by `(seed, episode, domain, counter)`.
- **batched runtime, safe rust.** `prizeline-env` (`#![forbid(unsafe_code)]`) runs `N` match slots on `W` persistent workers and writes observations and masks into flat caller-owned buffers. each slot evolves only from its own state and inputs, and a test asserts identical trace hashes at `1`, `8`, and `12` workers.
- **narrow C ABI.** `prizeline-ffi` is the only crate that allows `unsafe`. it exposes opaque handles for a card registry, a vectorized pool, and a search pool, translates panics to status codes, and its `7` unit tests pass under Miri (**measurement** at `55b402b`, recorded in [docs/BENCHMARKS.md](docs/BENCHMARKS.md)).
- **ip firewall by crate boundary.** real card identifiers live only in `prizeline-cards-standard`. a test scans the rust sources of every other crate for registered card names (deliberately exempting Basic Energy names and `Switch`) and franchise terms and fails the suite if one appears. see [docs/PROVENANCE.md](docs/PROVENANCE.md).
- **no third-party crates.** the workspace depends only on the rust standard library.

## quickstart

you need a stable rust toolchain. development and the numbers on this page use `rustc 1.100.1`; older toolchains are untested.

```sh
git clone https://github.com/zarnab222-dev/prizeline
cd prizeline

# full suite: rules, conservation, noninterference, canaries, puzzles, ip firewall
cargo test --workspace

# print the pinned ruleset and state layout
cargo run -p prizeline-cli
# prizeline v0.1 scaffold | ruleset=Standard2026_02 | MatchState=2816 bytes (align=64) | ...

# play 20,000 random legal games across the whole Standard pool, checking
# card conservation and hidden-information noninterference along the way
cargo run --release -p prizeline-cli -- soak --games 20000 --threads 4

# throughput of the vectorized pool on the two pinned tournament decklists
cargo run --release -p prizeline-cli -- bench-env --workload worlds2026 --slots 256 --threads 12 --groups 2 --api fused --obs-mode masked

# every registered printing, as JSON mapping "SET-NUM" to its canonical printing
cargo run -p prizeline-cli -- export-catalog
```

to build the shared library for an external trainer and check the `unsafe` boundary:

```sh
cargo build --release -p prizeline-ffi
cargo +nightly miri test -p prizeline-ffi --lib
```

## architecture

arrows point from a crate to the crates it depends on. the double-bordered box is the only crate allowed to name real cards.

```mermaid
flowchart TD
    cli["prizeline-cli<br/>soak · bench-env · bench-undo · export-catalog"]
    ffi["prizeline-ffi<br/>C ABI (cdylib + rlib)"]
    env["prizeline-env<br/>vectorized pool · observation packer · search pool"]
    standard[["prizeline-cards-standard<br/>real-card registry · decklist import"]]
    micro["prizeline-cards-micro<br/>synthetic card set · reference oracle"]
    dsl["prizeline-dsl<br/>program builder · static verifier · registry · text renderer"]
    core["prizeline-core<br/>MatchState · rules kernel · bytecode interpreter · PlayerView · replay · puzzle solver"]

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

| crate | what it holds | real cards? |
|---|---|---|
| [`prizeline-core`](crates/prizeline-core) | `MatchState`, the rules kernel (`advance`, `legal_actions`, `apply_action`, `apply_chance`), the bytecode interpreter, `PlayerView`, replay and rewind, exact tactical-puzzle solver | no |
| [`prizeline-dsl`](crates/prizeline-dsl) | `ProgramBuilder`, the static admission verifier, `ProgramRegistry` with opcode-saturation telemetry, card text rendered from programs | no |
| [`prizeline-cards-micro`](crates/prizeline-cards-micro) | an invented card set small enough to check exhaustively, a slow independent reference oracle, `10` tactical puzzle tests | no |
| [`prizeline-cards-standard`](crates/prizeline-cards-standard) | the Standard registry (`144` definitions, `305` printings), Limitless / PTCGL decklist parsing and deck-construction validation, `12` tactical puzzle tests on real lists | **yes, only here** |
| [`prizeline-env`](crates/prizeline-env) | `VecEnvPool`, `ObsPacker`, `SearchPool`, action adapters; `#![forbid(unsafe_code)]` | no |
| [`prizeline-ffi`](crates/prizeline-ffi) | `extern "C"` entry points over the registry, pool, and search pool | no |
| [`prizeline-cli`](crates/prizeline-cli) | `soak`, `bench-env`, `bench-undo`, `export-catalog` | no |

one step of a match, as every consumer sees it:

1. `advance()` runs the kernel until it needs something and returns `Decision { chooser }`, `Chance { spec, outcomes }`, or `Terminal { outcome }`.
2. on `Decision`, the chooser gets a `PlayerView` and a list of legal actions, and answers with `apply_action`.
3. on `Chance`, a simulator samples an outcome from the keyed RNG and a solver enumerates them; both call `apply_chance`.
4. card programs run inside the kernel. they can suspend at a choice and resume later, and the suspended state lives inside `MatchState`, so a snapshot taken mid-effect is complete.

[docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) has the state layout and the reasoning behind it. it began as the design specification, so parts of it describe intent; where it and the code disagree, the code and its tests win.

## measured results

everything in this table is a **measurement** recorded in [docs/BENCHMARKS.md](docs/BENCHMARKS.md) with the full protocol. all rows share one host: AMD Ryzen 7 5800X (8C/16T), Windows 11 Pro N `10.0.26300`, `rustc 1.100.1`, `--release`, `RulesetVersion::Standard2026_02`. each row was taken at the commit shown, which is older than the current tree; none has been re-run at `55b402b`. the last column gives the CLI invocation with the recorded parameters (prefix it with `cargo run --release -p prizeline-cli --`).

| workload | result | pins | command |
|---|---|---|---|
| random-play soak over the whole Standard pool | `1,000,000` games in `34.94 s` (`28,624` games/s, `4.775M` decisions/s); `6.70M` conservation and topology checks and `9,968` noninterference checks with `0` failures; `144/144` definitions exercised | commit `7dedde7`, `12` threads, seed `20261206` | `soak --corpus standard-all --games 1000000 --threads 12 --seed 20261206 --decision-limit 512 --verify-every 32 --noninterference-every 1000` |
| vectorized pool, two pinned tournament lists, random legal policy, masked observations | `187,289` decisions/s (1 group, split API) and `229,687` decisions/s (2 groups, fused API); identical trace hash across configurations | commit `c9f07b9`, `256` slots, `12` threads, seed `202602`, `3.0 s` per variant | `bench-env --workload worlds2026 --slots 256 --threads 12 --groups 2 --api fused --obs-mode masked --seconds 3` (the 2-group fused figure; use `--groups 1 --api split` for the other) |
| single-core search branching by snapshot restore | `~7.0M–7.7M` decisions/s on the synthetic set, `~3.0M–3.7M` on the tournament pair | commit `274a9a6`, seed `202602`, one core pinned from outside the process, release profile then built with `panic = "abort"` (the workspace now uses `unwind`) | `bench-undo` (long: three serial launches of `10` windows of `30 s`; prints text, not JSON) |

the pool workload is deterministic: at `55b402b` it still prints the recorded 8-tick trace hash `41fe4e39897de30e`, which is a quick way to confirm you are running the same workload before comparing throughput.

two things these numbers do not say. the soak and pool rows use random legal policies, so they measure the engine and say nothing about playing strength — and the two policies are not identical: the soak samples uniformly over native legal actions, whereas the pool samples uniformly over visible policy columns (collapsing multiple retreat targets into one initial retreat column). and the `bench-undo` gate (keep an undo journal only if it beats snapshots by `20%`) is still formally open: two of three planned launches completed, and snapshots remain the interim choice.

`docs/BENCHMARKS.md` also records an end-to-end comparison against an out-of-repo PyTorch trainer on an RTX 3080 (`2.110×` paired geometric-mean speedup in learner decisions per second over that trainer's reference backend, 95% CI `[2.080, 2.142]`, three paired launches, with `1,152` slots against the baseline's `256`). that trainer is not part of this repository, so the result cannot be reproduced from here; read it as the author's measurement and see the document for its caveats.

**not yet measured** (planned, see [docs/ROADMAP.md](docs/ROADMAP.md)): in-process rust league throughput, exact exploitability on the synthetic set cross-checked against OpenSpiel, and the fraction of recent tournament decklists that import and run end to end.

## card status

- **what is covered.** `144` card definitions (`139` distinct names) and `305` printings, including reprint aliases. the two 2026 World Championships Masters finals lists are pinned under [`crates/prizeline-cards-standard/decks`](crates/prizeline-cards-standard/decks) and play end to end.
- **what "verified" means here.** every definition passes the static program verifier and has a citation naming its printing; that is enforced by tests. separately, each entry has a provenance status. the `45` entries in the newer `tier2*` shards are `Verified`, and each of those shards has a test asserting the status and the citation alongside tests of the compiled cards. the `99` entries in earlier shards are still `Draft`. the citation format is not yet uniform across shards, and import does not filter on status. promoting `Draft` entries is open work.
- **what is not covered.** every other card. how much of real tournament play the current pool covers has not been measured yet. if a decklist names an unsupported printing, import fails with `unsupported printing: <name> (<set> <number>)` instead of guessing — except recognized Basic Energy names, which import regardless of set and collector number.

## contribute a card

a card whose mechanics already exist as builder operations is a small, self-contained change, all inside `crates/prizeline-cards-standard`:

1. **check it is new.** `cargo run -p prizeline-cli -- export-catalog` lists every registered printing.
2. **add the registry entry.** a `StandardCardEntry` with the printing's `(set, collector_number)`, its stats, and a `verified(source, note)` citation written in your own words.
3. **add the effect.** one match arm in the shard's `author_card` that returns a `CardDraft`, using `ProgramBuilder` operations such as `draw`, `pick_from_zone`, `deal_active_damage`, or `coin_flip`.
4. **add a test** that plays the card and checks the outcome against the printed card and any ruling you cite.
5. **run the gates.** `cargo test --workspace`, `cargo clippy --workspace --all-targets`, and a soak smoke run.

[CONTRIBUTING.md](CONTRIBUTING.md) walks through each step with code. the one rule with no exceptions: write from the printed card and public rules, cite them, and never paste card text, card images, or anything taken from another simulator or a proprietary client.

other good places to start:

- **promote a `Draft` card to `Verified`** by adding a direct citation and a behavior test.
- **add a tactical puzzle** with a proven answer, in the style of the existing puzzle tests.
- **reproduce a benchmark** on your hardware and report it with the pins the protocol asks for.
- **report a rules bug.** a seed, a decklist pair, and the rule or ruling the engine got wrong is the most useful issue this project can receive.

## documentation

| document | contents |
|---|---|
| [CONTRIBUTING.md](CONTRIBUTING.md) | setup, the card-authoring walkthrough, engine and benchmark contributions, the pull-request checklist |
| [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) | state layout, the `advance` boundary, the effect VM, the information boundary, replay and puzzles |
| [docs/BENCHMARKS.md](docs/BENCHMARKS.md) | recorded measurements, correctness gates, and the pre-registered keep-or-prune rule for each optimization. the gate tables describe the intended protocol; some of it (CI, `loom`, `shuttle`) is not set up yet |
| [docs/PROVENANCE.md](docs/PROVENANCE.md) | the independent-authoring contract, the author's disclosure, and the crate-boundary ip firewall |
| [docs/ROADMAP.md](docs/ROADMAP.md) | milestones v0.1 to v0.4 and the locked owner decisions |
| [docs/reviews](docs/reviews) | dated design reviews the roadmap was synthesized from |
| [SECURITY.md](SECURITY.md) | how to report a vulnerability or a provenance problem privately |
| [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md) | how we treat each other |

## license and provenance

code in this repository is dual-licensed under [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), at your option. unless you state otherwise, any contribution you intentionally submit for inclusion is dual-licensed the same way, with no additional terms.

prizeline is an independent project. it is not affiliated with, endorsed by, or sponsored by Nintendo, Creatures Inc., GAME FREAK inc., or The Pokémon Company, and it distributes no card images, artwork, or official card text. real names (of cards, and in some tests of their attacks and abilities) are confined to `prizeline-cards-standard`, where they identify printings so that public decklists can be imported; the text shown for a card is generated from its program. [docs/PROVENANCE.md](docs/PROVENANCE.md) states the sourcing rules and is candid about their limits. it is an engineering contract, not legal advice.
