//! `bench-search`: `SearchPool::step_many` latency over batched random rollouts
//! forked from freshly dealt vec-env slots. Only successful `step_many` calls at
//! rollout depth `>= WARMUP_STEPS` are timed; `digest` covers the first epoch and
//! must not depend on `--threads`. `--windows N` switches to interleaved
//! paired A/B windows (see `paired`).

use std::time::{Duration, Instant};

use crate::paired;
use prizeline_core::{RngDomain, RulesetVersion, keyed_u64};
use prizeline_env::{
    ActionAdapter, CardPool, EnvError, ObsMode, OutBuffers, PoolConfig, SchemaDescriptor,
    SearchPool, VecEnvPool, VocabRemap,
};

const USAGE: &str = "bench-search [--workload micro|worlds2026] [--batch N] [--threads T] [--depth D] [--obs-mode native|masked] [--seconds S] [--seed U64] [--windows N [--order-seed U64] [--flush-llc-mb MB] [--vs \"<B flags>\"]]";
const ROOTS: usize = 8;
const WARMUP_STEPS: u64 = 8;

struct Options {
    workload: String,
    batch: usize,
    threads: usize,
    depth: u64,
    obs_mode: ObsMode,
    seconds: Duration,
    seed: u64,
}

impl Options {
    fn parse(mut args: impl Iterator<Item = String>) -> Result<Self, String> {
        let mut o = Self {
            workload: "worlds2026".into(),
            batch: 128,
            threads: 1,
            depth: 48,
            obs_mode: ObsMode::NativePlayerView,
            seconds: Duration::from_secs(5),
            seed: 202602,
        };
        while let Some(flag) = args.next() {
            let val = args
                .next()
                .ok_or_else(|| format!("missing value for {flag}\n{USAGE}"))?;
            let invalid = || format!("invalid argument {flag} {val}\n{USAGE}");
            match flag.as_str() {
                "--workload" if matches!(val.as_str(), "micro" | "worlds2026") => o.workload = val,
                "--batch" => o.batch = val.parse().map_err(|_| invalid())?,
                "--threads" => o.threads = val.parse().map_err(|_| invalid())?,
                "--depth" => o.depth = val.parse().map_err(|_| invalid())?,
                "--seed" => o.seed = val.parse().map_err(|_| invalid())?,
                "--seconds" => {
                    o.seconds = Duration::try_from_secs_f64(val.parse().map_err(|_| invalid())?)
                        .map_err(|_| invalid())?
                }
                "--obs-mode" if val == "native" => o.obs_mode = ObsMode::NativePlayerView,
                "--obs-mode" if val == "masked" => {
                    o.obs_mode = ObsMode::ServedLiveMasked(Default::default())
                }
                _ => return Err(invalid()),
            }
        }
        if o.batch == 0 || o.threads == 0 || o.depth <= WARMUP_STEPS || o.seconds.is_zero() {
            return Err(format!(
                "batch, threads, and seconds must be positive and depth > {WARMUP_STEPS}\n{USAGE}"
            ));
        }
        Ok(o)
    }
}

fn mix(seed: u64, index: u64) -> u64 {
    keyed_u64(seed, index, RngDomain::DrawChoice, 0)
}

struct Bench {
    o: Options,
    ruleset: RulesetVersion,
    deals: VecEnvPool,
    sp: SearchPool,
    buf: OutBuffers,
    honest: Vec<bool>,
    grows: u64,
}

/// Timed `step_many` calls and decision children accumulated over epochs.
#[derive(Default)]
struct Tally {
    samples: Vec<Duration>,
    decisions: u64,
}

impl Bench {
    fn new(o: Options) -> Result<Self, String> {
        let err = |e: EnvError| format!("{e:?}");
        let spec = if o.workload == "micro" {
            prizeline_cards_micro::tier_0a_match_spec()
        } else {
            prizeline_cards_standard::worlds_2026::try_build_worlds_2026_match_spec()
                .map_err(|e| e.to_string())?
                .0
        };
        let vocab = VocabRemap::identity(&spec.card_defs);
        let ids = &spec.card_to_def[..usize::from(spec.card_count)];
        let defs: Vec<u16> = ids.iter().map(|d| d.0).collect();
        let exts: Vec<i32> = ids.iter().map(|&d| vocab.ext_of_def(d)).collect();
        let ruleset = spec.format.ruleset;
        let cards = CardPool {
            format: spec.format,
            programs: spec.programs().to_vec(),
            predicates: spec.predicates.clone(),
            card_defs: spec.card_defs.clone(),
            display_names: Vec::new(),
        };
        let schema = SchemaDescriptor::reference_v4();
        let widths = schema.array_widths;
        let mut deals = VecEnvPool::new(
            cards.clone(),
            schema.clone(),
            vocab.clone(),
            PoolConfig {
                obs_mode: o.obs_mode,
                ..PoolConfig::new(ROOTS, 1)
            },
        )
        .map_err(err)?;
        let seeds: Vec<u64> = (0..ROOTS as u64).map(|s| mix(o.seed, s)).collect();
        deals
            .reset_all(&defs.repeat(ROOTS), &exts.repeat(ROOTS), &seeds)
            .map_err(err)?;
        let sp = SearchPool::new_with_threads(
            cards,
            schema,
            vocab,
            ActionAdapter::DittoCompat,
            o.obs_mode,
            o.threads,
        )
        .map_err(err)?;
        let n = o.batch;
        Ok(Self {
            ruleset,
            deals,
            sp,
            buf: OutBuffers::new(widths, n, [16, 18, 8, 32, 32, 16], false),
            honest: (0..n).map(|l| l.is_multiple_of(2)).collect(),
            grows: 0,
            o,
        })
    }

    /// One epoch: fork `ROOTS` roots and roll `batch` lanes `depth` steps.
    /// Child ids enter `digest` relative to the epoch's first root, so the
    /// digest of epoch `k` does not depend on earlier epochs.
    fn epoch(
        &mut self,
        epoch: u64,
        tally: &mut Tally,
        mut digest: Option<&mut u64>,
    ) -> Result<(), String> {
        let err = |e: EnvError| format!("{e:?}");
        let (o, sp, n) = (&self.o, &mut self.sp, self.o.batch);
        sp.end_context(1);
        let roots = (0..ROOTS)
            .map(|s| sp.fork_from_slot(&self.deals, s, 1))
            .collect::<Result<Vec<_>, _>>()
            .map_err(err)?;
        let id_base = roots[0] - 1;
        let mut nodes: Vec<i64> = (0..n).map(|l| roots[l % ROOTS]).collect();
        for step in 0..o.depth {
            let key = mix(mix(o.seed, epoch), step);
            let actions = nodes
                .iter()
                .enumerate()
                .map(|(l, &id)| {
                    let v = sp.get_legal_actions(id)?.visible_count() as u64;
                    Ok(if v == 0 {
                        -1
                    } else {
                        (mix(key, l as u64) % v) as i32
                    })
                })
                .collect::<Result<Vec<i32>, EnvError>>()
                .map_err(err)?;
            // Lane pairs share a nonce (CRN siblings).
            let nonces: Vec<u64> = (0..n).map(|l| mix(key, (n + l / 2) as u64)).collect();
            let (recs, dt) = loop {
                let t = Instant::now();
                match sp.step_many(
                    &nodes,
                    &actions,
                    &self.honest,
                    &nonces,
                    Some(&mut self.buf.view()),
                ) {
                    Ok(recs) => break (recs, t.elapsed()),
                    // The pool is untouched on error: grow and retry the same call.
                    Err(EnvError::BufferTooSmall { req_cap }) => {
                        let caps = std::array::from_fn(|i| {
                            self.buf.row_caps[i].max(req_cap[i].next_power_of_two())
                        });
                        self.buf = OutBuffers::new(self.buf.widths, n, caps, false);
                        self.grows += 1;
                    }
                    Err(e) => return Err(err(e)),
                }
            };
            if step >= WARMUP_STEPS {
                tally.samples.push(dt);
                tally.decisions += recs.iter().filter(|r| r.batch_row >= 0).count() as u64;
            }
            if let Some(digest) = digest.as_deref_mut() {
                for r in &recs {
                    let row = if r.batch_row >= 0 {
                        self.buf.row_digest(r.batch_row as usize)
                    } else {
                        0
                    };
                    let fields = [
                        r.terminal,
                        r.winner,
                        r.select_player,
                        r.option_count,
                        r.can_submit,
                        r.batch_row,
                        r.turn,
                        r.context,
                    ];
                    *digest = fields.iter().fold(
                        mix(mix(*digest, row), (r.child_id - id_base) as u64),
                        |h, &v| mix(h, v as u64),
                    );
                }
            }
            nodes = recs.iter().map(|r| r.child_id).collect();
        }
        Ok(())
    }

    fn obs_name(&self) -> &'static str {
        if matches!(self.o.obs_mode, ObsMode::NativePlayerView) {
            "native"
        } else {
            "masked"
        }
    }
}

fn git_field() -> String {
    option_env!("PRIZELINE_GIT_REV")
        .filter(|rev| (7..=64).contains(&rev.len()) && rev.bytes().all(|c| c.is_ascii_hexdigit()))
        .map(|rev| format!(r#""git_rev":"{rev}","#))
        .unwrap_or_default()
}

pub fn run(args: impl Iterator<Item = String>) -> Result<(), String> {
    let (paired, rest) = paired::split_args(args)?;
    let a = Options::parse(rest.iter().cloned())?;
    match paired {
        None => single(Bench::new(a)?),
        Some(p) => {
            let b = Options::parse(rest.into_iter().chain(p.vs.iter().cloned()))?;
            run_paired(&p, Bench::new(a)?, Bench::new(b)?)
        }
    }
}

fn single(mut bench: Bench) -> Result<(), String> {
    let mut tally = Tally::default();
    let (mut epochs, mut digest) = (0u64, 0u64);
    let start = Instant::now();
    while epochs == 0 || start.elapsed() < bench.o.seconds {
        bench.epoch(epochs, &mut tally, (epochs == 0).then_some(&mut digest))?;
        epochs += 1;
    }
    let Tally {
        mut samples,
        decisions,
    } = tally;
    let (o, n) = (&bench.o, bench.o.batch);
    samples.sort_unstable();
    let ms = |d: Duration| d.as_secs_f64() * 1e3;
    let q = |p: f64| ms(samples[((samples.len() - 1) as f64 * p).round() as usize]);
    let timed: Duration = samples.iter().sum();
    let calls = samples.len() as f64;
    println!(
        concat!(
            "{{{}\"ruleset\":\"{:?}\",\"workload\":\"{}\",\"batch\":{},\"threads\":{},\"depth\":{},\"obs_mode\":\"{}\",\"seed\":{},",
            "\"epochs\":{},\"timed_calls\":{},\"decision_child_frac\":{:.4},\"grow_events\":{},",
            "\"ms_per_call_p10\":{:.4},\"ms_per_call_p50\":{:.4},\"ms_per_call_p90\":{:.4},\"ms_per_call_mean\":{:.4},",
            "\"children_per_s\":{:.1},\"digest\":\"{:016x}\"}}"
        ),
        git_field(),
        bench.ruleset,
        o.workload,
        n,
        o.threads,
        o.depth,
        bench.obs_name(),
        o.seed,
        epochs,
        samples.len(),
        decisions as f64 / (calls * n as f64),
        bench.grows,
        q(0.1),
        q(0.5),
        q(0.9),
        ms(timed) / calls,
        calls * n as f64 / timed.as_secs_f64(),
        digest,
    );
    Ok(())
}

impl Bench {
    /// One fixed-work paired window: epochs `0..epochs`, all digested.
    fn window(&mut self, epochs: u64) -> Result<paired::Sample, String> {
        let mut tally = Tally::default();
        let mut digest = 0;
        for e in 0..epochs {
            self.epoch(e, &mut tally, Some(&mut digest))?;
        }
        let timed = tally.samples.iter().sum::<Duration>().as_secs_f64();
        Ok(paired::Sample {
            seconds: timed,
            rate: (tally.samples.len() * self.o.batch) as f64 / timed,
            digest,
        })
    }

    fn config_json(&self) -> String {
        let o = &self.o;
        format!(
            r#"{{"workload":"{}","batch":{},"threads":{},"depth":{},"obs_mode":"{}","seed":{},"grow_events":{}}}"#,
            o.workload,
            o.batch,
            o.threads,
            o.depth,
            self.obs_name(),
            o.seed,
            self.grows
        )
    }
}

/// Interleaved paired windows. Each window replays the same epochs, so A/A
/// digests must match within and across windows. `--seconds` is the per-variant
/// timed budget, split over windows after a one-epoch calibration.
fn run_paired(p: &paired::Paired, mut a: Bench, mut b: Bench) -> Result<(), String> {
    let mut wall = [0.0f64; 2];
    for (bench, w) in [&mut a, &mut b].into_iter().zip(&mut wall) {
        let t = Instant::now();
        bench.epoch(0, &mut Tally::default(), None)?;
        *w = t.elapsed().as_secs_f64();
    }
    let per_window = a.o.seconds.as_secs_f64() / p.windows as f64;
    let epochs = ((per_window / wall[0].max(wall[1])).ceil() as u64).max(1);
    let (gmean, lo, hi, equal) = paired::drive(p, "children_per_s", |is_b, _| {
        if is_b {
            b.window(epochs)
        } else {
            a.window(epochs)
        }
    })?;
    println!(
        r#"{{{}"ruleset":"{:?}","epochs_per_window":{},"a":{},"b":{},{}}}"#,
        git_field(),
        a.ruleset,
        epochs,
        a.config_json(),
        b.config_json(),
        paired::summary_fields(p, gmean, lo, hi, equal),
    );
    paired::check_aa(p, equal)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn opts(extra: &str) -> Options {
        let base = "--workload micro --batch 6 --depth 10 --seconds 0.01";
        Options::parse(
            format!("{base} {extra}")
                .split_whitespace()
                .map(String::from),
        )
        .unwrap()
    }

    #[test]
    fn windows_replay_identical_digests_across_windows_and_threads() {
        let mut a = Bench::new(opts("")).unwrap();
        let mut b = Bench::new(opts("--threads 3")).unwrap();
        let first = a.window(2).unwrap().digest;
        for _ in 0..2 {
            assert_eq!(a.window(2).unwrap().digest, first);
            assert_eq!(b.window(2).unwrap().digest, first);
        }
        let mut c = Bench::new(opts("--seed 7")).unwrap();
        assert_ne!(c.window(2).unwrap().digest, first);
    }

    #[test]
    fn paired_aa_null_passes_and_single_pass_digest_is_epoch_zero() {
        let p = paired::Paired {
            windows: 2,
            order_seed: 41,
            flush_llc_mb: 1,
            vs: Vec::new(),
        };
        run_paired(
            &p,
            Bench::new(opts("")).unwrap(),
            Bench::new(opts("")).unwrap(),
        )
        .unwrap();
        let mut bench = Bench::new(opts("")).unwrap();
        let mut digest = 0;
        bench
            .epoch(0, &mut Tally::default(), Some(&mut digest))
            .unwrap();
        assert_eq!(bench.window(1).unwrap().digest, digest);
    }
}
