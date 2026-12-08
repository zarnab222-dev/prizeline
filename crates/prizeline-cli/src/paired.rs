//! Shared paired-window protocol for `bench-search` / `bench-env`: balanced
//! randomized A/B order, a read-only cache scrub run outside timing, and a
//! percentile bootstrap of paired log ratios (same estimator as `bench-undo`).

use prizeline_core::{RngDomain, keyed_u64};

pub(crate) const PAIRED_USAGE: &str = "paired mode: --windows N [--order-seed U64] [--flush-llc-mb MB] [--vs \"<B flags>\"] (B defaults to A: A/A null check)";
const RESAMPLES: usize = 2000;

pub(crate) struct Paired {
    pub windows: usize,
    pub order_seed: u64,
    pub flush_llc_mb: usize,
    /// Flags applied on top of A's flags to build variant B; empty = A/A.
    pub vs: Vec<String>,
}

/// Split paired-mode flags from the remaining command flags. `None` when
/// `--windows` is absent (single-pass mode, unchanged output).
pub(crate) fn split_args(
    mut args: impl Iterator<Item = String>,
) -> Result<(Option<Paired>, Vec<String>), String> {
    let mut rest = Vec::new();
    let mut windows = None;
    let mut paired = Paired {
        windows: 0,
        order_seed: 41,
        flush_llc_mb: 0,
        vs: Vec::new(),
    };
    let mut extra = false;
    while let Some(flag) = args.next() {
        if !matches!(
            flag.as_str(),
            "--windows" | "--order-seed" | "--flush-llc-mb" | "--vs"
        ) {
            rest.push(flag);
            continue;
        }
        let val = args
            .next()
            .ok_or_else(|| format!("missing value for {flag}\n{PAIRED_USAGE}"))?;
        let invalid = || format!("invalid argument {flag} {val}\n{PAIRED_USAGE}");
        match flag.as_str() {
            "--windows" => windows = Some(val.parse().map_err(|_| invalid())?),
            "--order-seed" => paired.order_seed = val.parse().map_err(|_| invalid())?,
            "--flush-llc-mb" => paired.flush_llc_mb = val.parse().map_err(|_| invalid())?,
            _ => paired.vs = val.split_whitespace().map(str::to_owned).collect(),
        }
        extra |= flag != "--windows";
    }
    match windows {
        None if extra => Err(format!("paired flags require --windows\n{PAIRED_USAGE}")),
        None => Ok((None, rest)),
        Some(0) => Err(format!("--windows must be positive\n{PAIRED_USAGE}")),
        Some(w) => {
            paired.windows = w;
            Ok((Some(paired), rest))
        }
    }
}

/// Balanced A-first/B-first sequence (`true` = B runs first), Fisher-Yates
/// shuffled under `order_seed`.
pub(crate) fn order(windows: usize, order_seed: u64, stream: u64) -> Vec<bool> {
    let mut order: Vec<_> = (0..windows).map(|i| i % 2 == 0).collect();
    for i in (1..windows).rev() {
        let r = keyed_u64(order_seed, stream, RngDomain::DrawChoice, i as u64);
        order.swap(i, (r % (i as u64 + 1)) as usize);
    }
    order
}

/// Read-only last-level-cache eviction buffer. Filled once at construction;
/// `scrub` only loads one word per 64-byte line.
pub(crate) struct Scrub(Vec<u64>);

impl Scrub {
    pub fn new(mb: usize) -> Self {
        Self((0..mb * (1 << 20) / 8).map(|i| i as u64 | 1).collect())
    }

    pub fn scrub(&self) -> u64 {
        let sum = self
            .0
            .iter()
            .step_by(8)
            .fold(0u64, |acc, &v| acc.wrapping_add(v));
        std::hint::black_box(sum)
    }
}

pub(crate) fn mean(values: &[f64]) -> f64 {
    values.iter().sum::<f64>() / values.len() as f64
}

/// Percentile bootstrap 95% interval of `exp(mean(logs))`, resampling windows.
pub(crate) fn bootstrap(logs: &[f64], seed: u64) -> (f64, f64) {
    let mut samples = [0.0_f64; RESAMPLES];
    for (i, value) in samples.iter_mut().enumerate() {
        let sum: f64 = (0..logs.len())
            .map(|j| {
                let draw = keyed_u64(seed, i as u64, RngDomain::DrawChoice, j as u64);
                logs[(draw % logs.len() as u64) as usize]
            })
            .sum();
        *value = (sum / logs.len() as f64).exp();
    }
    samples.sort_unstable_by(f64::total_cmp);
    (samples[49], samples[1949])
}

/// One window's timed result for one variant.
pub(crate) struct Sample {
    pub seconds: f64,
    pub rate: f64,
    pub digest: u64,
}

/// Drive the interleaved windows. `run(b, window)` executes one fixed-work
/// window of variant A (`false`) or B (`true`); the scrub runs before each.
/// Prints one JSON line per window plus a summary; returns `(gmean, lo, hi,
/// all_digests_equal)`.
pub(crate) fn drive(
    p: &Paired,
    rate_unit: &str,
    mut run: impl FnMut(bool, usize) -> Result<Sample, String>,
) -> Result<(f64, f64, f64, bool), String> {
    let scrub = Scrub::new(p.flush_llc_mb);
    let mut logs = Vec::with_capacity(p.windows);
    let mut all_equal = true;
    for (window, b_first) in order(p.windows, p.order_seed, 0).into_iter().enumerate() {
        let mut timed = |b| {
            scrub.scrub();
            run(b, window)
        };
        let first = timed(b_first)?;
        let second = timed(!b_first)?;
        let (a, b) = if b_first {
            (second, first)
        } else {
            (first, second)
        };
        let ratio = b.rate / a.rate;
        let equal = a.digest == b.digest;
        all_equal &= equal;
        logs.push(ratio.ln());
        println!(
            concat!(
                "{{\"window\":{},\"order\":\"{}\",\"a_s\":{:.6},\"b_s\":{:.6},\"a_{unit}\":{:.3},\"b_{unit}\":{:.3},",
                "\"ratio_b_over_a\":{:.6},\"a_digest\":\"{:016x}\",\"b_digest\":\"{:016x}\",\"digests_equal\":{}}}"
            ),
            window,
            if b_first { "BA" } else { "AB" },
            a.seconds,
            b.seconds,
            a.rate,
            b.rate,
            ratio,
            a.digest,
            b.digest,
            equal,
            unit = rate_unit,
        );
    }
    let (lo, hi) = bootstrap(&logs, p.order_seed);
    Ok((mean(&logs).exp(), lo, hi, all_equal))
}

/// Shared summary fields for the final paired JSON line.
pub(crate) fn summary_fields(p: &Paired, gmean: f64, lo: f64, hi: f64, equal: bool) -> String {
    format!(
        concat!(
            "\"paired\":true,\"aa_null\":{},\"vs\":\"{}\",\"windows\":{},\"order_seed\":{},\"flush_llc_mb\":{},",
            "\"gmean_ratio_b_over_a\":{:.6},\"bootstrap95\":[{:.6},{:.6}],\"all_digests_equal\":{}"
        ),
        p.vs.is_empty(),
        p.vs.join(" ").replace('"', "'"),
        p.windows,
        p.order_seed,
        p.flush_llc_mb,
        gmean,
        lo,
        hi,
        equal,
    )
}

/// A/A runs must reproduce identical digests on every window.
pub(crate) fn check_aa(p: &Paired, equal: bool) -> Result<(), String> {
    if p.vs.is_empty() && !equal {
        return Err("A/A null check failed: digests differ between identical variants".into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(s: &str) -> impl Iterator<Item = String> + '_ {
        s.split_whitespace().map(String::from)
    }

    #[test]
    fn split_keeps_single_pass_args_untouched() {
        let (p, rest) = split_args(args("--batch 4 --seed 9")).unwrap();
        assert!(p.is_none());
        assert_eq!(rest, ["--batch", "4", "--seed", "9"]);
        assert!(split_args(args("--order-seed 3")).is_err());
        assert!(split_args(args("--windows 0")).is_err());
        assert!(split_args(args("--windows")).is_err());
    }

    #[test]
    fn split_extracts_paired_flags_and_vs_tokens() {
        let mut it = vec![
            "--batch".to_owned(),
            "4".into(),
            "--windows".into(),
            "6".into(),
            "--vs".into(),
            "--threads 2".into(),
            "--flush-llc-mb".into(),
            "8".into(),
        ]
        .into_iter();
        let (p, rest) = split_args(&mut it).unwrap();
        let p = p.unwrap();
        assert_eq!((p.windows, p.order_seed, p.flush_llc_mb), (6, 41, 8));
        assert_eq!(p.vs, ["--threads", "2"]);
        assert_eq!(rest, ["--batch", "4"]);
    }

    #[test]
    fn order_is_balanced_and_seeded() {
        for w in [1, 2, 7, 10] {
            let o = order(w, 41, 0);
            assert_eq!(o.iter().filter(|&&b| b).count(), w.div_ceil(2));
            assert_eq!(o, order(w, 41, 0));
        }
        assert_ne!(order(10, 41, 0), order(10, 42, 0));
    }

    #[test]
    fn bootstrap_of_constant_ratio_is_degenerate_and_covers_gmean() {
        let (lo, hi) = bootstrap(&[0.0; 5], 1);
        assert_eq!((lo, hi), (1.0, 1.0));
        let logs = [0.01, -0.02, 0.03, 0.0, -0.01];
        let (lo, hi) = bootstrap(&logs, 1);
        let g = mean(&logs).exp();
        assert!(lo <= g && g <= hi);
    }

    #[test]
    fn scrub_reads_every_line_without_writing() {
        let s = Scrub::new(1);
        let before = s.0.clone();
        assert_eq!(s.scrub(), s.scrub());
        assert_eq!(s.0, before);
        assert_eq!(Scrub::new(0).scrub(), 0);
    }

    #[test]
    fn drive_reports_unit_ratio_for_identical_variants() {
        let p = Paired {
            windows: 4,
            order_seed: 41,
            flush_llc_mb: 0,
            vs: Vec::new(),
        };
        let mut calls = Vec::new();
        let (g, lo, hi, eq) = drive(&p, "rate", |b, w| {
            calls.push((b, w));
            Ok(Sample {
                seconds: 1.0,
                rate: 10.0,
                digest: w as u64,
            })
        })
        .unwrap();
        assert_eq!((g, lo, hi, eq), (1.0, 1.0, 1.0, true));
        assert_eq!(calls.len(), 8);
        assert!(check_aa(&p, eq).is_ok());
        assert!(check_aa(&p, false).is_err());
    }
}
