use std::time::{Duration, Instant};

use crate::paired;
use prizeline_core::{RngDomain, keyed_u64};
use prizeline_env::{
    CardPool, EnvError, FinishedGame, ObsMode, OutBuffers, OutMeta, PoolConfig, SchemaDescriptor,
    StepInputs, VecEnvPool, VocabRemap, obs::rec,
};

const TRACE_TICKS: usize = 8;
const USAGE: &str = "bench-env [--workload micro|worlds2026|worlds2026-full] [--slots N] [--threads W] [--groups 1|2] [--api split|fused] [--obs-mode native|masked] [--seconds S] [--seed U64] [--ctde-priv] [--windows N [--order-seed U64] [--flush-llc-mb MB] [--vs \"<B flags>\"]]";

#[derive(Clone, Copy, PartialEq, Eq)]
enum Api {
    Split,
    Fused,
}

struct Options {
    api: Api,
    workload: String,
    config: PoolConfig,
    seconds: Duration,
    seed: u64,
}

impl Options {
    fn parse(mut args: impl Iterator<Item = String>) -> Result<Self, String> {
        let mut config = PoolConfig::new(256, 12);
        config.obs_mode = ObsMode::ServedLiveMasked(Default::default());
        let mut requested_api = None;
        let mut opts = Self {
            api: Api::Split,
            workload: "worlds2026".into(),
            config,
            seconds: Duration::from_secs(5),
            seed: 202602,
        };
        while let Some(flag) = args.next() {
            if flag == "--ctde-priv" {
                opts.config.ctde_priv = true;
                continue;
            }
            let val = args
                .next()
                .ok_or_else(|| format!("missing value for {flag}\n{USAGE}"))?;
            let invalid = || format!("invalid argument {flag} {val}\n{USAGE}");
            match flag.as_str() {
                "--workload"
                    if matches!(val.as_str(), "micro" | "worlds2026" | "worlds2026-full") =>
                {
                    opts.workload = val
                }
                "--slots" => opts.config.n_slots = val.parse().map_err(|_| invalid())?,
                "--threads" => opts.config.n_workers = val.parse().map_err(|_| invalid())?,
                "--groups" => opts.config.n_groups = val.parse().map_err(|_| invalid())?,
                "--api" if val == "split" => requested_api = Some(Api::Split),
                "--api" if val == "fused" => requested_api = Some(Api::Fused),
                "--seed" => opts.seed = val.parse().map_err(|_| invalid())?,
                "--seconds" => {
                    opts.seconds = Duration::try_from_secs_f64(val.parse().map_err(|_| invalid())?)
                        .map_err(|_| invalid())?
                }
                "--obs-mode" if val == "native" => opts.config.obs_mode = ObsMode::NativePlayerView,
                "--obs-mode" if val == "masked" => {
                    opts.config.obs_mode = ObsMode::ServedLiveMasked(Default::default())
                }
                _ => return Err(invalid()),
            }
        }
        if opts.seconds.is_zero() || opts.config.n_slots > i32::MAX as usize {
            return Err(format!(
                "seconds must be positive and slots must fit i32\n{USAGE}"
            ));
        }
        opts.api = requested_api.unwrap_or(if opts.config.n_groups == 1 {
            Api::Split
        } else {
            Api::Fused
        });
        Ok(opts)
    }
}

fn mix(seed: u64, index: u64) -> u64 {
    keyed_u64(seed, index, RngDomain::DrawChoice, 0)
}

struct Deck {
    defs: Vec<u16>,
    exts: Vec<i32>,
}

struct Lane {
    id: i32,
    lo: usize,
    buf: OutBuffers,
    games: Vec<u64>,
    trace: Vec<u64>,
    actions: Vec<i32>,
    refill_slots: Vec<u32>,
    refill: Deck,
    seeds: Vec<u64>,
    finished: Vec<FinishedGame>,
}

impl Lane {
    fn inputs(&self) -> StepInputs<'_> {
        StepInputs {
            actions: &self.actions,
            refill_slots: &self.refill_slots,
            refill_decks_def: &self.refill.defs,
            refill_decks_ext: &self.refill.exts,
            refill_seeds: &self.seeds,
        }
    }

    fn prepare(&mut self, deck: &Deck, seed: u64, trace: bool) {
        self.refill_slots.clear();
        self.refill.defs.clear();
        self.refill.exts.clear();
        self.seeds.clear();
        for (local, action) in self.actions.iter_mut().enumerate() {
            let slot = local + self.lo;
            let slot_seed = mix(seed, slot as u64);
            let mut record = self.buf.record(local);
            *action = -1;
            let mut digest = 0;
            if record[rec::LIVE] == 1 {
                let draw = mix(
                    mix(slot_seed, self.games[local]),
                    record[rec::DECISION_INDEX] as u64,
                );
                let visible_count = record[rec::VISIBLE_COUNT];
                if visible_count > 0 {
                    *action = (draw % visible_count as u64) as i32;
                }
                if trace {
                    digest = self.buf.row_digest(record[rec::BATCH_ROW] as usize);
                }
            } else if record[rec::TERMINAL] == 1 {
                self.games[local] += 1;
                self.refill_slots.push(slot as u32);
                self.refill.defs.extend_from_slice(&deck.defs);
                self.refill.exts.extend_from_slice(&deck.exts);
                self.seeds.push(mix(slot_seed, self.games[local]));
            }
            if trace {
                record[rec::BATCH_ROW] = 0;
                let h = record.into_iter().fold(digest, |h, v| mix(h, v as u64));
                self.trace[local] = mix(self.trace[local], mix(h, *action as u64));
            }
        }
    }

    fn accept(
        &mut self,
        pool: &mut VecEnvPool,
        result: Result<OutMeta, EnvError>,
        stats: &mut Stats,
    ) -> Result<(), EnvError> {
        let meta = match result {
            Err(EnvError::BufferTooSmall { req_cap }) => {
                let caps = std::array::from_fn(|i| {
                    self.buf.row_caps[i].max(req_cap[i].next_power_of_two())
                });
                self.buf =
                    OutBuffers::new(self.buf.widths, self.buf.n, caps, pool.config().ctde_priv);
                stats.grows += 1;
                pool.encode_sync(self.id, &mut self.buf.view())?
            }
            other => other?,
        };
        self.buf.take_meta(meta);
        Ok(())
    }
}

#[derive(Default)]
struct Stats {
    decisions: u64,
    games: u64,
    ticks: u64,
    grows: u64,
    step: Duration,
    encode: Duration,
}

struct Driver {
    pool_ruleset: prizeline_core::RulesetVersion,
    pool: VecEnvPool,
    lanes: Vec<Lane>,
    deck: Deck,
    seed: u64,
}

impl Driver {
    fn new(opts: &Options) -> Result<Self, String> {
        let spec = if opts.workload == "micro" {
            prizeline_cards_micro::tier_0a_match_spec()
        } else {
            prizeline_cards_standard::worlds_2026::try_build_worlds_2026_match_spec()
                .map_err(|e| e.to_string())?
                .0
        };
        let cards = if opts.workload == "worlds2026-full" {
            // Change only the registry resident during reset and refill. The
            // pinned decks must keep the same definition and program ids.
            let full = prizeline_cards_standard::compile_standard_card_pool()
                .map_err(|e| e.to_string())?;
            if !full.card_defs.starts_with(&spec.card_defs)
                || !full.programs.starts_with(spec.programs())
            {
                return Err("Standard catalog does not preserve the pinned Finals prefix".into());
            }
            CardPool {
                format: spec.format,
                programs: full.programs,
                predicates: full.predicates,
                card_defs: full.card_defs,
                display_names: Vec::new(),
            }
        } else {
            CardPool {
                format: spec.format,
                programs: spec.programs().to_vec(),
                predicates: spec.predicates.clone(),
                card_defs: spec.card_defs.clone(),
                display_names: Vec::new(),
            }
        };
        let vocab = VocabRemap::identity(&cards.card_defs);
        let ids = &spec.card_to_def[..usize::from(spec.card_count)];
        let deck = Deck {
            defs: ids.iter().map(|d| d.0).collect(),
            exts: ids.iter().map(|&d| vocab.ext_of_def(d)).collect(),
        };
        let schema = SchemaDescriptor::reference_v4();
        let widths = schema.array_widths;
        let cfg = opts.config;
        let mut pool = VecEnvPool::new(cards, schema, vocab, cfg).map_err(|e| e.to_string())?;
        let seeds = (0..cfg.n_slots)
            .map(|s| mix(mix(opts.seed, s as u64), 0))
            .collect::<Vec<_>>();
        pool.reset_all(
            &deck.defs.repeat(cfg.n_slots),
            &deck.exts.repeat(cfg.n_slots),
            &seeds,
        )
        .map_err(|e| e.to_string())?;
        let mut lanes = Vec::new();
        for &id in if cfg.n_groups == 1 {
            &[-1][..]
        } else {
            &[0, 1][..]
        } {
            let (lo, hi) = pool.group_range(id).map_err(|e| e.to_string())?;
            let n = hi - lo;
            let mut lane = Lane {
                id,
                lo,
                buf: OutBuffers::new(widths, n, [16, 18, 8, 32, 32, 16], cfg.ctde_priv),
                games: vec![0; n],
                trace: vec![0; n],
                actions: vec![-1; n],
                refill_slots: Vec::new(),
                refill: Deck {
                    defs: Vec::new(),
                    exts: Vec::new(),
                },
                seeds: Vec::new(),
                finished: Vec::new(),
            };
            let result = pool.encode_sync(id, &mut lane.buf.view());
            lane.accept(&mut pool, result, &mut Stats::default())
                .map_err(|e| e.to_string())?;
            lanes.push(lane);
        }
        Ok(Self {
            pool,
            pool_ruleset: spec.format.ruleset,
            lanes,
            deck,
            seed: opts.seed,
        })
    }

    fn tick(&mut self, stats: &mut Stats, api: Api, trace: bool) -> Result<(), EnvError> {
        for lane in &mut self.lanes {
            stats.decisions += u64::from(lane.buf.meta.active_count);
            lane.prepare(&self.deck, self.seed, trace);
            if api == Api::Split {
                let start = Instant::now();
                let mut finished = std::mem::take(&mut lane.finished);
                self.pool
                    .step_sync(lane.id, &lane.inputs(), lane.buf.n, &mut finished)?;
                lane.finished = finished;
                stats.step += start.elapsed();
            } else {
                self.pool
                    .submit_step_and_encode(lane.id, &lane.inputs(), lane.buf.n)?;
            }
        }
        for lane in &mut self.lanes {
            let start = Instant::now();
            let result = if api == Api::Split {
                self.pool.encode_sync(lane.id, &mut lane.buf.view())
            } else {
                self.pool
                    .wait_group(lane.id, &mut lane.finished, &mut lane.buf.view())
            };
            lane.accept(&mut self.pool, result, stats)?;
            if api == Api::Split {
                stats.encode += start.elapsed();
            }
            stats.games += lane.finished.len() as u64;
        }
        stats.ticks += 1;
        Ok(())
    }
}

pub fn run(args: impl Iterator<Item = String>) -> Result<(), String> {
    let (paired, rest) = paired::split_args(args)?;
    let a = Options::parse(rest.iter().cloned())?;
    match paired {
        None => benchmark(&a).map(|_| ()),
        Some(p) => {
            let b = Options::parse(rest.into_iter().chain(p.vs.iter().cloned()))?;
            run_paired(&p, &a, &b)
        }
    }
}

impl Driver {
    /// Digest of every slot's current record (batch row zeroed, as in the
    /// trace), live observation row, and game counter. Read-only; computed
    /// outside timing.
    fn state_digest(&self) -> u64 {
        let mut h = 0;
        for lane in &self.lanes {
            for local in 0..lane.buf.n {
                let mut record = lane.buf.record(local);
                let row = if record[rec::LIVE] == 1 {
                    lane.buf.row_digest(record[rec::BATCH_ROW] as usize)
                } else {
                    0
                };
                record[rec::BATCH_ROW] = 0;
                h = record
                    .into_iter()
                    .fold(mix(mix(h, row), lane.games[local]), |h, v| mix(h, v as u64));
            }
        }
        h
    }

    fn trace_hash(&self) -> u64 {
        self.lanes
            .iter()
            .flat_map(|l| &l.trace)
            .copied()
            .fold(0, mix)
    }

    /// One fixed-work paired window of `ticks` ticks under `api`.
    fn window(&mut self, api: Api, ticks: u64) -> Result<paired::Sample, String> {
        let mut stats = Stats::default();
        let start = Instant::now();
        for _ in 0..ticks {
            self.tick(&mut stats, api, false)
                .map_err(|e| e.to_string())?;
        }
        let seconds = start.elapsed().as_secs_f64();
        Ok(paired::Sample {
            seconds,
            rate: stats.decisions as f64 / seconds,
            digest: mix(mix(self.state_digest(), stats.decisions), stats.games),
        })
    }
}

fn config_json(opts: &Options, driver: &Driver) -> String {
    format!(
        r#"{{"workload":"{}","api":"{}","slots":{},"threads":{},"groups":{},"obs_mode":"{}","ctde_priv":{},"seed":{},"trace_hash":"{:016x}"}}"#,
        opts.workload,
        api_name(opts.api),
        opts.config.n_slots,
        opts.config.n_workers,
        opts.config.n_groups,
        obs_name(opts),
        opts.config.ctde_priv,
        opts.seed,
        driver.trace_hash(),
    )
}

fn api_name(api: Api) -> &'static str {
    match api {
        Api::Split => "split",
        Api::Fused => "fused",
    }
}

fn obs_name(opts: &Options) -> &'static str {
    if matches!(opts.config.obs_mode, ObsMode::NativePlayerView) {
        "native"
    } else {
        "masked"
    }
}

/// Interleaved paired windows over two independently built pools that advance
/// in lockstep (equal ticks per window), so A/A state digests match per window.
/// `--seconds` is the per-variant timed budget, split over windows after a
/// `TRACE_TICKS` calibration.
fn run_paired(p: &paired::Paired, a_opts: &Options, b_opts: &Options) -> Result<(), String> {
    let mut a = Driver::new(a_opts)?;
    let mut b = Driver::new(b_opts)?;
    let mut wall = [0.0f64; 2];
    for ((driver, opts), w) in [(&mut a, a_opts), (&mut b, b_opts)]
        .into_iter()
        .zip(&mut wall)
    {
        for trace in [true, false] {
            let start = Instant::now();
            for _ in 0..TRACE_TICKS {
                driver
                    .tick(&mut Stats::default(), opts.api, trace)
                    .map_err(|e| e.to_string())?;
            }
            *w = start.elapsed().as_secs_f64();
        }
    }
    let per_tick = wall[0].max(wall[1]) / TRACE_TICKS as f64;
    let per_window = a_opts.seconds.as_secs_f64() / p.windows as f64;
    let ticks = ((per_window / per_tick).ceil() as u64).max(1);
    let (gmean, lo, hi, mut equal) = paired::drive(p, "dec_s", |is_b, _| {
        if is_b {
            b.window(b_opts.api, ticks)
        } else {
            a.window(a_opts.api, ticks)
        }
    })?;
    equal &= a.trace_hash() == b.trace_hash();
    let git_field = option_env!("PRIZELINE_GIT_REV")
        .filter(|rev| (7..=64).contains(&rev.len()) && rev.bytes().all(|c| c.is_ascii_hexdigit()))
        .map(|rev| format!(r#""git_rev":"{rev}","#))
        .unwrap_or_default();
    println!(
        r#"{{{}"ruleset":"{:?}","ticks_per_window":{},"a":{},"b":{},{}}}"#,
        git_field,
        a.pool_ruleset,
        ticks,
        config_json(a_opts, &a),
        config_json(b_opts, &b),
        paired::summary_fields(p, gmean, lo, hi, equal),
    );
    paired::check_aa(p, equal)
}

fn benchmark(opts: &Options) -> Result<u64, String> {
    let mut driver = Driver::new(opts)?;
    let api = opts.api;
    for _ in 0..TRACE_TICKS {
        driver
            .tick(&mut Stats::default(), api, true)
            .map_err(|e| e.to_string())?;
    }
    let hash = driver.trace_hash();
    let mut stats = Stats::default();
    let start = Instant::now();
    loop {
        driver
            .tick(&mut stats, api, false)
            .map_err(|e| e.to_string())?;
        if start.elapsed() >= opts.seconds {
            break;
        }
    }
    let elapsed = start.elapsed().as_secs_f64();
    // The fused async API exposes no worker phase timers. Sample split calls on
    // the same pool after timing so the probe cannot affect throughput.
    let mut probe = Stats::default();
    let phases = if api == Api::Split {
        &stats
    } else {
        for _ in 0..TRACE_TICKS {
            driver
                .tick(&mut probe, Api::Split, false)
                .map_err(|e| e.to_string())?;
        }
        &probe
    };
    let mode = if api == Api::Split {
        "timed_sync"
    } else {
        "post_run_sync_probe"
    };
    let obs = obs_name(opts);
    let deck_corpus = if opts.workload == "micro" {
        "tier 0a Volt vs Tide"
    } else {
        "Worlds 2026 Masters Finals: Hedrick vs Cassiraga"
    };
    let git_field = option_env!("PRIZELINE_GIT_REV")
        .filter(|rev| (7..=64).contains(&rev.len()) && rev.bytes().all(|c| c.is_ascii_hexdigit()))
        .map(|rev| format!(r#""git_rev":"{rev}","#))
        .unwrap_or_default();
    println!(
        concat!(
            "{{{}\"ruleset\":\"{:?}\",\"workload\":\"{}\",\"deck_corpus\":\"{}\",\"api\":\"{}\",\"slots\":{},\"threads\":{},\"groups\":{},\"obs_mode\":\"{}\",\"ctde_priv\":{},\"seed\":{},",
            "\"elapsed_s\":{:.6},\"decisions\":{},\"games\":{},\"ticks\":{},\"total_dec_s\":{:.3},\"games_s\":{:.3},\"ticks_s\":{:.3},",
            "\"mean_active_batch\":{:.3},\"encode_ms\":{:.6},\"step_ms\":{:.6},\"phase_ms_per_tick_source\":\"{}\",",
            "\"grow_events\":{},\"trace_ticks\":{},\"trace_hash\":\"{:016x}\"}}"
        ),
        git_field,
        driver.pool_ruleset,
        opts.workload,
        deck_corpus,
        api_name(api),
        opts.config.n_slots,
        opts.config.n_workers,
        opts.config.n_groups,
        obs,
        opts.config.ctde_priv,
        opts.seed,
        elapsed,
        stats.decisions,
        stats.games,
        stats.ticks,
        stats.decisions as f64 / elapsed,
        stats.games as f64 / elapsed,
        stats.ticks as f64 / elapsed,
        stats.decisions as f64 / (stats.ticks * u64::from(opts.config.n_groups)) as f64,
        phases.encode.as_secs_f64() * 1000.0 / phases.ticks as f64,
        phases.step.as_secs_f64() * 1000.0 / phases.ticks as f64,
        mode,
        stats.grows,
        TRACE_TICKS,
        hash
    );
    Ok(hash)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn live_slot_with_zero_visible_actions_uses_sentinel() {
        let opts = Options::parse(
            ["--slots", "1", "--threads", "1"]
                .into_iter()
                .map(String::from),
        )
        .unwrap();
        let mut driver = Driver::new(&opts).unwrap();
        let lane = &mut driver.lanes[0];
        lane.buf.records[rec::LIVE] = 1;
        lane.buf.records[rec::VISIBLE_COUNT] = 0;
        lane.actions[0] = 0;
        lane.prepare(&driver.deck, driver.seed, false);
        assert_eq!(lane.actions, [-1]);
    }

    #[test]
    fn timed_modes_report_the_same_trace() {
        let mut opts = Options::parse(
            [
                "--slots",
                "3",
                "--threads",
                "2",
                "--seconds",
                "0.001",
                "--obs-mode",
                "native",
            ]
            .into_iter()
            .map(String::from),
        )
        .unwrap();
        let sync = benchmark(&opts).unwrap();
        opts.config.n_groups = 2;
        assert_eq!(sync, benchmark(&opts).unwrap());
        opts.seed += 1;
        assert_ne!(sync, benchmark(&opts).unwrap());
    }

    #[test]
    fn paired_windows_aa_and_api_variants_share_digests() {
        let base = "--workload micro --slots 4 --threads 2 --seconds 0.01 --obs-mode native";
        let parse = |extra: &str| {
            Options::parse(
                format!("{base} {extra}")
                    .split_whitespace()
                    .map(String::from),
            )
            .unwrap()
        };
        let p = |vs: &str| paired::Paired {
            windows: 3,
            order_seed: 41,
            flush_llc_mb: 1,
            vs: vs.split_whitespace().map(String::from).collect(),
        };
        run_paired(&p(""), &parse(""), &parse("")).unwrap();
        // Group count and API do not change trajectories, only timing.
        run_paired(&p("--groups 2"), &parse(""), &parse("--groups 2")).unwrap();
        let mut a = Driver::new(&parse("")).unwrap();
        let mut b = Driver::new(&parse("--groups 2 --api fused")).unwrap();
        for _ in 0..3 {
            let (sa, sb) = (
                a.window(Api::Split, 5).unwrap(),
                b.window(Api::Fused, 5).unwrap(),
            );
            assert_eq!(sa.digest, sb.digest);
        }
        let mut c = Driver::new(&parse("--seed 7")).unwrap();
        assert_ne!(
            a.window(Api::Split, 5).unwrap().digest,
            c.window(Api::Split, 5).unwrap().digest
        );
    }

    #[test]
    fn sync_and_async_match_through_refills() {
        let mut finals = None;
        for workload in ["micro", "worlds2026", "worlds2026-full"] {
            let mut results = Vec::new();
            for (groups, api) in [
                ("1", "split"),
                ("2", "split"),
                ("2", "fused"),
                ("1", "fused"),
            ] {
                let mut opts = Options::parse(
                    [
                        "--workload",
                        workload,
                        "--slots",
                        "5",
                        "--threads",
                        "2",
                        "--groups",
                        groups,
                        "--api",
                        api,
                        "--ctde-priv",
                    ]
                    .into_iter()
                    .map(String::from),
                )
                .unwrap();
                opts.config.decision_limit = 4;
                let mut driver = Driver::new(&opts).unwrap();
                if workload != "micro" {
                    let defs = if workload == "worlds2026-full" {
                        prizeline_cards_standard::all_standard_cards().len()
                    } else {
                        prizeline_cards_standard::worlds_2026::worlds_2026_cards().len()
                    };
                    assert_eq!(driver.pool.catalog().card_defs().len(), defs);
                }
                let mut stats = Stats::default();
                for _ in 0..TRACE_TICKS {
                    driver.tick(&mut stats, opts.api, true).unwrap();
                }
                assert!(stats.games >= 5);
                results.push((
                    driver
                        .lanes
                        .iter()
                        .flat_map(|l| &l.trace)
                        .copied()
                        .fold(0, mix),
                    stats.games,
                    stats.decisions,
                ));
            }
            assert_eq!(results[0], results[1], "split across group counts");
            assert_eq!(results[1], results[2], "split vs fused with two groups");
            assert_eq!(results[0], results[3], "split vs fused with one group");
            match workload {
                "worlds2026" => finals = Some(results[0]),
                "worlds2026-full" => assert_eq!(Some(results[0]), finals, "same games and refills"),
                _ => {}
            }
        }
    }
}
