# prizeline

clean-room, cpu-bound rust engine, rl runtime, and imperfect-information search toolkit for competitive pokemon tcg — engineered for verifiable rules fidelity, zero-allocation branching, and hardware-profiled throughput.

> **status (2026-12-06):** v0.2 rules kernel (`2,816 B` `MatchState`, `53`-opcode bytecode VM), **`144`** verified 2026 Standard cards (**`305`** printings), `10` proven tactical puzzles, `1,000,000`-game full-pool CPU fuzz soak (`0` panics / `0` leaks), pure-Rust vectorized rollout/search pool (`prizeline-env`, `#![forbid(unsafe_code)]`), and Miri-verified thin C ABI (`prizeline-ffi`, `7/7` Miri tests). `403` workspace tests pass with `0` clippy warnings.

## headline benchmarks (**measurement**, 2026-12-06)

pinned host: AMD Ryzen 7 5800X (8C/16T) + NVIDIA GeForce RTX 3080 `10 GiB` (driver `621.14`), Windows 11 Pro N `10.0.26300`, `rustc 1.100.1`, `RulesetVersion::Standard2026_02`. full protocols, per-arm tables, keep/prune verdicts, and caveats live in [docs/BENCHMARKS.md](docs/BENCHMARKS.md).

| workload | measured result (**measurement**) | command / receipt |
|---|---|---|
| single-core tree branching (`SnapshotRestore`, Tier 0a micro / Worlds 2026 Finals) | `~7.0M–7.7M` / `~3.0M–3.7M` dec/s (`~126–146` / `~240–322 ns/edge`, `274a9a6`) | `cargo run --release -p prizeline-cli -- bench-undo` |
| `1M`-game full-pool CPU fuzz soak (`standard-all`, `144/144` cards exercised, `12` threads) | **`1,000,000` games in `34.94s`** (**`28,624` games/s**, **`4.775M` dec/s**, `6.70M` invariant checks, `9,968` 2-seat noninterference checks, **`0` errors**, `7dedde7`) | `cargo run --release -p prizeline-cli -- soak --corpus standard-all --games 1000000 --threads 12 --seed 20261206` |
| pure-Rust vectorized pool (`256` slots, `12` threads, `ServedLiveMasked`, Worlds 2026 Finals) | `187,289` dec/s (`1g` split) · **`229,687` dec/s** (`2g` fused, `+22.8%`, `1,111.5` games/s, trace `41fe4e39897de30e`, `c9f07b9`) | `cargo run --release -p prizeline-cli -- bench-env --workload worlds2026 --slots 256 --threads 12 --groups 2 --api fused --obs-mode masked` |
| external PyTorch RL rollout (`N=512`, `t=8`, RTX 3080, 8-deck Standard pool, both seats) | **`13,442–13,719` dec/s** (`+34.4%` to `+37.2%` vs `10,001` C++ reference; `step=2.1%`, `mask=0.3%`, `inf=81.3%`) | [docs/BENCHMARKS.md](docs/BENCHMARKS.md) |
| external PyTorch end-to-end PPO (unbiased 1-cohort `--cohort-drain`, `S2` `N=1,152`, RTX 3080 `bf16`) | **`3,072` vs `1,456` learner dec/s** -> **`2.110×`** paired gmean (`95% CI [2.080, 2.142]`, pooled **`2.109×`**, `12/12` 1-cohort, `0` unfinished, `3.74 GiB` board VRAM) | 3 paired launches (`seed=20261206`, DLL `1ecf2d2`) |
| external PyTorch end-to-end PPO (`--no-cohort-drain`, parked diagnostic) | **`3,694` vs `1,785` learner dec/s** -> **`2.069×`** paired gmean (`95% CI [2.059, 2.078]`, pooled `2.069×`; parked due to length truncation bias) | 3 paired launches (`seed=20261206`, DLL `1ecf2d2`) |
| observation mask parity (`ObsMode::ServedLiveMasked` vs reference Python live mask) | **`0/21`** differing 4-slot batches across all `26` tensors (CPU, CUDA, fused CUDA); **`0/2,400`** differing arrays across 8 deck pairs (`19,133` decisions) | `cargo test -p prizeline-env --test served_mask` |
| proven tactical puzzles / Standard card registry / FFI Miri | **`10/10`** puzzles · **`144`** verified cards (**`305`** printings) · **`7/7`** Miri checks · **`403`** workspace tests | `cargo test --workspace` |

### still unmeasured (planned milestones)
- **in-process Rust FP32/INT8 league throughput (`bench-league`):** unmeasured (v0.2+).
- **Tier 0a exact `NashConv` vs OpenSpiel (`solve-micro`):** unmeasured (v0.3).
- **trailing-90-day Limitless top-cut full-list coverage curve (`coverage-report`):** unmeasured (v0.4).

## design principles

- **100% rust core, zero python required:** core engine, DSL/VM, vectorized rollout/search pool, and CLI are pure Rust (`#![forbid(unsafe_code)]` in `prizeline-env`; `unsafe_code = "deny"` in core). external callers bind through an optional Miri-verified thin C ABI (`prizeline-ffi`) without pulling Python into this repository.
- **rules correctness before speed:** independent slow reference oracle, 120-card conservation, `PlayerView` noninterference, and canary leak-injection tests gate every optimization.
- **ip firewall by crate boundary:** `prizeline-core`, `prizeline-dsl`, `prizeline-cards-micro`, `prizeline-env`, `prizeline-ffi`, and `prizeline-cli` contain zero real card names, franchise terms, artwork, or proprietary schemas (enforced mechanically by `ip_firewall.rs`). competitive card definitions live solely in `prizeline-cards-standard`.
- **one information boundary:** `PlayerView` + redacted event stream is the sole input to RL encoders, legal-action masks, belief tracking, and search.
- **hardware-verified systems depth:** every optimization (snapshot vs undo journal, 2-group async overlap, fused unpack, compiled opponents, Cranelift JIT) must clear its pre-registered gate in [docs/BENCHMARKS.md](docs/BENCHMARKS.md) on pinned hardware or get pruned.

## workspace layout

```text
crates/
  prizeline-core            pointer-free MatchState (2,816 B), rules FSM, PlayerView, replay/rewind
  prizeline-dsl             typed clean-room CardDef IR, validator, 53-op bytecode VM, text renderer
  prizeline-cards-micro     synthetic tier-0 exact-solvable card set + 10 tactical puzzles (ip-free)
  prizeline-cards-standard  separable 2026 Standard card registry (144 cards / 305 printings) + PTCGL import
  prizeline-env             pure-Rust vectorized rollout/search pool, obs packer, ServedLiveMasked (#![forbid(unsafe_code)])
  prizeline-ffi             Miri-verified thin C ABI (cdylib/rlib) for external RL trainers
  prizeline-cli             replay, decklist import checks, puzzle verification, bench-undo, bench-env, soak, export-catalog
docs/
  ROADMAP.md                synthesized v0.1-v0.4+ plan and locked owner decisions
  ARCHITECTURE.md           state layout, advance() boundary, effect VM, league runtime, puzzles
  BENCHMARKS.md             pre-registered gates and recorded CPU/RTX 3080 measurements
  PROVENANCE.md             independent authoring policy, ruling citations, IP firewall
  reviews/                  dated cross-family design reviews
```

planned crates added at their milestone: `infoset` + `prizeline-belief` (v0.3), `prizeline-wasm` (v0.4).

## quickstart

```powershell
# full correctness, noninterference, canary, and IP-firewall suite
cargo test --workspace

# pure-Rust vectorized rollout benchmark (Worlds 2026 Finals, 256 slots, 12 threads, masked obs)
cargo run --release -p prizeline-cli -- bench-env --workload worlds2026 --slots 256 --threads 12 --groups 2 --api fused --obs-mode masked

# build release C ABI shared library and verify unsafe FFI boundary under Miri
cargo build --release -p prizeline-ffi
cargo +nightly miri test -p prizeline-ffi --lib
```

## license

authored engine code is dual-licensed under MIT or Apache-2.0 (`LICENSE-MIT`, `LICENSE-APACHE`). see [docs/PROVENANCE.md](docs/PROVENANCE.md) for data and ruling provenance boundaries.
