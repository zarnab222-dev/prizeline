# prizeline architecture

technical specification synthesized from [Astra](reviews/2026-12-05-astra.md) and [Fable](reviews/2026-12-05-fable.md). all numeric capacities below are **initial engineering hypotheses** to be validated or falsified against the frozen v0.1 card corpus.

## 1. state representation (`prizeline-core`)

### immutable `MatchSpec` vs mutable `MatchState`
- **`MatchSpec` (shared `Arc`):** decklists, physical-card `u8` (`0..120`) -> `CardDefId` mapping, compiled bytecode programs, pinned ruleset revision (`RulesetVersion::Standard2026_02`), and format constraints.
- **`MatchState` (pointer-free snapshot):** no `Vec`, no `HashMap`, no heap pointers. explicit `.snapshot()` method (deliberately not implicit `Copy` everywhere if accidental copies are a hazard, or `Copy` gated behind explicit APIs) so memory traffic stays visible in review.

### baseline memory layout hypothesis (2,816 bytes, 44 cache lines)

```rust
#[repr(C, align(64))]
pub struct MatchState {
    pub header: Header64,          //   64 B: phase, active seat, turn, RNG counters, live lengths, rules flags
    pub cards: [CardRow8; 120],    //  960 B: zone, host, prev/next links, child-list anchors, reveal/status flags
    pub piles: [Pile4; 16],        //   64 B: head, tail, len, flags for ordered zones (deck/hand/discard/prizes/lost)
    pub board: [InPlay16; 18],     //  288 B: root card, incarnation id, damage, conditions, per-turn usage, position
    pub frames: [Frame32; 16],     //  512 B: continuation stack (program id, PC, actor, typed locals, resume tag)
    pub effects: [Effect16; 32],   //  512 B: lasting/delayed effects (subject/incarnation, expiry, payload)
    pub events: [Event8; 32],      //  256 B: pending event queue / captured cohort indices
    pub scratch: [u8; 128],        //  128 B: active selection buffer and checkup working state
}                                  // 2,784 B + 32 B tail padding = 2,816 B
```

### critical invariants
1. **ordered zones are authoritative:** `cards` + `piles` preserve exact deck order, prize positions, evolution stacks, and attachment hosts. `u128` zone bitmasks are derived on demand and cached only if profiling proves a win.
2. **incarnation ids in play:** each physical card has a permanent `u8` ID (`0..120`), and every time a Pokemon enters play it receives a monotonic `u16` **incarnation ID**. lasting effects bind to `(player | incarnation)` so leaving play and re-entering never revives a stale effect.
3. **capacity is a correctness claim:** `board[18]` supports up to 8 benched Pokemon per side (e.g., Area Zero Underdepths), while legal bench limit is a dynamic per-player query. `frames`, `effects`, and `events` must have proven bounds per admitted card corpus OR an explicit owned overflow spill path — **silent truncation is a hard error**.
4. **canonical serialization:** replay hashes and equality checks serialize live logical fields only — never struct padding, dead queue slots, caches, or allocator addresses.
5. **snapshot first, undo journal second:** store snapshots at tree roots and checkpoints; prototype a worker-local before-image undo arena (bulk-logging shuffles) and retain it only if it beats snapshot restore by `>= 20%` on representative search backtracking (see [BENCHMARKS.md](BENCHMARKS.md)).

---

## 2. rules kernel and resumable `advance` boundary

the kernel owns **timing, visibility, legality, and choice ownership**. card programs supply predicates and capability-checked operations.

```rust
pub enum StepOutcome {
    Decision {
        chooser: Seat,
        // actor-visible view + legal action list
    },
    Chance {
        // explicit distribution (coin flips, draws, shuffles)
    },
    Terminal {
        outcome: MatchOutcome,
    },
}
```

- **unified search & sim contract:** exact solvers enumerate `Chance` branches; simulators sample the exact same `Chance` definition via counter-based RNG keyed `(run_seed, episode_id, stream_domain, counter)`.
- **pinned ruling revision:** pin the **February 2026 official rules update** (including Checkup choice ownership and deferral of effects triggered during another effect) in every replay header.
- **hard rules families handled by kernel primitives (not card hacks):**
  - *continuous modifiers & ability lock:* named property queries (ability active, bench limit, attack damage, retreat cost) evaluated over active board sources at rule-defined timing points; reject unresolved dependency cycles at card admission.
  - *prevention & replacement:* typed events (`AttackDamage`, `PlaceCounters`, `TakePrize`, `MoveZone`) carrying source, target, cause, and pre-event facts; evaluate replacements pre-commit (tracking applied replacements per event), then emit post-commit triggers.
  - *simultaneous KOs & Checkup:* explicit timing windows + captured KO cohort preserving last-known facts for prize counts and triggers; yield to the rule-specified chooser when ordering is discretionary.
  - *multi-step search/reveal/shuffle:* separate VM opcodes with saved PC, selection buffer, cardinality, visibility, and fail-to-find semantics; every suspension point is tested under clone, resume, undo, and alternate branch selection.

---

## 3. clean-room effect ir & bytecode vm (`prizeline-dsl`)

- **source of truth:** typed Rust `CardDef` AST (deserialized from RON data files in `prizeline-cards-*`) compiled into flat opcode + operand arrays at load time; zero heap allocations and zero dynamic dispatch in the step hot loop.
- **capability-style ops:** `move_card(id, from, to)` preserves 120-card conservation by construction; loops carry explicit fuel; every op declares its visibility (`Public | Owner(Seat) | Hidden`) so event redaction is derived from op semantics rather than hand-written per card.
- **static admission verifier:** checks register types, jump targets, bounded iteration, continuation liveness, dependency acyclicity, and required `ruling_ref` citations at compile/load time.
- **auto-rendered card text:** display text is generated directly from the IR (zero verbatim copied card prose).
- **JIT policy:** Cranelift JIT is explicitly deferred until `perf stat` proves opcode dispatch dominates full decisions on the frozen corpus and passes trace equivalence against the bytecode VM.

---

## 4. `PlayerView` information boundary (zero leakage by construction)

- `MatchState` internal fields are crate-private. RL encoders, legal-action masks, belief tracking, and search accept **only** `PlayerView` + redacted event stream.
- crate-graph CI rule (from v0.2 onward): `prizeline-env`, `prizeline-belief`, and `infoset` can construct a full state only via `MatchState::from_view(view, hidden_assignment)`.
- **leak classes designed out:**
  - hidden cards never expose decklist-order entity IDs until revealed;
  - hidden zone ordering is stripped;
  - opponent legal-action masks are never exposed;
  - per-seat RNG streams are isolated from public actions.
- **mechanical enforcement:** noninterference fuzz test (resample all hidden zones for seat `p`, assert byte-identical observation, legal actions, and seeded search output) + canary mutation tests that inject a deliberate leak and must fail CI.

---

## 5. pure-rust league runtime & optional c abi (v0.2)

- **100% rust stack:** no Python interpreter, GIL, PyO3, or wheel packaging inside `prizeline`. callers interact through native Rust traits and flat caller-owned slices (`&mut [f32]` / `&mut [i16]` / `&mut [u8]`).
- **worker-owned envs:** each Rust worker owns a slice of continuous-refill `MatchEnv` lanes fed from immutable `EpisodeTicket`s `(episode_id, decks, seeds, frozen_opp_version)`.
- **in-process opponent inference shard:** workers submit inference requests over bounded channels (benchmark `crossbeam`/bounded ring before custom lock-free queues) grouped by `(model_id, obs_shape)` and routed back by `(episode, decision, generation)`. workers step other ready lanes while requests are in flight.
- **Amdahl discipline:** benchmark FP32 vs INT8 CPU inference at real `1M–10M` param batch shapes with pinned threads (no rayon/BLAS oversubscription). validate legal-action ranking and paired game outcomes before substituting INT8.
- **optional external FFI:** if an external trainer (e.g., `ditto`) later binds from outside Rust, expose a narrow `extern "C"` slab-copy / leased-buffer FFI crate isolated outside `prizeline-core`, verified under `miri` and a slow-consumer test.
- **determinism at episode boundary:** fixed RNG derivation `(run_seed, episode_id, domain, counter)`, frozen PFSP weights per epoch reduced in ticket order, verified bit-identical at `1` vs `N` workers.

---

## 6. replay, branching rewind, and tactical puzzles

- **dual replay log:** stores `(engine_version, ruleset_rev, decks, seed, actions[], chance_outcomes[])` so seed-replay tests strict determinism while outcome-replay remains forward-compatible across RNG changes.
- **branching `Line` tree:** PGN-style variation graph `{ parent, action, chance, state_hash }` supporting `same_future` (CRN) or `reroll` on branch, plus explicit **analysis mode** for reveal-aware human rewind.
- **exact tactical puzzles (product feature + CI regression suite):**
  1. *deterministic lethal (this turn):* OR-search over transposition DAG.
  2. *max win probability with flips:* expectimax in exact rationals.
  3. *forced win in `N` turns (open info):* `df-pn` / proof-number search (v0.3).
  4. *conformant hidden-info variant:* win across all hidden assignments consistent with `PlayerView`.
- **viewer (v0.4):** WASM client-side engine, deutan-safe typographic SVG cards (energy letter glyph + shape + luminance-separated fills), keyboard navigation, belief/Q-value overlays, zstd URL-fragment replay links.
