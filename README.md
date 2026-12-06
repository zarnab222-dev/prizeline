# prizeline

clean-room, cpu-bound rust engine, rl runtime, and imperfect-information search toolkit for competitive pokemon tcg — engineered for verifiable rules fidelity, zero-allocation branching, and hardware-profiled throughput.

> **status:** planning and v0.1 workspace scaffold (2026-12-05). no simulator, solver, or league throughput numbers have been measured yet.

## headline metrics (pre-registered, unmeasured)

| metric | status | command (planned) |
|---|---|---|
| single-core random-policy throughput (tier 1) | unmeasured | `cargo bench -p prizeline-core` |
| in-process rust league throughput (fp32 / int8) | unmeasured | `cargo run --release -p prizeline-cli -- bench-league` |
| tier 0a micro-tcg exact `NashConv` (vs OpenSpiel) | unmeasured | `cargo run --release -p prizeline-cli -- solve-micro` |
| competitive standard top-cut full-list coverage | unmeasured | `cargo run --release -p prizeline-cli -- coverage-report` |
| proven tactical puzzles (ci regression suite) | `0` | `cargo run --release -p prizeline-cli -- verify-puzzles` |

## design principles

- **100% rust, zero python required:** core engine, DSL/VM, vectorized rollout runtime, in-process CPU inference, belief tracking, and search are pure Rust (`unsafe_code = "deny"` in core). external language callers can bind via an optional thin C ABI later without pulling Python into this repository.
- **rules correctness before speed:** independent slow reference oracle, 120-card conservation, `PlayerView` noninterference, and canary leak-injection tests gate every optimization.
- **ip firewall by crate boundary:** `prizeline-core`, `prizeline-dsl`, and `prizeline-cards-micro` contain zero franchise names, artwork, or proprietary schemas. competitive card definitions live solely in `prizeline-cards-standard` (separable crate/repo).
- **one information boundary:** `PlayerView` + redacted event stream is the sole input to RL encoders, legal-action masks, belief tracking, and search.
- **hardware-verified systems depth:** every runtime optimization (snapshot vs undo journal, custom ring buffers, INT8 opponent inference, Cranelift JIT) must clear a pre-registered benchmark gate on pinned hardware or get deleted.

## workspace layout (v0.1)

```text
crates/
  prizeline-core            pointer-free MatchState, rules FSM, PlayerView, replay/rewind
  prizeline-dsl             typed clean-room CardDef IR, validator, bytecode VM, text renderer
  prizeline-cards-micro     synthetic tier-0 exact-solvable card set (ip-free)
  prizeline-cards-standard  separable standard competitive card definitions + Limitless/PTCGL import
  prizeline-cli             replay, decklist import checks, puzzle verification, benchmarks
docs/
  ROADMAP.md                synthesized v0.1-v0.4+ plan and open owner decisions
  ARCHITECTURE.md           state layout, advance() boundary, effect VM, league runtime, puzzles
  BENCHMARKS.md             pre-registered correctness and hardware roofline gates
  PROVENANCE.md             independent authoring policy, ruling citations, IP firewall
  reviews/                  dated cross-family design reviews (Astra + Fable)
```

planned crates added at their milestone: `prizeline-env` (v0.2, pure Rust vectorized rollout + native league runtime; optional thin C ABI only if needed), `infoset` + `prizeline-belief` (v0.3), `prizeline-wasm` (v0.4).

## quickstart

```powershell
cargo test --workspace
```

## license

authored engine code is dual-licensed under MIT or Apache-2.0 (`LICENSE-MIT`, `LICENSE-APACHE`). see [docs/PROVENANCE.md](docs/PROVENANCE.md) for data and ruling provenance boundaries.
