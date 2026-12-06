# prizeline architecture

high-level map of the workspace. where prose and code ever diverge, the code and its tests are authoritative.

## workspace layout

| crate | role | real card names? |
|---|---|---|
| [`prizeline-core`](crates/prizeline-core) | `MatchSpec`, `MatchState` (`2,816 B`, `align(64)`), rules kernel (`advance`, `legal_actions`, `apply_action`, `apply_chance`), bytecode VM, `PlayerView`, replay/rewind, tactical puzzle solver | no |
| [`prizeline-dsl`](crates/prizeline-dsl) | `ProgramBuilder`, static verifier (`verify_program`), `ProgramRegistry` + opcode-saturation report, IR-to-text renderer | no |
| [`prizeline-cards-micro`](crates/prizeline-cards-micro) | synthetic card set, slow independent reference oracle, tactical puzzles | no |
| [`prizeline-cards-standard`](crates/prizeline-cards-standard) | Standard card registry, Limitless/PTCGL decklist parser & validator, Worlds 2026 tactical puzzles, IP firewall test | **yes, only here** |
| [`prizeline-env`](crates/prizeline-env) | `#![forbid(unsafe_code)]` `VecEnvPool`, `ObsPacker`, `SearchPool`, action adapters | no |
| [`prizeline-ffi`](crates/prizeline-ffi) | narrow `extern "C"` boundary (`cdylib` + `rlib`), the only crate allowing `unsafe` (checked under Miri) | no |
| [`prizeline-cli`](crates/prizeline-cli) | `soak`, `bench-env`, `bench-undo`, `coverage`, `export-catalog` | no |

## core design invariants

1. **pointer-free state (`MatchState`):** `#[repr(C, align(64))]`, `2,816` bytes, zero heap pointers. ordered zones (`cards` + `piles`) are the single source of truth; size/alignment are asserted in `match_state_layout_contract`.
2. **incarnation ids:** each in-play Pokémon receives a monotonic `u16` incarnation id; lasting effects bind to `(seat | incarnation)` so leaving play and re-entering never revives stale effects.
3. **resumable `advance` boundary:** `advance()` returns `Decision { chooser } | Chance { kind, outcomes } | Terminal { outcome }`. simulators sample `Chance` via keyed counter-based RNG `(run_seed, episode_id, domain, counter)`; exact solvers enumerate the same `Chance` outcomes.
4. **verified bytecode effects:** card effects compile through `ProgramBuilder` and `verify_program` into flat opcode arrays (no heap allocation or dynamic dispatch in the step loop). verifier rejects backward jumps, hidden-zone precondition reads, unbalanced reveals, and non-resamplable private picks. display text is rendered from IR.
5. **strict information boundary (`PlayerView`):** policy observations, masks, and public events read only `PlayerView` / `VisibleCardRefs`. noninterference tests resample hidden zones (`clone_with_permuted_hidden`) and assert identical observations; canary tests inject leaks and must fail.
6. **no silent truncation:** fixed-capacity buffers (`frames`, `effects`, `events`) fail loudly rather than dropping state; `verify_invariants()` checks 120-card conservation and link integrity.
7. **pinned ruleset:** `RulesetVersion::Standard2026_02` (February 2026 official rules update) is embedded in specs and replay logs.
