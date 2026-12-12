# prizeline roadmap

all unmeasured targets below are **engineering predictions / proposed gates**, not measurements.

## scope and locked decisions

1. **rules fidelity before speed:** correctness, conservation, and hidden-information safety strictly outrank throughput. optimizations remain only after clearing their gate in [docs/BENCHMARKS.md](BENCHMARKS.md).
2. **pure-rust stack:** the engine, DSL/VM, vectorized runtime, belief tracking, and search live in Rust with zero external crate dependencies; `prizeline-ffi` provides an optional narrow C ABI for external trainers.
3. **building in public:** the repository is public during pre-release development; formal `crates.io` and hosted WASM releases wait for the v0.4 parity and verification gates.
4. **dual evaluation surfaces:** support both exact micro-set exploitability (`NashConv`) and paired seat-swapped Standard head-to-head intervals, plus both held-out-archetype and held-out-card generalization splits.
5. **pinned v0.1 stress pair:** the 2026 World Championships Masters Finals lists (Dragapult ex vs Alakazam / Dudunsparce), checked in under [`crates/prizeline-cards-standard/decks`](../crates/prizeline-cards-standard/decks).

## milestones

### v0.1 — rules kernel, micro oracle, pinned finals, rewind & puzzles (implemented)
- `prizeline-core`: `2,816 B` pointer-free `MatchState`, `advance` FSM, bytecode VM, `PlayerView` + `clone_with_permuted_hidden`, dual replay & branching `Line` tree, exact lethal / expectimax / conformant puzzle solver.
- `prizeline-dsl`: `ProgramBuilder`, static verifier, opcode-saturation telemetry, IR text renderer.
- `prizeline-cards-micro`: synthetic set, independent reference oracle, `10` puzzles.
- `prizeline-cards-standard`: decklist parser/validator, Worlds 2026 finals + `12` puzzles, crate-boundary IP firewall.

### v0.2 — vectorized runtime, C ABI, and Standard card-pool expansion (in progress)
- **available** · `VecEnvPool` and `SearchPool` share validated card data. [ABI 2](TRAINING.md) supports legacy v1, opt-in v2, single-group fused delivery and ticketed policy batches. the [linked C consumer](../crates/prizeline-ffi/tests/consumer.c) checks scaled v1, mixed-version rejection, capacity recovery and buffer ownership.
- **measured** · [paired CPU gates](BENCHMARKS.md#paired-cpu-results) cover registry reset and fused delivery. [paired L4 training](BENCHMARKS.md#paired-l4-training) covers a library substitution with an unchanged v1 learner interface. device throughput for ticket scheduling and learning quality under v2 remain open.
- **coverage** · track [registry inventory and exercised definitions](BENCHMARKS.md#standard-registry-check) separately from frequency-weighted competitive decklist playability. continue conservation and two-seat noninterference soaks as the catalog expands.
- **remaining** · reduced concurrency checks with `loom`/`shuttle` and in-process Rust CPU opponent inference benchmarks.

### v0.3 — exact solver, belief tracking, and search ladder (planned)
- game-agnostic `infoset` crate: Kuhn/Leduc validation, micro-set Gambit `.efg` export cross-checked against OpenSpiel (`1e-9`), tabular CFR+/DCFR (`NashConv <= 1e-4`), multi-turn `df-pn` puzzle solver.
- `prizeline-belief`: exact constraint sampler (Layer 1) + calibrated particle filter (Layer 2) evaluated by held-out NLL/Brier.
- search ladder: CRN-PIMC -> IS-MCTS -> turn-switch bias diagnostic -> batched Gumbel PUCT -> depth-limited safe subgame solving on micro-TCG.

### v0.4 — full Standard parity, WASM viewer, and release (planned)
- `>= 90%` frequency-weighted competitive tournament decklist parity, contributor `card-check` gate, and `crates.io` release.
- `prizeline-wasm` client-side replay/rewind/puzzle viewer with deutan-safe typographic SVG cards (zero copyrighted art).
- evaluate Cranelift JIT only if profiling proves bytecode dispatch dominates full decisions.
