# prizeline roadmap

synthesized from cross-family reviews on 2026-12-05:
- [Astra systems & verification roadmap](reviews/2026-12-05-astra.md) (`gpt-6.2-astra`)
- [Fable RL/search & parity roadmap](reviews/2026-12-05-fable.md) (`claude-fable-5-2`)

all timelines and speedups below are **engineering predictions / proposed gates**, not measurements.

## 1. core thesis and cross-family synthesis

build **prizeline** as a verified, high-throughput Rust imperfect-information game engine and RL/search runtime that reaches **competitive Standard parity** (TCGMasters.net-class decklist import, automated rules, branching rewind, tactical puzzles) — **not** a card-chasing TCGMasters clone with RL bolted on.

### key disagreements resolved between Astra and Fable

| topic | Astra (`gpt-6.2-astra`) | Fable (`claude-fable-5-2`) | synthesized call |
|---|---|---|---|
| **v0.1 scope** | 2 complete real tournament decklists + replay/rewind + small puzzle pack + 1 in-process opp benchmark; defer CFR/JIT/custom rings | synthetic micro-TCG + CFR+/DCFR + OpenSpiel `.efg` + `df-pn` + Python wheel in v0.1; defer real decks to v0.2 | **v0.1 ships the rules kernel + Tier 0a synthetic micro-set + 2 complete real tournament decklists + rewind + puzzles + snapshot/journal bench.** real decks surface hard rules interactions immediately (bench shrink, triggers, multi-step search) before abstractions calcify, while Tier 0a keeps the IP-free test/solver fixture alive from day 1. defer CFR/OpenSpiel to v0.3 and the pure-Rust league runtime to v0.2 (100% Rust; no Python required). |
| **state layout** | ordered piles (`CardRow8[120]` + `Pile4[16]` + `InPlay16[18]`, ~2,816 B) as single source of truth; derive `u128` masks only if profiled | flat `Clone` target `<= 4 KB`; did not detail ordered-zone layout | **adopt Astra's ordered-pile flat struct** (`#[repr(C, align(64))]`) with incarnation IDs in play. `u128` bitmasks lose deck/prize/evolution order and attachment hosts. |
| **league speedup target** | Amdahl check: if Python is `81.7%` of end-to-end wall time, removing Python alone caps speedup at `1 / (1 - 0.817) = 5.46x` (~`7.7k–12.6k` SPS) unless inference cost also drops | gate: `>= 10x` over `1.4k–2.3k` SPS baseline (`>= 14k–23k` SPS) | **adopt Astra's Amdahl decomposition.** measure bare step -> obs packing -> batched Python opp -> native FP32 opp -> native INT8 opp on one pinned host; optimize whichever term actually dominates instead of guessing a `10x` target. |
| **workspace granularity** | lean core first; avoid premature lock-free/JIT/web sprawl | 11 crates up front | **start with 5 crates** (`core`, `dsl`, `cards-micro`, `cards-standard`, `cli`), preserving the IP firewall on day 1; add `env` at v0.2, `infoset`/`belief` at v0.3, `wasm` at v0.4 (100% Rust, no Python runtime). |
| **clean-room framing** | disclose prior exposure to `MatchLogic.dll` in private work; don't over-claim a legal Chinese wall | strict per-card provenance + `ruling_ref` + no other simulator source in agent context | **combine both:** strict independent authoring from public rules/rulings (`ruling_ref` required per mechanic/card, zero copied schemas/names/prose/scans/AGPL) + transparent provenance disclosure in `docs/PROVENANCE.md`. |

---

## 2. tcgmasters.net parity strategy (data-driven, not a treadmill)

TCGMasters.net provides automated Standard rules, Limitless/PTCGL clipboard decklist import, preset tournament matchups, rewind/undo line exploration, and competitive tactical puzzles.

because a 60-card decklist is only playable when **every** one of its ~15–25 unique cards works, full-list coverage is much steeper than per-card coverage. we therefore define parity with a measurable denominator:

- **coverage denominator:** freeze a tournament window (e.g., trailing 90 days of Limitless Regional/IC top-cut lists). report the **frequency-weighted fraction of complete decklists** importable and executable, plus the **first unsupported mechanic** for every rejected list.
- **coverage-curve gate (run before committing v0.4):** script the empirical curve of unique cards required for 50% / 80% / 90% / 95% full-list coverage. if 90% exceeds ~500–600 unique cards, cap v0.4 parity at the top 8 archetypes.
- **op-saturation metric:** track new IR ops required per 10 implemented cards. broad card scaling begins only once op-saturation drops below `1` new op per `20` cards.

### card-pool tiers

| tier | scope | purpose |
|---|---|---|
| **0a micro** | synthetic, ~6–10 cards, ~12-card deck, 2 prizes, 1 bench, turn cap (`<= 1e6` nodes) | IP-free unit/property testing, exact CFR+/DCFR solve, OpenSpiel `.efg` `1e-9` cross-check |
| **0b micro+** | same synthetic rules, scaled knobs (`<= 1e8` infosets) | Rust-only solver scaling and search exploitability ablations |
| **1a v0.1 pair** | 2 complete real Standard tournament decklists with dense overlapping mechanics | real-world rules fidelity (abilities, stadium bench shrink, search/shuffle, damage vs counters, simultaneous KOs), rewind, puzzles |
| **1b core meta** | top 4–6 Standard archetypes (~100–160 unique cards; shared staple core ~40–60) | realistic RL training, unseen-archetype generalization, league throughput |
| **2 parity** | `>= 90%` frequency-weighted trailing-90-day top-cut full decklists (or top-8 cap) | TCGMasters-class competitive playtesting and contributor ecosystem |

---

## 3. phased milestones

timelines assume ~20–30 focused hours/week with agent-assisted implementation and cross-family Astra audits; adjust linearly to actual cadence.

### v0.1 — rules kernel, two real decks, rewind, and puzzles (weeks 1–5)
- **deliverables:**
  - `prizeline-core`: pointer-free `MatchState` (`<= 4 KB`, `#[repr(C, align(64))]`), incarnation IDs, `advance() -> Decision | Chance | Terminal`, pinned February 2026 official ruleset revision, strict `PlayerView` + redacted event stream, branching rewind (`Line` tree with CRN vs reroll RNG streams).
  - `prizeline-dsl`: typed `CardDef` IR, capability-style ops (conservation + visibility enforced by op set), static validator, flat bytecode VM, auto-rendered card text, `ruling_ref` schema.
  - `prizeline-cards-micro` (Tier 0a synthetic set) + `prizeline-cards-standard` (Limitless/PTCGL parser + printing-alias table + **2 complete real tournament decklists**).
  - slow independent reference oracle (limited mechanic subset, separate executor), property fuzzer (120-card conservation, undo identity, `PlayerView` noninterference, canary leak tests), minimal-trace shrinker.
  - exact tactical puzzle solver (deterministic lethal OR-search + exact-rational expectimax) with initial adjudicated puzzle pack (`>= 20` puzzles).
  - `criterion` + `perf stat` benchmark comparing snapshot clone vs worker-local undo journal.
- **exit gates:**
  - zero reference-oracle, visibility, canary, or undo mismatches on the v0.1 corpus.
  - deterministic replay verified across `1` vs `N` threads and native targets.
  - undo journal retained **only** if it wins `>= 20%` over snapshot restore in full search backtracking.
- **public artifact (internal until public flip):** internal milestone checkpoint + draft technical post 1: *"designing a 2.8 KB zero-alloc pokemon tcg rules kernel and catching leaks with noninterference fuzzing"* (repo stays private until v0.4 TCGMasters.net parity gate clears).

### v0.2 — pure-rust vectorized runtime & in-process league engine (weeks 6–11)
- **deliverables:**
  - `prizeline-env` (100% Rust, zero Python dependency): worker-owned continuous-refill `VecEnvPool`, caller-owned flat observation/action-mask buffers, deterministic episode-ticket scheduler, `snapshot()`/`restore()`, and an optional thin C ABI (`prizeline-ffi`) only if an external learner needs to bind later.
  - in-process Rust CPU opponent inference (FP32 and INT8 benchmarked at real `1M–10M` param shapes via `ort`/Candle or hand-tuned SIMD kernels, pinned thread pools, legal-action ranking & paired-outcome parity check before INT8 adoption).
  - `loom` (queue publication), `shuttle` (schedule stress), and `miri` (any unsafe buffer/FFI paths).
  - **empirical Limitless coverage-curve report** + Tier 1b expansion (top 4–6 archetypes, ~100–160 unique cards) + `cargo xtask card-check` mechanical PR gate.
- **exit gates:**
  - identical episode trace hashes at `1` vs `N` workers in deterministic mode.
  - full Amdahl wall-time decomposition published (`bare step` / `obs pack` / `native FP32 opp` / `native INT8 opp` + optional IPC comparison) on a pinned host with paired randomized runs and intervals.
  - `1M` fuzz games across Tier 1b with `0` panics, `0` conservation errors, `0` noninterference failures.
- **milestone artifact (internal until public flip):** CI-checked `BENCHMARKS.md` + draft technical post 2: *"dissecting an rl league throughput ceiling with Amdahl roofs and pure-rust in-process inference"*.

### v0.3 — exact solver, belief tracking, and search ladder (weeks 12–19)
- **deliverables:**
  - `infoset` (game-agnostic `Game` trait): Kuhn & Leduc validation -> Tier 0a Gambit `.efg` export + OpenSpiel cross-check (`1e-9`) -> tabular CFR+ / DCFR (`NashConv <= 1e-4`) -> `df-pn` multi-turn forced-win puzzle solver + self-play puzzle factory (`>= 150` proven puzzles).
  - `prizeline-belief`: Layer 1 exact constraint sampler (public counts + event stream + exchangeability check on Tier 0a) + Layer 2 soft likelihood particle filter (evaluated by NLL/Brier vs Layer 1).
  - search ladder:
    1. **CRN-PIMC** baseline (measure strategy-fusion cost on Tier 0a).
    2. **IS-MCTS** (infoset-keyed, availability counts).
    3. **turn-switch bias diagnostic** (`v(s) + v(s')` on deterministic end-turn edges with rollout labels; fixed player-0 frame + explicit turn-start draw chance nodes) -> **batched Gumbel PUCT** only after diagnostic passes.
    4. **depth-limited safe subgame solving** on Tier 0/0.5 (including honest negative results); at Standard scale, report approximate best-response lower bounds from an RL exploiter only.
- **exit gates:**
  - Kuhn/Leduc match published values; Tier 0a matches OpenSpiel to `1e-9`; `NashConv <= 1e-4`.
  - each search rung promotes to Tier 1b only if it lowers Tier 0 `NashConv` at equal budget and wins paired head-to-head with CI excluding zero.
  - belief Layer 2 beats Layer 1 uniform-consistent baseline on held-out NLL/Brier.
- **public artifact:** technical post 3: *"what determinization costs: measuring strategy fusion from an exactly solved micro-tcg to standard"* + `crates.io` release.

### v0.4+ — tcgmasters.net parity, wasm viewer, public release, and jit frontier
- **public-release gate (owner-locked 2026-12-05):** `zarnab222-dev/prizeline` stays **private** until TCGMasters.net competitive Standard parity + all correctness/benchmark gates clear here. measure the empirical Limitless coverage curve in v0.2 and op-saturation (`< 1` new op per `20` cards) to size the exact card budget before entering v0.4.
- **deliverables:**
  - Tier 2 Standard coverage push (`>= 90%` frequency-weighted trailing-90-day top-cut complete decklists playable) + external contributor `cargo xtask card-check` PR gate.
  - `prizeline-wasm` + static browser replay / branching rewind / puzzle viewer using **deutan-safe typographic SVG cards** (letter glyph + shape + luminance-separated fills, zero copyrighted art) and zstd URL-fragment replay links.
  - public launch (`crates.io`, standalone CLI binary, hosted WASM demo, benchmark suite, and technical posts).
  - **Cranelift JIT backend** *only if* `perf stat` shows bytecode dispatch dominating full decisions and a prototype beats the bytecode VM end-to-end on the frozen corpus.

---

## 4. owner decisions (locked 2026-12-05)

all initial scope, priority, evaluation, and release decisions are locked:

1. **v0.1 priority tie-breaker (locked):** **rules adherence and correctness strictly win** every schedule or design conflict ("without proper rules adherence games are literally worthless as training data"). v0.1 nails rules fidelity, rewind, puzzles, and reference-oracle verification; league throughput optimization follows in v0.2.
2. **v0.1 two-deck tournament pair (locked):** the **2026 Pokemon TCG World Championships Masters Finals** (San Francisco):
   - **1st Place — Andrew Hedrick (Dragapult ex)**
   - **2nd Place — Diego Cassiraga (Alakazam / Dudunsparce)**
   - *why this pair is an ideal v0.1 stress test:* forces ordered-deck top/bottom manipulation (`Drakloak`), self-shuffle-to-deck incarnation resets (`Dudunsparce`), damage vs bench-counter prevention (`Dragapult ex` + `Munkidori` vs `Battle Cage` / `Shaymin`), turn-scoped item lock & last-turn-KO triggers (`Budew`, `Fezandipiti ex`, `Unfair Stamp`), opponent hand reveal/discard (`Eri`), coin-flip `Chance` nodes (`Crushing Hammer`), evolution skip (`Rare Candy`), continuous tool modifiers (`Air Balloon` / `Lucky Helmet`), and ACE SPEC limits. exact 60-card `(set, collector_number)` imports will be pinned directly from Limitless TCG before card implementation.
3. **search & generalization evaluation surfaces (locked):** **implement both and let users choose per experiment.**
   - *search evaluation:* expose both exact Tier 0a `NashConv` exploitability and paired seat-swapped head-to-head win-rate CIs as first-class configurable benchmark suites.
   - *RL generalization splits:* support both **held-out archetypes** and **held-out individual cards** in the evaluation harness.
4. **TCGMasters.net parity & public release gate (locked):** **TCGMasters.net competitive Standard parity gates going public.** the repository remains private through v0.1–v0.3 and flips public once competitive Standard full-list parity, rewind/puzzles, and all correctness/benchmark gates pass in v0.4. *(tradeoff noted: the repo stays off public GitHub during near-term job applications unless a separate writeup or read-only preview is shared earlier.)*
5. **language boundary (locked):** **100% Rust, no Python required.** the entire engine, DSL/VM, vectorized runtime, in-process CPU inference, belief tracker, and search stack live in pure Rust (with an optional isolated C ABI only if an external learner ever binds to it).
