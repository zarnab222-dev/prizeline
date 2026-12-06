mod model;
mod search;

use prizeline_cards_micro::tier_0a_match_spec;
use prizeline_cards_standard::worlds_2026::build_worlds_2026_match_spec;
use prizeline_core::{RngDomain, keyed_u64};
use search::{Corpus, Counts, DEPTH, SEED, STATE_BYTES, Worker};
use std::io::{BufRead, BufReader};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

const NAMES: [&str; 2] = ["tier-0a", "worlds-2026-finals"];
const CHILD_INDEX: &str = "PRIZELINE_UNDO_LAUNCH";
const LAUNCHES: usize = 3;

pub(super) fn run(mut args: impl Iterator<Item = String>) -> Result<(), String> {
    let mut windows = 10_usize;
    let mut window_ms = 30_000_u64;
    while let Some(flag) = args.next() {
        if flag == "--help" {
            println!(
                "bench-undo [--windows N] [--window-ms N] (defaults: 10, 30000; three serial launches)"
            );
            return Ok(());
        }
        let value = args
            .next()
            .ok_or_else(|| format!("missing value for {flag}"))?;
        match flag.as_str() {
            "--windows" => windows = value.parse().map_err(|_| "invalid window count")?,
            "--window-ms" => window_ms = value.parse().map_err(|_| "invalid window duration")?,
            _ => return Err(format!("unknown bench-undo option {flag}")),
        }
    }
    if windows == 0 || window_ms == 0 {
        return Err("window count and duration must be positive".into());
    }
    if let Ok(index) = std::env::var(CHILD_INDEX) {
        let index = index.parse().map_err(|_| "invalid child index")?;
        measure(index, windows, window_ms);
        return Ok(());
    }
    metadata();
    println!(
        "protocol launches={LAUNCHES} windows={windows} target_ms_per_variant={window_ms} split equally between corpora; fixed equal tree counts per pair"
    );
    println!(
        "ruleset=Standard2026_02 seed={SEED} order_seed=41 first_seat=P0 turn=4 roots=4 depth={DEPTH} width=3 checkpoint=none"
    );
    println!(
        "decision=one player action; edge=one decision or chance transition plus restore; terminal/horizon are leaf visits. completed rollout games and decisions/game: n/a for bounded trees."
    );
    println!(
        "measurement A=SnapshotRestore B=BeforeImageJournal (full-image slab). each saves {STATE_BYTES} B and restores {STATE_BYTES} B per edge (logical payload, hardware traffic unmeasured); slab={} B/worker",
        DEPTH * STATE_BYTES
    );
    println!(
        "simulation / upper-bound model: copy vs four known dirty words on a synthetic [u64;352], same edge count; save={} B, restore=32 B for sparse model, no engine execution",
        model::RECORD_BYTES
    );
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let mut launches = [Vec::new(), Vec::new()];
    for index in 0..LAUNCHES {
        let mut child = Command::new(&exe)
            .args([
                "bench-undo",
                "--windows",
                &windows.to_string(),
                "--window-ms",
                &window_ms.to_string(),
            ])
            .env(CHILD_INDEX, index.to_string())
            .stdout(Stdio::piped())
            .spawn()
            .map_err(|e| e.to_string())?;
        for line in BufReader::new(child.stdout.take().unwrap()).lines() {
            let line = line.map_err(|e| e.to_string())?;
            println!("{line}");
            if let Some(summary) = line.strip_prefix("launch_gmean ") {
                let mut fields = summary.split_whitespace();
                let name = fields.next().ok_or("missing corpus")?;
                let slot = NAMES
                    .iter()
                    .position(|&c| c == name)
                    .ok_or("unknown corpus")?;
                launches[slot].push(
                    fields
                        .next()
                        .ok_or("missing ratio")?
                        .parse::<f64>()
                        .map_err(|_| "bad ratio")?
                        .ln(),
                );
            }
        }
        if !child.wait().map_err(|e| e.to_string())?.success() {
            return Err("benchmark worker failed; no verdict".into());
        }
    }
    for (name, logs) in NAMES.into_iter().zip(launches) {
        assert_eq!(logs.len(), LAUNCHES);
        let avg = mean(&logs);
        let variance = logs.iter().map(|v| (v - avg).powi(2)).sum::<f64>() / 2.0;
        // Two-sided Student t, 2 df, treating each launch as one replicate.
        let margin = 4.30265273 * (variance / 3.0).sqrt();
        let verdict = if windows != 10 || window_ms != 30_000 {
            "short protocol; diagnostic only"
        } else if avg.exp() < 1.20 {
            "prune full-image slab"
        } else {
            "speed gate met; retention requires agreed RAM budget"
        };
        println!(
            "measurement {name} paired_ratio={:.6} launch_t95=[{:.6},{:.6}] gate=1.20 {verdict}",
            avg.exp(),
            (avg - margin).exp(),
            (avg + margin).exp()
        );
    }
    Ok(())
}

fn metadata() {
    println!(
        "host os={} arch={} debug_assertions={} available_parallelism={:?}",
        std::env::consts::OS,
        std::env::consts::ARCH,
        cfg!(debug_assertions),
        std::thread::available_parallelism()
    );
    for (label, tool, args) in [
        ("rustc_on_path", "rustc", &["-Vv"][..]),
        ("checkout_head", "git", &["rev-parse", "HEAD"][..]),
        ("working_tree", "git", &["status", "--short"][..]),
    ] {
        if let Ok(out) = Command::new(tool).args(args).output()
            && out.status.success()
        {
            println!("{label}={}", String::from_utf8_lossy(&out.stdout).trim());
        }
    }
    #[cfg(windows)]
    if let Ok(out) = Command::new("powershell.exe").args(["-NoProfile", "-Command",
        "$c=Get-CimInstance Win32_Processor; $o=Get-CimInstance Win32_OperatingSystem; \"cpu=$($c.Name.Trim()) cores=$($c.NumberOfCores) logical=$($c.NumberOfLogicalProcessors) os=$($o.Caption) $($o.Version) affinity_mask=$((Get-Process -Id $PID).ProcessorAffinity)\""]).output() {
        println!("{}", String::from_utf8_lossy(&out.stdout).trim());
    }
    #[cfg(target_os = "linux")]
    for (file, prefix) in [
        ("/proc/cpuinfo", "model name"),
        ("/proc/self/status", "Cpus_allowed_list"),
    ] {
        if let Ok(info) = std::fs::read_to_string(file)
            && let Some(line) = info.lines().find(|line| line.starts_with(prefix))
        {
            println!("{line}");
        }
    }
    println!(
        "workspace release profile opt-level=3 thin-lto codegen-units=1 panic=abort; RUSTFLAGS={:?} CARGO_ENCODED_RUSTFLAGS={:?}",
        std::env::var_os("RUSTFLAGS"),
        std::env::var_os("CARGO_ENCODED_RUSTFLAGS")
    );
}

fn timed(slab: bool, worker: &mut Worker, corpus: &Corpus, repeats: u64) -> (Counts, f64) {
    let start = Instant::now();
    let counts = if slab {
        worker.batch::<true, false>(corpus, repeats)
    } else {
        worker.batch::<false, false>(corpus, repeats)
    };
    let seconds = start.elapsed().as_secs_f64();
    corpus.verify(worker);
    (counts, seconds)
}

struct Fixture {
    corpus: Corpus,
    worker: Worker,
    expected: Counts,
    repeats: u64,
    logs: Vec<f64>,
}

impl Fixture {
    fn prepare(corpus: Corpus, launch: u64, target: f64) -> Self {
        let name = corpus.name;
        let mut worker = corpus.worker();
        let expected = worker.batch::<false, true>(&corpus, 1);
        corpus.verify(&worker);
        assert_eq!(expected, worker.batch::<true, true>(&corpus, 1));
        let root_hash = corpus.verify(&worker);
        println!(
            "audit {name} launch={launch} episodes={:?} batch_edges={} batch_decisions={} terminal={} horizon={} full_trace={:016x} restored_roots={root_hash:016x}",
            corpus.episodes,
            expected.edges,
            expected.decisions,
            expected.terminal,
            expected.horizon,
            expected.trace
        );
        let mut repeats = 1;
        loop {
            let a = timed(false, &mut worker, &corpus, repeats);
            let b = timed(true, &mut worker, &corpus, repeats);
            assert_eq!(a.0, b.0);
            let seconds = a.1.min(b.1);
            if seconds >= target.min(0.25) {
                repeats = (repeats as f64 * target / seconds).ceil() as u64;
                break;
            }
            repeats *= 2;
        }
        Self {
            corpus,
            worker,
            expected,
            repeats,
            logs: Vec::new(),
        }
    }

    fn time(&mut self, slab: bool) -> (Counts, f64) {
        timed(slab, &mut self.worker, &self.corpus, self.repeats)
    }

    fn report(
        &mut self,
        launch: u64,
        window: usize,
        b_first: bool,
        a: (Counts, f64),
        b: (Counts, f64),
    ) {
        let ((a, sa), (b, sb)) = (a, b);
        assert_eq!(a.edges, b.edges);
        assert_eq!(a.edges, self.expected.edges * self.repeats);
        assert_eq!(a, b);
        let name = self.corpus.name;
        let edges = a.edges as f64;
        let decisions = a.decisions as f64;
        let ratio = sa / sb;
        self.logs.push(ratio.ln());
        println!(
            "raw {name} launch={launch} window={window} order={} repeats={} edges={} decisions={} trace={:016x} A_s={sa:.6} B_s={sb:.6} A_dec_s={:.2} B_dec_s={:.2} A_edge_s={:.2} B_edge_s={:.2} A_ns_edge={:.3} B_ns_edge={:.3} ratio={ratio:.6}",
            if b_first { "BA" } else { "AB" },
            self.repeats,
            a.edges,
            a.decisions,
            a.trace,
            decisions / sa,
            decisions / sb,
            edges / sa,
            edges / sb,
            sa * 1e9 / edges,
            sb * 1e9 / edges
        );
        let ((copy, c), (sparse, s)) = if b_first {
            let sparse = model::time::<true>(a.edges);
            (model::time::<false>(a.edges), sparse)
        } else {
            (model::time::<false>(a.edges), model::time::<true>(a.edges))
        };
        assert_eq!(c, s);
        println!(
            "synthetic {name} launch={launch} window={window} edges={} copy_ns_edge={:.3} sparse_ns_edge={:.3} checksum={c:016x}",
            a.edges,
            copy.as_secs_f64() * 1e9 / edges,
            sparse.as_secs_f64() * 1e9 / edges
        );
    }
}

fn measure(launch: u64, windows: usize, window_ms: u64) {
    let target = Duration::from_millis(window_ms).as_secs_f64() / 2.0;
    let mut fixtures = [
        Corpus::new(NAMES[0], tier_0a_match_spec()),
        Corpus::new(NAMES[1], build_worlds_2026_match_spec().0),
    ]
    .map(|corpus| Fixture::prepare(corpus, launch, target));
    let mut order: Vec<_> = (0..windows).map(|i| i % 2 == 0).collect();
    for i in (1..windows).rev() {
        let r = keyed_u64(41, launch, RngDomain::DrawChoice, i as u64);
        order.swap(i, (r % (i as u64 + 1)) as usize);
    }
    for (window, b_first) in order.into_iter().enumerate() {
        let first = fixtures.each_mut().map(|f| f.time(b_first));
        let second = fixtures.each_mut().map(|f| f.time(!b_first));
        let (a, b) = if b_first {
            (second, first)
        } else {
            (first, second)
        };
        for ((fixture, a), b) in fixtures.iter_mut().zip(a).zip(b) {
            fixture.report(launch, window, b_first, a, b);
        }
    }
    for fixture in fixtures {
        let (lo, hi) = bootstrap(&fixture.logs);
        println!(
            "launch_gmean {} {:.12} window_bootstrap95=[{lo:.6},{hi:.6}]",
            fixture.corpus.name,
            mean(&fixture.logs).exp()
        );
    }
}

fn mean(values: &[f64]) -> f64 {
    values.iter().sum::<f64>() / values.len() as f64
}

// Percentile bootstrap of paired log throughput ratios, conditional on this launch.
fn bootstrap(logs: &[f64]) -> (f64, f64) {
    let mut samples = [0.0_f64; 2000];
    for (i, value) in samples.iter_mut().enumerate() {
        let sum: f64 = (0..logs.len())
            .map(|j| {
                let draw = keyed_u64(SEED, i as u64, RngDomain::DrawChoice, j as u64);
                logs[(draw % logs.len() as u64) as usize]
            })
            .sum();
        *value = (sum / logs.len() as f64).exp();
    }
    samples.sort_unstable_by(f64::total_cmp);
    (samples[49], samples[1949])
}
