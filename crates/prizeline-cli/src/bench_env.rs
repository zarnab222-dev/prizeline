use std::time::{Duration, Instant};

use prizeline_core::{RngDomain, keyed_u64};
use prizeline_env::{
    CardPool, EnvError, FinishedGame, ObsMode, OutBuffers, OutMeta, PoolConfig, SchemaDescriptor,
    StepInputs, VecEnvPool, VocabRemap, obs::rec,
};

const TRACE_TICKS: usize = 8;
const USAGE: &str = "bench-env [--workload micro|worlds2026] [--slots N] [--threads W] [--groups 1|2] [--obs-mode native|masked] [--seconds S] [--seed U64] [--ctde-priv]";

struct Options {
    workload: String,
    config: PoolConfig,
    seconds: Duration,
    seed: u64,
}

impl Options {
    fn parse(mut args: impl Iterator<Item = String>) -> Result<Self, String> {
        let mut config = PoolConfig::new(256, 12);
        config.obs_mode = ObsMode::ServedLiveMasked(Default::default());
        let mut opts = Self {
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
                "--workload" if matches!(val.as_str(), "micro" | "worlds2026") => {
                    opts.workload = val
                }
                "--slots" => opts.config.n_slots = val.parse().map_err(|_| invalid())?,
                "--threads" => opts.config.n_workers = val.parse().map_err(|_| invalid())?,
                "--groups" => opts.config.n_groups = val.parse().map_err(|_| invalid())?,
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
                *action = (draw % record[rec::VISIBLE_COUNT] as u64) as i32;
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
        let vocab = VocabRemap::identity(&spec.card_defs);
        let ids = &spec.card_to_def[..usize::from(spec.card_count)];
        let deck = Deck {
            defs: ids.iter().map(|d| d.0).collect(),
            exts: ids.iter().map(|&d| vocab.ext_of_def(d)).collect(),
        };
        let cards = CardPool {
            format: spec.format,
            programs: spec.programs().to_vec(),
            card_defs: spec.card_defs,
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
            lanes,
            deck,
            seed: opts.seed,
        })
    }

    fn tick(&mut self, stats: &mut Stats, split: bool, trace: bool) -> Result<(), EnvError> {
        for lane in &mut self.lanes {
            stats.decisions += u64::from(lane.buf.meta.active_count);
            lane.prepare(&self.deck, self.seed, trace);
            if split {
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
            let result = if split {
                self.pool.encode_sync(lane.id, &mut lane.buf.view())
            } else {
                self.pool
                    .wait_group(lane.id, &mut lane.finished, &mut lane.buf.view())
            };
            lane.accept(&mut self.pool, result, stats)?;
            if split {
                stats.encode += start.elapsed();
            }
            stats.games += lane.finished.len() as u64;
        }
        stats.ticks += 1;
        Ok(())
    }
}

pub fn run(args: impl Iterator<Item = String>) -> Result<(), String> {
    let opts = Options::parse(args)?;
    benchmark(&opts).map(|_| ())
}

fn benchmark(opts: &Options) -> Result<u64, String> {
    let mut driver = Driver::new(opts)?;
    let split = opts.config.n_groups == 1;
    for _ in 0..TRACE_TICKS {
        driver
            .tick(&mut Stats::default(), split, true)
            .map_err(|e| e.to_string())?;
    }
    let hash = driver
        .lanes
        .iter()
        .flat_map(|l| &l.trace)
        .copied()
        .fold(0, mix);
    let mut stats = Stats::default();
    let start = Instant::now();
    loop {
        driver
            .tick(&mut stats, split, false)
            .map_err(|e| e.to_string())?;
        if start.elapsed() >= opts.seconds {
            break;
        }
    }
    let elapsed = start.elapsed().as_secs_f64();
    // The fused async API exposes no worker phase timers. Sample split calls on
    // the same pool after timing so the probe cannot affect throughput.
    let mut probe = Stats::default();
    let phases = if split {
        &stats
    } else {
        for _ in 0..TRACE_TICKS {
            driver
                .tick(&mut probe, true, false)
                .map_err(|e| e.to_string())?;
        }
        &probe
    };
    let mode = if split {
        "timed_sync"
    } else {
        "post_run_sync_probe"
    };
    let obs = if matches!(opts.config.obs_mode, ObsMode::NativePlayerView) {
        "native"
    } else {
        "masked"
    };
    println!(
        concat!(
            "{{\"workload\":\"{}\",\"slots\":{},\"threads\":{},\"groups\":{},\"obs_mode\":\"{}\",\"ctde_priv\":{},\"seed\":{},",
            "\"elapsed_s\":{:.6},\"decisions\":{},\"games\":{},\"ticks\":{},\"total_dec_s\":{:.3},\"games_s\":{:.3},\"ticks_s\":{:.3},",
            "\"mean_active_batch\":{:.3},\"encode_ms\":{:.6},\"step_ms\":{:.6},\"phase_ms_per_tick_source\":\"{}\",",
            "\"grow_events\":{},\"trace_ticks\":{},\"trace_hash\":\"{:016x}\"}}"
        ),
        opts.workload,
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
    fn sync_and_async_match_through_refills() {
        for workload in ["micro", "worlds2026"] {
            let mut results = Vec::new();
            for groups in ["1", "2"] {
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
                        "--ctde-priv",
                    ]
                    .into_iter()
                    .map(String::from),
                )
                .unwrap();
                opts.config.decision_limit = 4;
                let mut driver = Driver::new(&opts).unwrap();
                let mut stats = Stats::default();
                for _ in 0..TRACE_TICKS {
                    driver.tick(&mut stats, groups == "1", true).unwrap();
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
            assert_eq!(results[0], results[1]);
        }
    }
}
