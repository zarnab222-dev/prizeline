//! `bench-search`: `SearchPool::step_many` latency over batched random rollouts
//! forked from freshly dealt vec-env slots. Only successful `step_many` calls at
//! rollout depth `>= WARMUP_STEPS` are timed; `digest` covers the first epoch and
//! must not depend on `--threads`.

use std::time::{Duration, Instant};

use prizeline_core::{RngDomain, keyed_u64};
use prizeline_env::{
    ActionAdapter, CardPool, EnvError, ObsMode, OutBuffers, PoolConfig, SchemaDescriptor,
    SearchPool, VecEnvPool, VocabRemap,
};

const USAGE: &str = "bench-search [--workload micro|worlds2026] [--batch N] [--threads T] [--depth D] [--obs-mode native|masked] [--seconds S] [--seed U64]";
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

pub fn run(args: impl Iterator<Item = String>) -> Result<(), String> {
    let o = Options::parse(args)?;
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
        predicates: spec.predicates,
        card_defs: spec.card_defs,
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
    let mut sp = SearchPool::new_with_threads(
        cards,
        schema,
        vocab,
        ActionAdapter::DittoCompat,
        o.obs_mode,
        o.threads,
    )
    .map_err(err)?;

    let n = o.batch;
    let honest: Vec<bool> = (0..n).map(|l| l.is_multiple_of(2)).collect();
    let mut buf = OutBuffers::new(widths, n, [16, 18, 8, 32, 32, 16], false);
    let mut samples: Vec<Duration> = Vec::new();
    let (mut epochs, mut grows, mut decisions, mut digest) = (0u64, 0u64, 0u64, 0u64);
    let start = Instant::now();
    while epochs == 0 || start.elapsed() < o.seconds {
        sp.end_context(1);
        let roots = (0..ROOTS)
            .map(|s| sp.fork_from_slot(&deals, s, 1))
            .collect::<Result<Vec<_>, _>>()
            .map_err(err)?;
        let mut nodes: Vec<i64> = (0..n).map(|l| roots[l % ROOTS]).collect();
        for step in 0..o.depth {
            let key = mix(mix(o.seed, epochs), step);
            let actions = nodes
                .iter()
                .enumerate()
                .map(|(l, &id)| {
                    let v = sp.get_legal_actions(id)?.visible_count() as u64;
                    Ok(if v == 0 { -1 } else { (mix(key, l as u64) % v) as i32 })
                })
                .collect::<Result<Vec<i32>, EnvError>>()
                .map_err(err)?;
            // Lane pairs share a nonce (CRN siblings).
            let nonces: Vec<u64> = (0..n).map(|l| mix(key, (n + l / 2) as u64)).collect();
            let (recs, dt) = loop {
                let t = Instant::now();
                match sp.step_many(&nodes, &actions, &honest, &nonces, Some(&mut buf.view())) {
                    Ok(recs) => break (recs, t.elapsed()),
                    // The pool is untouched on error: grow and retry the same call.
                    Err(EnvError::BufferTooSmall { req_cap }) => {
                        let caps = std::array::from_fn(|i| {
                            buf.row_caps[i].max(req_cap[i].next_power_of_two())
                        });
                        buf = OutBuffers::new(widths, n, caps, false);
                        grows += 1;
                    }
                    Err(e) => return Err(err(e)),
                }
            };
            if step >= WARMUP_STEPS {
                samples.push(dt);
                decisions += recs.iter().filter(|r| r.batch_row >= 0).count() as u64;
            }
            if epochs == 0 {
                for r in &recs {
                    let row = if r.batch_row >= 0 { buf.row_digest(r.batch_row as usize) } else { 0 };
                    let fields = [
                        r.terminal, r.winner, r.select_player, r.option_count, r.can_submit,
                        r.batch_row, r.turn, r.context,
                    ];
                    digest = fields
                        .iter()
                        .fold(mix(mix(digest, row), r.child_id as u64), |h, &v| mix(h, v as u64));
                }
            }
            nodes = recs.iter().map(|r| r.child_id).collect();
        }
        epochs += 1;
    }

    samples.sort_unstable();
    let ms = |d: Duration| d.as_secs_f64() * 1e3;
    let q = |p: f64| ms(samples[((samples.len() - 1) as f64 * p).round() as usize]);
    let timed: Duration = samples.iter().sum();
    let calls = samples.len() as f64;
    let git_field = option_env!("PRIZELINE_GIT_REV")
        .filter(|rev| (7..=64).contains(&rev.len()) && rev.bytes().all(|c| c.is_ascii_hexdigit()))
        .map(|rev| format!(r#""git_rev":"{rev}","#))
        .unwrap_or_default();
    println!(
        concat!(
            "{{{}\"ruleset\":\"{:?}\",\"workload\":\"{}\",\"batch\":{},\"threads\":{},\"depth\":{},\"obs_mode\":\"{}\",\"seed\":{},",
            "\"epochs\":{},\"timed_calls\":{},\"decision_child_frac\":{:.4},\"grow_events\":{},",
            "\"ms_per_call_p10\":{:.4},\"ms_per_call_p50\":{:.4},\"ms_per_call_p90\":{:.4},\"ms_per_call_mean\":{:.4},",
            "\"children_per_s\":{:.1},\"digest\":\"{:016x}\"}}"
        ),
        git_field,
        ruleset,
        o.workload,
        n,
        o.threads,
        o.depth,
        if matches!(o.obs_mode, ObsMode::NativePlayerView) { "native" } else { "masked" },
        o.seed,
        epochs,
        samples.len(),
        decisions as f64 / (calls * n as f64),
        grows,
        q(0.1),
        q(0.5),
        q(0.9),
        ms(timed) / calls,
        calls * n as f64 / timed.as_secs_f64(),
        digest,
    );
    Ok(())
}
