# prizeline pre-registered benchmarks and verification gates

every engineering optimization or algorithmic promotion must clear its pre-registered gate below on frozen hardware and workloads. all measured results below are explicitly tagged **measurement** with pinned hardware, toolchain, commit, and seeds; unmeasured rows remain **proposed gates / predictions**.

## 0. recorded measurements

### paired L4 training

**measurement · 12 December 2026 UTC.** on one NVIDIA L4, replacing the Linux x86-64 v1 library increased retained learner decisions/s by **3.16% for a training update** and **5.72% for rollout**. each of the eight pairs favored B on both endpoints. almost all the time saved was in collection.

| endpoint | A · `cb5160f` | B · `53be285` | paired rate ratio B/A | nominal 95% interval | exact two-sided p |
|---|---:|---:|---:|---:|---:|
| collection + optimization (primary) | 916.41/s | 945.35/s | 1.031585 | [1.028950, 1.036658] | 2/70 |
| collection (secondary) | 1,652.72/s | 1,747.29/s | 1.057208 | [1.051082, 1.066493] | 2/70 |

rates pool the retained decisions over total seconds in each arm. ratios use the geometric mean of within-pair rates. the [eight timing pairs](bench-l4-20261212.csv) and [Rust replay](../crates/prizeline-cli/examples/replay_l4.rs) reproduce this table from the repository root.

```sh
cargo run -q -p prizeline-cli --example replay_l4
```

**where the time went.** mean update time fell from 286.06 to 277.30 seconds. collection (`col_s`) accounted for 8.59 seconds of the 8.76 seconds saved. the remaining stage (`opt_s`), including harvest, materialization and PPO, averaged 127.44 vs 127.27 seconds. whole invocations (`wall_s`) including setup, verification and checkpoint I/O averaged 298.98 vs 289.66 seconds. host time inside pool resets fell from 1.84 to 0.01 seconds per update, and waits from 8.45 to 2.40. these host timers overlap the training stages and can include synchronization. they cannot isolate a particular patch.

**design and inputs.** A was `cb5160f07a31216702277586debae54f21c9fd84` (library SHA-256 `7984a6e17bd84da793bd1503c347aabb59f80945b26e41d07584e37737817d4b`). B was `53be2852114b7c025eb607e0fcbaa27e47dadff2` ([artifact digests](53be285-v1.sha256)). both used the existing scaled v1 interface, two asynchronous groups, Rust masking and the same external card map and schema. neither arm used v2, ticket scheduling, GPU-native simulation, deferred synchronization, zero-copy storage or GPU unpack. [consumer contract](TRAINING.md).

- **host** · Intel Xeon at 2.20 GHz, 12 vCPUs, Linux 6.6.159+ x86-64, glibc 2.39, NVIDIA L4 23,034 MiB, driver 580.82.07, CUDA 13.0, PyTorch 2.14.1+cu130, Python 3.13.18, NumPy 2.4.6. both ELF libraries report rustc 1.100.1 and LLD 22.1.8.
- **workload** · `Standard2026_02`, fixed asymmetric Standard pool with one target deck and six frozen greedy opponents. base seed 20261650, retry salt 0, 12 workers, OMP/MKL threads 2, compiled BF16 inference. each update drained two 2,048-game cohorts and retained exactly 262,144 decisions. two PPO epochs, microbatch 256, gradient accumulation 4, MSE value loss and the original 240-update learning-rate schedule.
- **restores** · one process per library, serialized on the device. one excluded warmup each from update 160, then restore **both** model and optimizer before every timed arm, create a fresh pool, reseed and score the next full update. no output fed a later arm. the earlier interrupted design yielded zero complete pairs and was excluded before this protocol ran.
- **inference** · order seed 2026121201, four AB and four BA blocks. enumerate all 70 balanced assignments under the sharp null using the absolute mean paired log rate ratio, counting ties. test rollout at 5% only if the primary passes. no significance stopping. inverting the test assumes a constant multiplicative effect and no carryover. only 2/70 can reject at 5%, so coverage under that model is at least 97.14%. the interval endpoints are the geometric means of the two order-specific minima and the two maxima, respectively.

**checks and limits.** per arm, the learner applied 6,385,542 actions, finished 32,768 games including 100 censored, and took 4,096 optimizer steps. there were zero unfinished trajectories. of 3,423,360 harvested learner decisions, 2,097,152 entered training. ordered active slots, decision records, submitted actions, cohort harvest and recorded workload counts matched. the timed run did not hash every observation tensor. model and optimizer hashes differed both across builds and on same-build repeats. the result supports a throughput claim on these restores only.

both repeats of updates 40 and 80 ran AB. both repeats of 120 and 160 ran BA. training ratios were 1.0289× AB and 1.0343× BA. order and checkpoint are confounded in this draw, and process identity is tied to build. the eight blocks reuse four starts on one GPU. the public CSV allows arithmetic replay. rerunning training requires the external learner, model files and corpus.

<details>
<summary>archived study identifiers (SHA-256)</summary>

- frozen protocol `6c7f3e4bdfb17e325ea6ffe63d49ddab4f3859a29a46de073c0ef7f3a24f0ba2`
- input manifest `da727e0b162b9eaf03904e47ddf0d476ea18ebd234c9b4e94509b32c96c8907c`
- event stream `c5d0d9b966d0a645b978ef7e602489199434ae01ee5c153c3b6a279d70df26d8`

</details>

### Standard registry check

**measurement · 12 December 2026.** `cargo run --release -p prizeline-cli -- coverage` at `0ccb541` on an AMD Ryzen 7 5800X, Windows 11 Pro N 10.0.26300, rustc 1.100.1. the built-in Standard catalog had 480 definitions, 453 names, 907 printing keys and 604 admitted programs using 96 of 101 opcodes. 401 definitions were Verified and 79 were Draft. this is a deterministic inventory with no RNG.

**simulation** on the same build and host. `soak --corpus standard-all --games 20000 --threads 4 --seed 20261206` ran 3,505,172 decisions with 139,174 invariant checks and 422 noninterference checks. no failures, two decision caps, trace XOR `4c60c8dd1ddadf7f`. all 480 definitions were in the 24-deck corpus. the smoke run exercised 398.

### v0.1 snapshot vs before-image undo gate (`bench-undo`, 2026-12-05 — **measurement**)
- **host & toolchain:** AMD Ryzen 7 5800X (8C/16T, single core pinned via `affinity_mask=16`), Windows 11 Pro N `10.0.26300` (`x86_64-pc-windows-msvc`), `rustc 1.100.1 (20ddd0171 2026-11-25)`, workspace `--release` (`opt-level=3`, `lto="thin"`, `codegen-units=1`, `panic="abort"`), commit `274a9a6`, `RulesetVersion::Standard2026_02`, `seed=202602`, `order_seed=41`, `roots=4`, `depth=4`, `width=3`.
- **protocol:** 2 completed independent launches × 10 paired randomized windows (~15–20s per variant per window; 3rd launch interrupted mid-window 5 by host restart). every paired window verified identical expanded edges, decisions, trace hash, and restored root hashes.

| workload | variant A (`SnapshotRestore`, `2,816 B`) | variant B (`BeforeImageJournal` full-image slab) | paired gmean ratio `A/B` (95% bootstrap CI) | gate (`>= 1.20×`) verdict |
|---|---:|---:|---:|---|
| **Tier 0a Micro-TCG** (`114.8M–133.4M` edges/win) | `~7.0M–7.7M` dec/s (`~126–146 ns/edge`) | `~6.8M–8.3M` dec/s (`~117–147 ns/edge`) | launch 0: `1.059×` `[1.017, 1.106]` · launch 1: `1.006×` `[0.968, 1.039]` | **below threshold (interim)** (`< 1.20×`) |
| **Worlds 2026 Finals** (`120` cards, `63.3M–63.6M` edges/win) | `~3.0M–3.7M` dec/s (`~240–322 ns/edge`) | `~2.7M–3.6M` dec/s (`~250–330 ns/edge`) | launch 0: `0.992×` `[0.950, 1.030]` · launch 1: `0.993×` `[0.961, 1.030]` | **below threshold (interim)** (`< 1.20×`) |
| **synthetic sparse model** (`[u64; 352]` copy vs 4 known dirty words, **simulation**) | `~57–64 ns/edge` (`2,816 B` copy) | `~6–7 ns/edge` (4-word sparse restore, 0 logging overhead) | saves `<= 55 ns/edge` -> Amdahl ceiling `240 / (240 - 55) = 240 / 185 = 1.297×` on Finals before instrumentation overhead | **do not build crate-internal dirty-word journal in v0.1** |

- **verdict (final — retired in PR #5, `5ba7f00`):** both completed launches scored `0.992×–1.059×` with every 95% CI upper bound `<= 1.106×` against the `>= 1.20×` gate; `bench-undo` and `BeforeImageJournal` were deleted (`-573` LOC, recoverable at `274a9a6`), retaining `SnapshotRestore`.

### v0.2 1,000,000-game CPU fuzz soak (`soak`, 2026-12-06 — **measurement**)
- **full 2026 Standard pool (`458/458` defs, commit `a70c11b`):**
  - **host & toolchain:** AMD Ryzen 7 5800X (8C/16T, running alongside background GPU training), Windows 11 Pro N `10.0.26300` (`x86_64-pc-windows-msvc`), `rustc 1.100.1 (20ddd0171 2026-11-25)`, `--release`, commit `a70c11b`, `RulesetVersion::Standard2026_02`, `corpus=standard-all` (`23` legal 60-card decks / `46` ordered pairs covering **`458/458`** Standard definitions), `games=1,000,000`, `threads=8`, `seed=20261206`, `decision_limit=512`, `verify_every=32`, `noninterference_every=1000`.
  - **result:** completed **`1,000,000` games** (`169,053,959` decisions, `12,679,359` chance steps) in **`126.573s`** (**`7,900.6` games/s**, **`1,335,628` dec/s**); **`458/458`** canonical card definitions exercised in play; **`6,768,228`** 120-card conservation & topology invariant checks (**`0` failures, `0` panics**); **`30,176`** two-seat hidden-permutation noninterference checks (**`0` leaks**); `85` decision-capped games (`0.0085%` at `decision_limit=512` under uniform random play; `473,039` P0 wins, `526,593` P1 wins, `283` sudden-death tiebreaks, `0` draws); trace XOR `f1c66697cbae16e3`.
  - **command:** `cargo run --release -p prizeline-cli -- soak --corpus standard-all --games 1000000 --threads 8 --seed 20261206 --decision-limit 512 --verify-every 32 --noninterference-every 1000`
- **earlier 144-card milestone (`144/144` defs, commit `7dedde7`):**
  - **host & toolchain:** AMD Ryzen 7 5800X (8C/16T), Windows 11 Pro N `10.0.26300` (`x86_64-pc-windows-msvc`), `rustc 1.100.1 (20ddd0171 2026-11-25)`, `--release`, commit `7dedde7`, `RulesetVersion::Standard2026_02`, `corpus=standard-all` (`10` legal 60-card decks / `20` ordered pairs covering **`144/144`** verified Standard definitions), `games=1,000,000`, `threads=12`, `seed=20261206`, `decision_limit=512`, `verify_every=32`, `noninterference_every=1000`.
  - **result:** completed **`1,000,000` games** (`166,828,165` decisions, `13,551,191` chance steps) in **`34.936s`** (**`28,623.9` games/s**, **`4,775,275` dec/s**); **`144/144`** verified card definitions exercised in play; **`6,696,725`** 120-card conservation & topology invariant checks (**`0` failures, `0` panics**); **`9,968`** two-seat hidden-permutation noninterference checks (**`0` leaks**); `0` decision-capped games (`483,912` P0 wins, `515,852` P1 wins, `236` sudden-death tiebreaks, `0` draws); trace XOR `9204030d719826f3`.

### pure-Rust vectorized pool throughput (`bench-env`, 2026-12-06 — **measurement**)
- **host & toolchain:** AMD Ryzen 7 5800X (8C/16T), Windows 11 Pro N `10.0.26300` (`x86_64-pc-windows-msvc`), `rustc 1.100.1 (20ddd0171 2026-11-25)`, `--release` (`opt-level=3`, `lto="thin"`, `codegen-units=1`, `panic="unwind"`), commit `c9f07b9`, `RulesetVersion::Standard2026_02`, `seed=202602`, `slots=256`, `threads=12`, `obs_mode=masked` (`ServedLiveMasked`), `ctde_priv=false`, `3.0s` per variant.
- **workload:** Worlds 2026 Masters Finals (120-card pair, random legal policy). all three configurations produced identical 8-tick trace hash `41fe4e39897de30e`.

| configuration | total dec/s | games/s | mean active batch | elapsed decisions (`3.0s`) | trace hash |
|---|---:|---:|---:|---:|---|
| `groups=1`, `api=split` | `187,289` | `899.4` | `254.78` | `562,038` | `41fe4e39897de30e` |
| `groups=2`, `api=split` | `187,045` | `898.1` | `127.39` | `561,275` | `41fe4e39897de30e` |
| `groups=2`, `api=fused` | `229,687` (`+22.8%` vs 2g split) | `1,111.5` | `127.38` | `689,145` | `41fe4e39897de30e` |

### external PyTorch RL consumer parity & RTX 3080 end-to-end training ladder (2026-12-06 — **measurement**)
- **host & toolchain:** AMD Ryzen 7 5800X (8C/16T, all 16 logical threads available), NVIDIA GeForce RTX 3080 `10 GiB` (driver `621.14`), Windows 11 Pro N `10.0.26300`, `prizeline_ffi.dll` built from `1ecf2d2` (SHA-256 `4b858a8b4e10101c764a031e1f799e35d696c4f7d76bb88ea8e000a62eb3fcef`, workspace HEAD `c9f07b9`), `RulesetVersion::Standard2026_02`, `seed=20261206`.
- **workload & corpus:** 9.67M-param `med` `bf16` fast-model transformer (`body=2.63M`), GPU rollout, asymmetric `target_main` PPO (1 PPO epoch, microbatch 256, grad-accum 4, exact `65,536` retained learner decisions/update) on an 8-deck 2026 Standard pool mapped to the 99-card `prizeline-cards-standard` registry (zero held-out leakage; identical init and frozen-opponent weights).
- **parity receipts:**
  - `ObsMode::ServedLiveMasked` vs reference Python live mask: **`0/21` differing 4-slot batches** across all 26 model input tensors (including scalar `seq_len`) on CPU, ordinary CUDA unpack, and fused CUDA unpack; extended multi-matchup audit across 8 deck pairs (`19,133` decisions / `67` games) matched **`0/2,400` differing arrays**.
  - 64-slot real-DLL PPO input/rollout fingerprint check: **`33/33` exact matches** across repeat, deferred-sync, fused-unpack, and host zero-copy storage variants.
  - CRN-PIMC Expert Iteration (ExIt) RTX 3080 smoke (`16` games, `8` threads, `W=2`, `K=2`, `steps=4`): passed 1 full round (`25` searched targets, `41` anchors, `267` searches, `5,087` evaluated positions, max probability row-sum error `0.0`, `0` censored games, `0` nonfinite optimizer steps).
  - rollout-only RTX 3080 student inference bench (`512` games, `8` threads, `6s`, 8-deck pool, both seats): reference C++ backend `10,001` dec/s (`enc=17.6%`, `mask=13.7%`, `inf=61.6%`, `step=7.1%`) -> `prizeline` Python-masked `11,068` dec/s (`+10.7%`, `step=1.8%`) -> `prizeline` `ServedLiveMasked` `13,442–13,719` dec/s (`+34.4%` to `+37.2%`, `enc=16.3%`, `mask=0.3%`, `inf=81.3%`, `step=2.1%`).

#### paired 3-launch confirmation (end-to-end PPO: collection + GPU `bf16` forward/backward + AdamW)
each track ran three randomized launch pairs (`seed=20261206`). rates count retained learner decisions per collection-plus-optimization second after warmup. Track A and A-1c drained cohorts. Track B refilled continuously. these are **measurements of complete configurations**. slot count, trainer options and average episode length differ. the paired percentile bootstrap has only 27 ordered resamples here. its reported 95% endpoints coincide with the observed extremes, so treat these ranges as descriptive. the data cannot isolate a backend effect or establish equal learning progress.

| track | reference baseline (`256` slots) | `prizeline` candidate | per-pair speedup | paired gmean speedup (95% CI) | pooled speedup | mean finished ep len (cand vs base) | censored games |
|---|---:|---:|---|---:|---:|---|---:|
| **A · cohort drain (`N=1,024`, `t=12`, sync)** | `1,502` dec/s | `2,825` dec/s | `1.849×`, `1.896×`, `1.897×` | **`1.881×`** `[1.849, 1.897]` | `1.783×` (`2,677` vs `1,502`) | `125.8` vs `180.0` (`0` unfinished) | `0` / `0` |
| **A-1c · complete 1-cohort drain (`S2`: `N=1,152`, `t=16`, defer-sync + zero-copy host)** | `1,456` dec/s | **`3,072` dec/s** (`col=11.65s`, `opt=9.70s`, `wall=21.36s`) | `2.107×`, `2.142×`, `2.080×` | **`2.110×`** `[2.080, 2.142]` | **`2.109×`** (`3,069` vs `1,455`) | `125.0` vs `179.5` (`13,824` finished, `0` unfinished, `12/12` 1-cohort) | `0` / `0` |
| **B · continuous refill (`N=1,024`, `t=16`, defer-sync + host storage)** | `1,785` dec/s | `3,694` dec/s | `2.078×`, `2.059×`, `2.071×` | **`2.069×`** `[2.059, 2.078]` | `2.069×` (`3,693` vs `1,785`) | `97.8` vs `177.0` (`1,004` vs `249` unfinished at boundary) | `0` / `0` |

- **caveats, 1-cohort sizing (`M5-stage3`), & E4 governance:**
  - on Track A (`N=1,024`), pooled rate (`1.783×`) trailed arithmetic launch-mean rate (`1.881×`) because `1,024 × 62.9 ≈ 64,410` learner decisions/cohort sat `1.7%` below `65,536`, causing updates to alternate between 1 cohort (`3,372–3,587` dec/s) and 2 cohorts (`2,109–2,256` dec/s).
  - **1-cohort sizing confirmation (Track A-1c, `prizeline` `6c8c89f`, DLL `1ecf2d2`):** screening 4 single-cohort `--cohort-drain` arms (`S1` `N=1,152, t=12, sync`: `2,729` dec/s; `S2` `N=1,152, t=16, defer+zc`: **`3,121`** dec/s; `S3` `N=1,280, t=12, sync`: `2,563` dec/s; `S4` `N=1,280, t=16, defer+zc`: `2,947` dec/s) eliminated 2-cohort spills (`4/4` 1-cohort on every arm). paired 3-launch confirmation of winner `S2` measured a **`2.110×`** learner rate ratio (`3,072` vs `1,456` dec/s, pooled **`2.109×`**, `12/12` steady updates at `1` cohort, `0` unfinished, peak CUDA allocator `2,736 MiB`, peak board VRAM `3,827 MiB` = `3.74 GiB` vs baseline `4,133 MiB` = `4.04 GiB`).
  - on Track B (`E4`), throughput reached `3,694` dec/s (`col=10.27s`, `opt=7.39s`, total `17.65s`/update), leaving `prizeline` stepping+masking at `<3%` of wall time and GPU compute (`inf + opt`) dominating; however, continuous refill discarded `~1,004` unfinished trajectories at every update boundary, shortened completed games (`97.8` vs `177.0`), and raised value loss (`0.171` vs `0.144`). **owner decision (2026-12-06): `E4` (`--no-cohort-drain`) remains parked as an opt-in diagnostic flag; `--cohort-drain` stays the unbiased training mode.**

#### Amdahl screening ladder & keep/prune verdicts (43 timed PPO launches, 182 updates, 11.93M retained learner decisions)

| experiment | track | learner dec/s (screen) | collect s / opt s | gate verdict |
|---|---|---:|---:|---|
| `E1-rm` (`N=256`, `ServedLiveMasked`) | A | `1,422.4` | `36.90` / `9.47` | **prune** as standalone `N=256` win (missed collection gate; needed larger `N` to amortize smaller cohort batches) |
| `E2a-defer` (`N=256`, deferred CUDA sync) | A | `1,339.4` | `39.85` / `9.29` | **prune** standalone on Track A (retained as component in Track B finalist) |
| `E2b-defer-unpack` (`N=256`, fused CUDA unpack) | A | `1,408.1` | `37.38` / `9.44` | **prune** on E2 throughput gate (0/21 CUDA parity verified) |
| `E2-scale-512` / `E2-scale-1024` | A | `1,791.9` / `2,064.0` | `27.57/9.01` / `23.03/8.73` | **keep** (passed speed gate; amortized GPU launch/inference overhead) |
| `E5-zc` (`N=1024`, host zero-copy storage) | A | `2,450.6` | `19.57` / `8.63` | **prune** on E5 pack/flatten gate (`-52.3%` vs `>=60%` target; retained as optional Track B flag) |
| `E3-async` (`N=1024`, 2-group double-buffer) | A | `2,081.0` (`+0.8%`) | `24.09` / `9.19` | **prune** for PyTorch GPU trainer (halving active batch hurts GPU inference more than hiding `<0.5s` Rust stepping; retained in pure-Rust `bench-env` where 2g fused gained `+22.8%`) |
| `E2-compile` (`N=1024`, learner + opponent compiled) | A | `2,906.0` | `15.78` / `8.11` | **prune compiled opponent** on `E6` speed (`0.952×` vs learner-only `3,054.1`) and top-1 parity (`1,533/1,536` top-1 matches, `3` rank flips, `max_kl=0.433`) |
| `E6-compiled-learner-eager-opponent` (`N=1024`, `g=1`, `t=12`) | A | `3,054.1` | `14.54` / `7.94` | **keep (Track A winner -> `1.881×` paired)** |
| `E4-N1024-g1-t16-compile-learner` (`N=1024`, `g=1`, `t=16`) | B | `3,665.6` | `10.29` / `7.60` | **Track B finalist (`2.069×` paired; parked as opt-in diagnostic flag per owner decision 2026-12-06)** |

### pure-Rust parallel `SearchPool::step_many` throughput (`bench-search`, 2026-12-07 — **measurement**)
- **host & toolchain:** AMD Ryzen 7 5800X (8C/16T), Windows 11 Pro N `10.0.26300` (`x86_64-pc-windows-msvc`), `rustc 1.100.1 (20ddd0171 2026-11-25)`, `--release`, commit `3baebc3`, `RulesetVersion::Standard2026_02`, Worlds 2026 Masters Finals, `MAX_SEARCH_THREADS = 256` (zero `unsafe`, zero external deps, zero ABI break).
- **results:**
  - `n=128` children/call: `threads=1` `3.98 ms` (`33.8k` children/s) -> `threads=8` **`1.05 ms`** (**`113.9k` children/s**, **`3.37×`**), identical state digest `c4f8c5426001a06d`.
  - `n=256` children/call: `threads=1` `7.26 ms` -> `threads=8` **`2.29 ms`** (**`105.2k` children/s**, **`3.25×`**), identical state digest `0877ee3695337579`.
  - standalone Python FFI smoke (`ObsMode::ServedLiveMasked`, `n=128`, `prizeline_ffi.dll` `3baebc3` SHA-256 `3e5d526a5991c165a95bf0f7d7fd2c60516317b1359531cb3f64b69aa2bd2689`): `threads=1` `2.53 ms/call` -> `threads=8` **`0.88 ms/call` (`2.88×`)**, bit-exact records.

### external PyTorch RL consumer full-pool parity & Linux CUDA `L4` cutover gates (2026-12-07 — **measurement**)
- **RTX 3080 512-game parity gates (`d7bb431`):** `75/75` CUDA adapter tests (`3.84s`); `512`-game mirror parity `79.30%` vs reference `82.03%` (paired diff `-2.73 pp [-7.42, +2.15]`); `512`-game `147`-deck field parity `87.89%` vs reference `86.52%` (paired diff `+1.37 pp [-2.54, +5.47]`).
- **Linux CUDA `NVIDIA L4` (`23,034 MiB`, `12` vCPUs, `torch 2.14.1+cu130`, `libprizeline_ffi.so` built at `3baebc3` with `rustc 1.100.1`, SHA-256 `010a747678a1b9fd07bf62a4bc20a7a5a7dc06c3437b89973693f633d3eca135`, `seed=20261207`):**
  - **unit & standalone isolation gates:** CUDA adapter suite **`75/75` OK** (`10.14s`); standalone reference-free observation-contract isolation suite **`12/12` OK** (`5.18s`).
  - **parallel CRN-PIMC search (`W=8, K=4, steps=12`, `32` pairs / `64` games, `bf16`, `8` threads, `0` censored):** `prizeline` `85.94%` WR (`55W-9L`, 95% CI `[78.12%, 93.75%]`) vs reference `87.50%` WR (`56W-8L`, 95% CI `[79.69%, 95.31%]`, `-1.56 pp`); total wall **`118.20s` vs `223.51s` (`1.891×`)**, search wall **`101.30s` vs `204.90s` (`2.023×`)**, **`0.54` vs `0.29` games/s**, per-state throughput **`4,398.9` vs `3,307.0` positions/s (`1.330×`)**, amortized **`45.08 ms` vs `69.41 ms`** per searched decision (**`1.540×`**). *(wall speedup combines `1.33×` faster per-position evaluation with `24%` fewer searched decisions because `prizeline` deduplicates identical physical-copy option rows, allowing the `0.95` confidence gate to fire more often without degrading winrate.)*
  - **high-batch compiled `bf16` PPO (`N=1,536`, `12` threads, `--compile-fast --rollout-defer-sync --cohort-drain`, `3` updates, `~440k` dec/update on u2–u3):** `prizeline` total wall **`465.9s` vs `551.9s` (`1.185×`)**; steady u2–u3 mean **`2,637` vs `2,407` dec/s (`+9.6%`)**, collection **`47.6s` vs `63.6s` (`1.338×` faster collection)**, optimizer `119.7s` vs `121.7s` (`72%` of L4 update wall time); matching value loss (`0.088–0.095` vs `0.089–0.091`), KL (`0.0044/0.0102/0.0171` vs `0.0043/0.0097/0.0166`), and clip fraction (`0.047/0.078/0.104` vs `0.046/0.076/0.102`).

### workspace verification snapshot (2026-12-07 — **measurement**)
historical correctness and inventory snapshot. see the [current catalog check](#standard-registry-check) for the counts quoted in the README. the timings below are single launches.
- **host & toolchain:** AMD Ryzen 7 5800X (8C/16T), Windows 11 Pro N `10.0.26300` (`x86_64-pc-windows-msvc`), `rustc 1.100.1 (20ddd0171 2026-11-25)`, engine sources at commit `3baebc3`, `RulesetVersion::Standard2026_02`. Miri ran on `rustc 1.102.0-nightly (522d96a57 2026-12-05)`.
- **tests:** `cargo test --workspace --no-fail-fast` (dev profile): **`1,046` passed, `0` failed, `0` ignored**, including `ip_firewall`, `workspace_policy`, `10` synthetic and `12` Worlds 2026 tactical-puzzle tests. `cargo clippy --workspace --all-targets -- -D warnings`: `0` warnings.
- **Miri:** `cargo +nightly miri test -p prizeline-ffi --lib`: **`8/8` passed** (`153.09s`).
- **release FFI artifacts (`3baebc3`):**
  - Windows `x86_64`: `prizeline_ffi.dll` (SHA-256 `3e5d526a5991c165a95bf0f7d7fd2c60516317b1359531cb3f64b69aa2bd2689`).
  - Linux `x86_64`: `libprizeline_ffi.so` (built on Linux `x86_64` with `rustc 1.100.1`, `2,897,888` B, SHA-256 `010a747678a1b9fd07bf62a4bc20a7a5a7dc06c3437b89973693f633d3eca135`).
- **registry inventory (`prizeline-cli -- coverage`):** `458` definitions (`434` distinct names), `856` catalog printings, provenance status `359` `Verified` / `99` `Draft`, `568` admitted programs using `95` of `100` opcodes. external 147-deck / 453-card 2026 Standard pool coverage: **`453/453` (`100.00%`)** cards and **`147/147` (`100.00%`)** decks.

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
- **paired cli mode:** `bench-search` and `bench-env` accept `--windows N [--order-seed U64] [--flush-llc-mb MB] [--vs "<B flags>"]`: two independently built variants run fixed equal work per window in balanced randomized AB/BA order, a read-only LLC scrub runs before every timed segment (outside timing), and each window prints raw seconds, throughput, B/A ratio, and both state digests; the summary reports the paired gmean B/A ratio with a 2,000-resample window bootstrap 95% CI. omitting `--vs` is an A/A null check and exits non-zero on any digest mismatch. without `--windows` the single-pass output is unchanged.

### pre-registered optimization gates

| optimization | question & baseline | retain / prune rule |
|---|---|---|
| **undo journal vs snapshot** | does worker-local before-image journaling beat `2,816 B` snapshot restore on representative full search backtracking? | retain journaling **only** if `>= 20%` faster at equal expanded edges and within agreed per-worker RAM budget; otherwise delete journal code. |
| **hardware ceiling (`perf stat`)** | on a pinned Linux host, compare observed decisions/s against copy-bandwidth and INT8/FP32 FLOP ceilings from measured bytes/decision and ops/decision | publish cycles/decision, IPC, branch misses, L1d/LLC misses, unavailable counters, and queue-idle vs execution split. |
| **league runtime & Amdahl roof** | compare `bare step` -> `replay + obs pack` -> `native FP32 opp` -> `native INT8 opp` (plus optional external-IPC baseline) at equal policy precision and action equivalence | retain custom lock-free ring buffers **only** if they beat a standard bounded channel on full-league throughput or p99 latency under a preregistered target. adopt INT8 only after verifying legal-action ranking and paired game-outcome parity. |
| **Cranelift JIT (v0.4+)** | does JIT compilation beat the flat bytecode VM on the frozen deck corpus? | do not start unless `perf` proves bytecode dispatch dominates full decision time; retain only if end-to-end throughput improves and trace equivalence passes 100%. |

### v0.3 byte-reduction & `+50%` speedup campaign (pre-registered 2026-12-09)
- **question:** do zero-alloc `infoset_hash`, native-dtype direct obs writes, and tail-only padding zeroing raise throughput `>= 1.50×` cumulatively with zero output change?
- **baselines (`cb5160f`, **measurement**):** AMD Ryzen 7 5800X (8C/16T), Windows 11 Pro N `10.0.26300` (`x86_64-pc-windows-msvc`), `rustc 1.100.1 (20ddd0171 2026-11-25)`, `--release`, `RulesetVersion::Standard2026_02`. targets are `1.50×` baseline, rounded up.

| workload | configuration | baseline | target (`>= 1.50×`) |
|---|---|---:|---:|
| `bench-env` (`worlds2026`, `slots=256`, `obs_mode=masked`, `seed=202602`, trace hash `b391848274b105f7`) | `1T`, `g=1`, `split` | `27,212` dec/s (`encode=8.69 ms`, `step=0.68 ms`) | `>= 40,818` dec/s |
| | `8T`, `g=1`, `split` | `83,569` dec/s (`encode=2.78 ms`, `step=0.26 ms`) | `>= 125,354` dec/s |
| | `8T`, `g=2`, `fused` | `109,573` dec/s (`encode=2.20 ms`, `step=0.36 ms`) | `>= 164,360` dec/s |
| `bench-search` (`worlds2026`, `obs_mode=masked`, `depth=48`, `seed=202602`) | `batch=128`, `1T` (digest `5229ed3a70eb3c04`) | `34,098` ch/s (`3.754 ms`/call) | `>= 51,147` ch/s |
| | `batch=128`, `8T` (digest `5229ed3a70eb3c04`) | `117,610` ch/s (`1.088 ms`/call) | `>= 176,415` ch/s |
| | `batch=256`, `8T` (digest `d63fececc710d47a`) | `118,602` ch/s (`2.159 ms`/call) | `>= 177,903` ch/s |
| `soak` (`standard-all`, `20k` games, `8T`, `verify_every=0`, `noninterference_every=0`, `seed=20261206`, `trace_xor=4c60c8dd1ddadf7f`) | — | `1,329,794` dec/s (`7,588` games/s) | `>= 1,994,691` dec/s |

- **parity (blocks every campaign PR):** 100% bit-exact on every golden above (`trace_hash`, search `digest`, `trace_xor`) and in `crates/prizeline-env/tests/parity_prereg.rs` (synthetic fixtures, goldens frozen on `cb5160f`): `VecEnvPool` `OutBuffers::digest()` / `row_digest()` folds, `1W/1g == 4W/1g` bytes and `== 4W/2g` rows; `SearchPool::step_many` record and buffer digests, `1T == 4T`; `PlayerView::infoset_hash` fold plus hidden-permutation invariance; binary16 round-to-nearest-even and `i8`/`i16` clamping against an independent reference; padding rows `[count, cap)` of every array bit-zero on every reused-buffer tick. also conservation, noninterference, canaries, Miri `9/9`, `ip_firewall`, and `workspace_policy`. a golden is never re-blessed inside an optimization PR.
- **retain / prune:** each PR keeps its change only if paired AB/BA `--windows 10 --flush-llc-mb 64` gmean `B/A` has a 95% bootstrap CI lower bound `> 1.00×` on the workloads it targets and no other row regresses with CI upper bound `< 1.00×`. the campaign succeeds only if final vs `cb5160f` reaches `>= 1.50×` on each row; rows that miss are reported as misses, not dropped.

#### v0.3 campaign confirmation (`cb5160f` vs `bea722d`, PRs #4–#8, 2026-12-09 — **measurement**)
- **host & toolchain:** AMD Ryzen 7 5800X (8C/16T), Windows 11 Pro N `10.0.26300` (`x86_64-pc-windows-msvc`), `rustc 1.100.1 (20ddd0171 2026-11-25)`, `--release`, `RulesetVersion::Standard2026_02`.
- **protocol:** 10 balanced randomized AB/BA cross-binary windows per row (`order_seed=20261209`, 1 warmup + 10 timed pairs, `64 MiB` read-only LLC scrub before every timed segment, 2,000-resample percentile bootstrap 95% CI; `1.5s`/segment for `bench-env`/`bench-search`, full `20k` games for `soak`). every window (20/20 per row) asserted bit-exact golden parity.

| workload | A (`cb5160f`) mean | B (`bea722d`) mean | paired gmean `B/A` (95% bootstrap CI) | absolute target | golden (20/20) | verdict |
|---|---:|---:|---:|---:|---|---|
| `bench-env` `1T`, `g=1`, `split` | `22,790` dec/s (`enc=10.51 ms`) | **`41,233` dec/s** (`enc=5.62 ms`) | **`1.802×`** `[1.684, 1.925]` | `>= 40,818` | `b391848274b105f7` | **PASS** |
| `bench-env` `8T`, `g=1`, `split` | `85,089` dec/s (`enc=2.82 ms`) | **`177,752` dec/s** (`enc=1.31 ms`) | **`2.075×`** `[1.970, 2.215]` | `>= 125,354` | `b391848274b105f7` | **PASS** |
| `bench-env` `8T`, `g=2`, `fused` | `93,218` dec/s (`enc=3.32 ms`) | **`170,243` dec/s** (`enc=1.77 ms`) | **`1.827×`** `[1.763, 1.893]` | `>= 164,360` | `b391848274b105f7` | **PASS** |
| `bench-search` `batch=128`, `1T` | `35,785` ch/s | **`58,561` ch/s** | **`1.639×`** `[1.577, 1.699]` | `>= 51,147` | `5229ed3a70eb3c04` | **PASS** |
| `bench-search` `batch=128`, `8T` | `123,377` ch/s | **`226,927` ch/s** | **`1.847×`** `[1.781, 1.904]` | `>= 176,415` | `5229ed3a70eb3c04` | **PASS** |
| `bench-search` `batch=256`, `8T` | `115,834` ch/s | **`239,237` ch/s** | **`2.065×`** `[2.012, 2.114]` | `>= 177,903` | `d63fececc710d47a` | **PASS** |
| `soak` `standard-all`, `20k` `8T` | `1,474,898` dec/s | **`2,703,351` dec/s** | **`1.833×`** `[1.811, 1.863]` | `>= 1,994,691` | `4c60c8dd1ddadf7f` | **PASS** |

- **campaign verdict:** **7/7 PASS** (`1.639×–2.075×`, every 95% CI lower bound `>= 1.577×` above `1.50×`, every absolute target cleared, `1,079/1,079` workspace tests incl. `parity_prereg 4/4`, `ip_firewall 6/6`, `workspace_policy 4/4`, `0` clippy warnings, and `cargo +nightly miri test -p prizeline-ffi --lib` **`9/9` passed**). landed across PRs `#4` (`0775329`), `#5` (`5ba7f00`, `-647` LOC), `#6` (`c72efd3`), `#7` (`e4a4d15`), and `#8` (`bea722d`).

### v0.4 slice R1: hoisted board-wide retreat-grant scan in obs encode (pre-registered 2026-12-11)
- **profile (`36d187b`, **measurement**, single 2s launch, `Instant` stage probes, not a benchmark):** `bench-env worlds2026 1T g=1 split native`: encode ≈ `1.75 s` of `2.0 s`; F2 body rows `779 ms`, of which `effective_retreat_cost` `371 ms` (~`4.2 µs`/decision) and `effective_hp` `125 ms`. memset/copy traffic is only ~`16 KB`/decision (copy `5.1 KB`, tail-zero `6.2 KB`, slab zero-fill `5.1 KB`) ≈ `1.5 µs` at ~`10 GB/s`, so a literal-byte slice is capped near `~6–10%`; the hotspot is the O(bodies × 18) `root_effects` board scan for `ZeroRetreatForBoardFilter` grants that every body's retreat cost repeats.
- **mechanism:** collect the grant passives (and their source seat) from the 18 board roots once per decision; each body tests that list. sources' gated conditions depend only on the source slot, and every call is `&self`-pure, so values are identical.
- **proxy (replaces the literal-byte proxy; work, not bytes):** board-scan `root_effects` calls per encoded decision, predicted from `bodies × 18` to `18`: `>= 85%` reduction, deterministic on the frozen seed.
- **null:** paired gmean `B/A = 1.00` on `bench-env 1T g=1 split masked`.
- **protocol:** `bench-env --windows 10 --flush-llc-mb 64 --vs` cross-binary, `1.5 s`/segment, `seed=202602`, golden `trace_hash b391848274b105f7` every window; rows `1T g=1 split`, `8T g=1 split`, `8T g=2 fused` (masked), plus `bench-search batch=128 1T` digest `5229ed3a70eb3c04` as a no-regression row.
- **parity:** batched cost equals `effective_retreat_cost` for all 18 slots at every decision of 100 random Worlds 2026 games (grant-active slots counted `> 0`), `parity_prereg`, full workspace tests, clippy.
- **retain / prune:** keep only if the `1T` row's 95% bootstrap CI lower bound `> 1.00×` and no row's CI upper bound `< 1.00×`; predicted (**prediction**) `~1.05–1.15×` on `1T` by Amdahl (`~15–20%` of tick time, `~85%` removed). otherwise revert.
- **result (2026-12-11, `36d187b` vs this slice, **measurement**):** AMD Ryzen 7 5800X (8C/16T, shared with concurrent sprint agents), Windows 11 Pro N `10.0.26300`, `rustc 1.100.1`, `--release`, `seed=202602`, masked, `slots=256`. cross-process paired driver (1 warmup + 10 windows, randomized order seed `20261211`, `1.5 s`/segment, no LLC scrub, 2,000-resample bootstrap); `trace_hash b391848274b105f7` on both binaries in `60/60` segments.
  - `1T g=1 split`: `37,489` -> `41,792` dec/s, gmean **`1.115×`** `[1.084, 1.147]` (gate row: **pass**).
  - `8T g=1 split`: `205,179` -> `220,406` dec/s, `1.069×` `[0.994, 1.151]` (no regression).
  - `8T g=2 fused`: `244,481` -> `265,331` dec/s, `1.085×` `[1.054, 1.120]`.
  - `bench-search batch=128 1T depth=48` (balanced `5 AB / 5 BA`): `62,899` -> `68,119` ch/s, `1.094×` `[1.025, 1.201]`, median window `1.054×`; window `w2` is a host-noise outlier (A `41,116` ch/s, ratio `1.584×`); `digest 5229ed3a70eb3c04` in `20/20` segments (no regression).
  - proxy: board-scan `root_effects` calls fall from `18` per body to `18` per decision by construction; not counted at runtime.
  - parity: `effective_retreat_costs == effective_retreat_cost` on `342,036` slot checks (100 Worlds games) and on a scripted root-grant state; mutations (dropped grants, wrong source seat) fail the scripted test, and random Worlds play never reaches a root grant. workspace `1,082` passed / `0` failed, `parity_prereg 4/4`, clippy `0`.
  - deviations: `bench-env` windows were `8 AB / 2 BA`, not balanced; no in-binary LLC scrub.
  - **verdict: retain.**

### v0.4 slice R2: fused same-slot retreat-cost pass in legal generation (pre-registered 2026-12-11)
- **profile (`09ff73a`, **measurement**, single launches with temporary `Instant` stage probes, not a benchmark; AMD Ryzen 7 5800X, Windows 11 Pro N `10.0.26300`, `rustc 1.100.1`, `--release`):**
  - `bench-search worlds2026 batch=128 1T masked depth=48 seed=202602` (`3 s`): of `2,828 ms` inside `step_many`, encode (`encode_packed`) `1,290 ms` (46%), parent clone / hidden permutation `443 ms` (16%), child `legal_map` `296 ms` (10%), mask-key `infoset_hash` `214 ms` (7.6%, ~`1.2 µs`/child), adapter apply + chance `190 ms` (7%), batch `assemble` `111 ms` (4%), id insert `17 ms`. `native` mode: `infoset_hash` `6 ms`, the rest unchanged.
  - the search hypotheses are already resolved on `main`: masked children never build a `PlayerView` (`MatchState::infoset_hash` streams the same byte stream without allocating, since v0.3), and it calls `legal_actions` only at `ChooseEndEffect`/`ChooseTrigger` prompts, the only place the view hashes them; `fill_visible_card_refs` already reuses the per-worker `EncodeScratch`. eliminating `infoset_hash` outright caps the masked `step_many` gain at `1/(1-0.076) = 1.08×` (**prediction**), so no slice is opened on it. encode is out of scope for this slice.
  - `soak standard-all 5k games 1T seed=20261206 verify_every=0 noninterference_every=0` (`2.22 s`): `fill_legal_actions` `1,269 ms` (57%), `apply_verified_action` `778 ms` (35%), chance `93 ms` (4%). soak already fills one reused `ActionList` per decision and applies with `apply_verified_action` (no re-generation, no `MatchState` copy). inside Main legal generation: hand cards `402 ms`, abilities `87 ms`, **retreat `456 ms`**, attacks `350 ms`, canonicalize `75 ms`. the retreat block reaches `effective_retreat_cost(Active)` on `613,548` of `678,224` Main decisions at ~`0.69 µs`/call (`422 ms`, ~19% of soak time).
- **mechanism:** `retreat_cost_with` walks `slot`'s host effects (root passives + attachments + a Stadium tools-disabled check) in three separate passes (`ZeroRetreatIfNoEnergy`, own-Active `RetreatCostIncreaseWhileActive`, `RetreatCostReduction`). fuse them into one pass that records the flag and the two clamped sums. every query is `&self`-pure (`MatchState` has no interior mutability), saturating `u8` additions commute, and so do the subtractions applied after them, so the cost is bit-identical. a second variant (folding the 9-slot opponent-increase scan into an eager 18-slot board pass) was prototyped and dropped before pre-registration: it was slower (`320–326 ms` vs `285–295 ms` probed) because it defeats the early returns.
- **proxy (work, deterministic):** host-effect passes per Active retreat-cost call, from `4` to `2`.
- **null:** paired gmean `B/A = 1.00` on the target row.
- **protocol:** cross-binary paired driver (A = `09ff73a`, B = this slice), 10 balanced randomized AB/BA windows (`order_seed=20261211`), fresh process per segment, 64 MiB read-only LLC scrub in the driver before every timed segment (outside timing), 2,000-resample percentile bootstrap 95% CI of the window log-ratio mean; every segment must reproduce its golden or the run is void. rows:
  - **target:** `soak --corpus standard-all --games 20000 --threads 8 --seed 20261206 --verify-every 0 --noninterference-every 0`, `trace_xor 4c60c8dd1ddadf7f`.
  - **no-regression:** `bench-search --batch 128 --threads 1 --obs-mode masked --seconds 1.5` and `--threads 8`, `digest 5229ed3a70eb3c04`; `bench-env --slots 256 --threads 1 --groups 1 --api split --obs-mode masked --seconds 1.5`, `trace_hash b391848274b105f7`.
- **parity (tests first):** `vm::tests::retreat_oracle` keeps the pre-fusion `effective_retreat_cost` verbatim as an oracle and compares it with `effective_retreat_cost` and `effective_retreat_costs` on all 18 slots of 4,000 randomized boards (retreat passives on roots and tools, `both_actives`, concealed roots, ability locks, Stadium tool shutdown and grants, `ElementFreeRetreat` energy, base costs and amounts up to `255`); the test fails if saturation, reduction, own-`both_actives`, or concealed-own-Active branches are never reached. also the existing per-game batched-vs-single checks, `parity_prereg`, full workspace tests, clippy `-D warnings`.
- **retain / prune:** keep only if the target row's 95% CI lower bound `> 1.00×` and no row's CI upper bound `< 1.00×`; otherwise revert. predicted (**prediction**) `~1.03–1.07×` on soak (≈19% of time, ~30% of it removed), `~1.00–1.02×` on the bench-search and bench-env rows.
- **result (2026-12-11, `09ff73a` vs `ef06663`, **measurement**):** AMD Ryzen 7 5800X (8C/16T, shared with a desktop game client at ~26% host load and concurrent agents), Windows 11 Pro N `10.0.26300`, `rustc 1.100.1 (20ddd0171 2026-11-25)`, `--release`. cross-binary driver as pre-registered: 1 warmup pair + 10 balanced windows (`5 AB / 5 BA`, `order_seed=20261211`), fresh process per segment, 64 MiB scrub before every segment, 2,000-resample percentile bootstrap. every segment (`22/22` per row) reproduced its golden.
  - **target** `soak standard-all 20k 8T`: `2,537,041` -> `2,681,377` dec/s, gmean **`1.057×`** `[1.042, 1.073]`, `trace_xor 4c60c8dd1ddadf7f` (gate row: **pass**).
  - `bench-search batch=128 1T masked`: `67,201` -> `70,669` ch/s, `1.052×` `[1.030, 1.075]`, `digest 5229ed3a70eb3c04`.
  - `bench-search batch=128 8T masked`: `269,739` -> `280,930` ch/s, `1.041×` `[1.029, 1.052]`, `digest 5229ed3a70eb3c04`.
  - `bench-env 1T g=1 split masked`: `63,703` -> `68,461` dec/s, `1.075×` `[1.062, 1.088]`, `trace_hash b391848274b105f7` (encode's own retreat-cost calls also go through the fused pass).
  - parity: `retreat_oracle` passes and fails under all three mutations tried (dropped concealed-own guard, truncating sum, non-`both_actives` own increase); workspace `1,089` passed / `0` failed / `0` ignored; clippy `-D warnings` `0`.
  - deviations: the driver is external Python (`--windows`/`--vs` in-binary mode compares flags, not binaries); the host was not idle.
  - **verdict: retain.**

---

### shared registry and fused batch delivery (pre-registered 2026-12-12)

Freeze the legacy simulation at `2334ad2`. Changes to what a policy observes are opt-in and tested separately. Do not replace a legacy golden. These CPU tests cannot establish a learner speedup.

- **R3, registry.** Does validating and sharing the immutable rules once per pool speed up repeated cohort reset? Compare the original and candidate release binaries on the same machine. Use the full Standard registry, Worlds finals decks in both seat orders, seed 202602, 256 slots, one group and 8 workers. Time whole `reset_all` calls after warmup. Count successfully initialized matches/s. Require identical starting states, invalid deck rejection, one shared rules allocation and independent physical mappings. Check masked split Worlds 256-slot 8-worker decisions/s as the regression control.
- **R4, delivery.** Does a single fused dispatch improve 8-worker masked Worlds delivery without shrinking the policy batch? Compare one-group split and fused on the same revision, 256 slots, seed 202602. Use the same action and refill stream. Measure active decisions/s. Require identical full rows, legal maps, records, terminal events, generation ownership, and recoverable capacity errors. Treat bucketing as a layout choice. Check inverse maps, padding waste, and semantic equality independently of timing.
- **Protocol.** Use the section 2 paired protocol above, release profile, 10 pairs of 30 s per arm on independent launches, balanced randomized order (seed 20261212), warmup and a 64 MiB cache scrub. Report paired geometric mean and 2,000-resample percentile 95% interval. Retain an optimization only with lower bound above 1.00 and no regression control upper bound below 1.00. Stop on any parity failure. Leave unproven delivery options opt-in, with no performance claim. Reject a default change on inconclusive evidence.

#### CPU protocol and scope

**measurement** · 12 December 2026 UTC · Ryzen 7 5800X (8C/16T), Windows 11 Pro N 10.0.26300, `x86_64-pc-windows-msvc`, rustc 1.100.1 (20ddd0171), release level 3, thin LTO, one codegen unit, unwind. The host was shared. The harness used idle priority and affinity `0xffff` with no exclusive cores. All arms used legacy rules and observations, `Standard2026_02`, seed 202602, 256 slots and eight workers.

- **Reset** uses [bench_reset](../crates/prizeline-cli/examples/bench_reset.rs) from `00a937a` in every build. Alternate the seat assignment across slots. Three full resets warm the pool. Each timed reset includes deck binding, dispatch, shuffling and dealing up to the first decision for all slots. Registry and pool construction are outside the timer. Each launch verifies the physical mappings and a digest of all 256 initial states before and after timing.
- **Stepping** uses `bench-env --workload worlds2026 --slots 256 --threads 8 --groups 1 --api split --obs-mode masked --seed 202602 --seconds 30` and the same command with `--api fused` for R4 B. The driver warms up for eight ticks, continuously refills completed slots, and counts actions for live slots. This uses the smaller Finals catalog. R4 compares the Rust calls behind the C API. No policy routing, FFI, device transfer, model or optimizer enters this timer.
- **Uncertainty** uses the [paired driver](../crates/prizeline-cli/src/paired.rs) with a separate process per arm. The six original comparisons use the same order (`BA AB AB AB BA BA BA AB AB BA`). Rates are geometric means. The interval resamples whole pairs, conditional on this host and fixed action stream. The two primary endpoints are reset and fused. The other rows check noise, isolation and regressions. Reported intervals are pointwise. Runs of the same stream do not supply independent evidence about game outcomes.

#### Paired CPU results

**measurement** · [all launches and replay checks](bench-rl-20261212.csv). The initial six comparisons were `null`, `binding`, `control`, `reset`, `steady`, `fused` in that order. Each used 10 pairs. The primary comparison uses `2334ad2` as the original and `d38780f` as the integrated build. Each interval below is a paired 95% percentile interval for B/A.

- **R3 passed.** Full-catalog reset rose from 5,569 to 1,015,465 matches/s, **182.35×** [179.65, 185.73]. A 256-slot reset took about 46.0 ms vs 0.252 ms at those rates. The masked split control on the 42-definition Finals registry rose from 289,543 to 301,206 decisions/s, **1.0403×** [1.0345, 1.0464]. Both comparisons favored B in all ten pairs.
- **R4 passed.** On `d38780f` the split and fused APIs delivered 301,445 and 313,850 decisions/s, **1.0411×** [1.0371, 1.0449]. The fused path won all ten pairs. It remains caller-selected. The split vs fused comparison does not test ticket scheduling. Do not multiply the separate effects into a measured end-to-end gain.
- **Isolation.** Testing only the registry change (`5dd1f12`, based on `bb4c88e`), with the same reset example as the other arms, gave 5,515 to 1,041,000 matches/s, **188.77×** [186.20, 191.10]. Its masked split control gave 290,425 to 302,416 decisions/s, **1.0413×** [1.0374, 1.0457].
- **False positive.** The original split executable compared with itself gave **0.9948×** [0.9919, 0.9972]. A separate diagnostic declared after that result repeated the same A/A test with order seed 20261213 (`null-repeat`) and gave **1.0023×** [0.9982, 1.0066]. The first interval excluded equality even though the labels had no effect on the executable. Keep both results. Treat sub-percent changes as unresolved on this host. No window was dropped or corrected for the observed offset.
- **Supplemental workload.** After the first six rows, a new comparison (`full`) kept the same Finals actions, split API and R3 builds, with all 480 Standard definitions resident on both sides. Throughput rose from 218,474 to 293,699 decisions/s, **1.3443×** [1.3357, 1.3535]. The order-specific ratios were 1.3520× AB and 1.3367× BA. All ten pairs favored B. This diagnostic was specified separately before timing and had no role in the primary gates. The timed harness substituted the full catalog before pool creation and checked the definition and program prefixes. `b61cd7d` exposes this workload as `--workload worlds2026-full`. It still plays only the two Finals decks.

**simulation and checks.** Reset launches matched `247ff59e74082083`. Every eight-tick warmup matched `b391848274b105f7`. Timing stops after a whole tick, so the faster arm usually takes more actions. A separate fixed-work replay checked all 118 distinct stop ticks from the 120 steady-state launches. Six configurations (the original and integrated builds with both registries, isolated binding, and integrated fused delivery) matched at every endpoint. The digest covers all records, buffers including padding, actions, refills and finishes each tick. At 37,193 timed ticks it was `00903b0c24b2a20f` with 9,474,117 timed decisions and 47,291 finishes.

Each launch reproduced its decision, completion and resize counts in replay. There were zero censors in the replay, 199.80–199.92 decisions per finished game and 251–256 slots still live at cutoff. Finished lengths include the opening eight ticks. Continuous refill does not drain a training cohort. The CSV records raw elapsed seconds, units of work, rates, pair ratios and replay counts. Only the untimed replay computes the full-stream hashes. Independent recomputation of the paired estimates and bootstrap endpoints from the raw logs matched to six decimal places. Dropping any single pair gave 181.10–183.18× on reset, 1.0382–1.0419× on the split regression check and 1.0403–1.0425× on fusion.

#### Simulation and consumer checks

**simulation** · synthetic decisions on the same Windows host and toolchain. Engine `d38780f`, C boundary `53be285`. These revisions have identical engine and CLI sources. The latter adds the v2 spectator field and its test. The [linked C consumer](../crates/prizeline-ffi/tests/consumer.c) also ran against the Linux x86-64 library.

- **Full catalog.** With seed 202602, 22 imported lists from events 587, 586 and 574 faced both Finals decks in both seat orders. Within each simulation version, 1-worker split and 4-worker fused (one or two groups) agreed across 88 games and 19,329 decisions after restoring slot order, with no censors. The resolving Item or Supporter was already in discard at 3,948 prompt observations in v1 and zero in v2. Those are repeated observations of effects. On synthetic boards covering 314 creature definitions, the Ability flag disagreed with the core printed-Ability predicate three times in v1 and zero in v2. This checks internal consistency.
- **Frozen consumer.** With the same pinned card map and descriptor/3, the frozen DLL (`cb5160f`) and new v1 matched on records, tensors, sampled legal ordering, critic bags and outcomes. Ten synthetic seed pairs (740000–740009, both seat orders) covered 4,072 decisions and 3,072 sampled search rows. The clock-only option removed 3,032 metadata mismatches without changing tensors because that descriptor omits `ReadoutDecisionIndex`. Full v2 first diverged in search tensors at tick 4 and actor tensors at tick 5, counting from zero. Keep v2 evaluation separate.
- **Catalog compatibility.** All 147 consumer decks reset in each build. The external fixture initially rejected both DLLs because it knew only the 374- and 458-definition stages. The updated 480-definition check resolves 897 keys on the frozen DLL and 907 on the candidate. Refreshing the stale 856-key lookup in memory was idempotent and preserved all 481 external ID mappings. The training map stayed byte-identical.
- **Two-group rollout.** In separate CPU processes on the same Windows host, `cb5160f` and `53be285` used the scaled v1 wrapper, Rust masking, one worker, Python 3.12.10, NumPy 2.4.5 and PyTorch 2.11.0+cu128. Synthetic legal choices used seed 20262204 across 16 seat-swapped pairs from the 147-deck pool. All 530 tick hashes matched across records, active slots, seats, tensors, critic bags and actions. All 32 games finished with identical outcomes over 6,935 decisions, with no censors. This is a separate check from the timed L4 run.
- **Policy routing.** Compare a single-worker unscheduled pool against two groups and three workers, independently in v1 and v2. Seeds 741000–741020 yielded 4,843 decisions, 21 completed games, zero censors and 76 short waits per version. All 24 arrays, padding, critic bags, slot and seat mappings, and completions agreed after undoing row permutations. The lanes initially tied at tick 283. Exchanging whole episodes 9 and 13 in both arms exercised 12 ticks with one empty lane. This repeats the same games. Neither sample exercised extra attacks.
- **Shape calculation** on the original 21 games with five policy IDs and rounding to multiples of eight gives 18,832 planned rows with separate padding and 10,688 with joint padding if both groups are ready. GPU time and the effect of waiting for another group are unknown.

## 3. research & search gates (v0.3)

| experiment | estimand & baseline | promotion / stop rule |
|---|---|---|
| **exact solver verification** | Kuhn & Leduc game values + Tier 0a Micro-TCG exported to Gambit `.efg` and verified in OpenSpiel | must match OpenSpiel best response and `NashConv` to `1e-9`; DCFR reaches `NashConv <= 1e-4` on Tier 0a. |
| **turn-switch bias diagnostic** | measure `v(s) + v(s')` on deterministic end-turn edges with rollout-labelled values | diagnose value-head antisymmetry vs search backup/chance error before re-opening variable-depth PUCT. |
| **search ladder promotion** | CRN-PIMC -> IS-MCTS -> batched Gumbel PUCT -> safe depth-limited solving | a rung promotes to Tier 1b only if it lowers Tier 0 `NashConv` at equal search budget AND wins paired seat-swapped head-to-head with 95% bootstrap CI excluding zero. |
| **belief calibration** | Layer 2 (archetype prior + policy-reweighted particle filter) vs Layer 1 (exact uniform-consistent constraints) | report held-out NLL, Brier score, and calibration curve; Layer 2 must beat Layer 1 to claim improvement. |
| **TCGMasters parity curve** | frequency-weighted fraction of trailing-90-day Limitless top-cut complete decklists importable and executable | gate v0.4 full-parity push on empirical card count for 90% coverage (`<= ~500–600` cards) and op-saturation (`< 1` new op per `20` cards). |
