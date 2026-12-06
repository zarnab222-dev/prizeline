# prizeline pre-registered benchmarks and verification gates

every engineering optimization or algorithmic promotion must clear its pre-registered gate below on frozen hardware and workloads. all measured results below are explicitly tagged **measurement** with pinned hardware, toolchain, commit, and seeds; unmeasured rows remain **proposed gates / predictions**.

## 0. recorded measurements

### v0.1 snapshot vs before-image undo gate (`bench-undo`, 2026-12-05 — **measurement**)
- **host & toolchain:** AMD Ryzen 7 5800X (8C/16T, single core pinned via `affinity_mask=16`), Windows 11 Pro N `10.0.26300` (`x86_64-pc-windows-msvc`), `rustc 1.100.1 (20ddd0171 2026-11-25)`, workspace `--release` (`opt-level=3`, `lto="thin"`, `codegen-units=1`, `panic="abort"`), commit `274a9a6`, `RulesetVersion::Standard2026_02`, `seed=202602`, `order_seed=41`, `roots=4`, `depth=4`, `width=3`.
- **protocol:** 2 completed independent launches × 10 paired randomized windows (~15–20s per variant per window; 3rd launch interrupted mid-window 5 by host restart). every paired window verified identical expanded edges, decisions, trace hash, and restored root hashes.

| workload | variant A (`SnapshotRestore`, `2,816 B`) | variant B (`BeforeImageJournal` full-image slab) | paired gmean ratio `A/B` (95% bootstrap CI) | gate (`>= 1.20×`) verdict |
|---|---:|---:|---:|---|
| **Tier 0a Micro-TCG** (`114.8M–133.4M` edges/win) | `~7.0M–7.7M` dec/s (`~126–146 ns/edge`) | `~6.8M–8.3M` dec/s (`~117–147 ns/edge`) | launch 0: `1.059×` `[1.017, 1.106]` · launch 1: `1.006×` `[0.968, 1.039]` | **below threshold (interim)** (`< 1.20×`) |
| **Worlds 2026 Finals** (`120` cards, `63.3M–63.6M` edges/win) | `~3.0M–3.7M` dec/s (`~240–322 ns/edge`) | `~2.7M–3.6M` dec/s (`~250–330 ns/edge`) | launch 0: `0.992×` `[0.950, 1.030]` · launch 1: `0.993×` `[0.961, 1.030]` | **below threshold (interim)** (`< 1.20×`) |
| **synthetic sparse model** (`[u64; 352]` copy vs 4 known dirty words, **simulation**) | `~57–64 ns/edge` (`2,816 B` copy) | `~6–7 ns/edge` (4-word sparse restore, 0 logging overhead) | saves `<= 55 ns/edge` -> Amdahl ceiling `240 / (240 - 55) = 240 / 185 = 1.297×` on Finals before instrumentation overhead | **do not build crate-internal dirty-word journal in v0.1** |

- **verdict:** only 2 of 3 launches completed. the formal three-launch gate is incomplete. snapshots remain the interim choice.

## 1. correctness gates (non-negotiable, block every release)

| gate | verification method | failure condition |
|---|---|---|
| **independent reference parity** | slow independent reference simulator (plain ordered collections, separate executor) on bounded mechanic subset; compare legal actions, `PlayerView`, `Chance` distributions, and canonical successor states at every suspension point | any mismatch |
| **conservation & topology** | fuzz random legal games (`10k` per PR, `1M` per minor release): 120 physical cards conserved, unique attachment parentage, acyclic evolution stacks, exact ordered-zone round trips | any violation or panic |
| **undo / snapshot identity** | apply -> unapply and clone -> resume at every prompt suspension point (including rejected illegal actions and shuffles) | any canonical state divergence |
| **visibility noninterference** | permute all zones hidden from seat `p`; assert byte-identical observations, legal-action masks, and seeded search outputs along continued play | any leakage |
| **canary mutation tests** | inject deliberate bugs (wrong chooser, dropped trigger, hidden-card leak, stale buffer reuse, flipped value sign) | canary fails to break CI |
| **concurrency & unsafe** | `loom` on reduced queue ownership/publication models, `shuttle` schedule stress, `miri` on any unsafe buffer/FFI code | any race, UB, or leak |
| **puzzle regression** | CI re-solves every committed tactical puzzle; verify value + PV validity and log expanded nodes | any value change |
| **multi-target determinism** | replay golden corpus on `1` vs `N` threads and across native (and `wasm32` at v0.4) | any state-hash drift |

---

## 2. performance & hardware roofline protocol

### experimental hygiene
- **frozen workload:** pin CPU SKU, core count, thread affinity, compiler flags, Rust toolchain, ruleset revision, deck pair, model checkpoint hashes, seeds, and exact definition of a *decision* vs *turn* vs *VM instruction*.
- **measurement protocol:** paired randomized ordering across variants, warmup followed by `10 × 30s` windows per variant repeated across independent process launches. report raw per-run values, paired ratios, intervals across independent launches, completed games, decisions/game, and truncation rate.

### pre-registered optimization gates

| optimization | question & baseline | retain / prune rule |
|---|---|---|
| **undo journal vs snapshot** | does worker-local before-image journaling beat `2,816 B` snapshot restore on representative full search backtracking? | retain journaling **only** if `>= 20%` faster at equal expanded edges and within agreed per-worker RAM budget; otherwise delete journal code. |
| **hardware ceiling (`perf stat`)** | on a pinned Linux host, compare observed decisions/s against copy-bandwidth and INT8/FP32 FLOP ceilings from measured bytes/decision and ops/decision | publish cycles/decision, IPC, branch misses, L1d/LLC misses, unavailable counters, and queue-idle vs execution split. |
| **league runtime & Amdahl roof** | compare `bare step` -> `replay + obs pack` -> `native FP32 opp` -> `native INT8 opp` (plus optional external-IPC baseline) at equal policy precision and action equivalence | retain custom lock-free ring buffers **only** if they beat a standard bounded channel on full-league throughput or p99 latency under a preregistered target. adopt INT8 only after verifying legal-action ranking and paired game-outcome parity. |
| **Cranelift JIT (v0.4+)** | does JIT compilation beat the flat bytecode VM on the frozen deck corpus? | do not start unless `perf` proves bytecode dispatch dominates full decision time; retain only if end-to-end throughput improves and trace equivalence passes 100%. |

---

## 3. research & search gates (v0.3)

| experiment | estimand & baseline | promotion / stop rule |
|---|---|---|
| **exact solver verification** | Kuhn & Leduc game values + Tier 0a Micro-TCG exported to Gambit `.efg` and verified in OpenSpiel | must match OpenSpiel best response and `NashConv` to `1e-9`; DCFR reaches `NashConv <= 1e-4` on Tier 0a. |
| **turn-switch bias diagnostic** | measure `v(s) + v(s')` on deterministic end-turn edges with rollout-labelled values | diagnose value-head antisymmetry vs search backup/chance error before re-opening variable-depth PUCT. |
| **search ladder promotion** | CRN-PIMC -> IS-MCTS -> batched Gumbel PUCT -> safe depth-limited solving | a rung promotes to Tier 1b only if it lowers Tier 0 `NashConv` at equal search budget AND wins paired seat-swapped head-to-head with 95% bootstrap CI excluding zero. |
| **belief calibration** | Layer 2 (archetype prior + policy-reweighted particle filter) vs Layer 1 (exact uniform-consistent constraints) | report held-out NLL, Brier score, and calibration curve; Layer 2 must beat Layer 1 to claim improvement. |
| **TCGMasters parity curve** | frequency-weighted fraction of trailing-90-day Limitless top-cut complete decklists importable and executable | gate v0.4 full-parity push on empirical card count for 90% coverage (`<= ~500–600` cards) and op-saturation (`< 1` new op per `20` cards). |
