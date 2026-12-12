//! Replay the eight paired timing blocks from the workspace root, without a GPU.
//! Only the two pre-specified endpoints enter the randomization tests.
use std::fs;

const PAIRS: usize = 8;
const RETAINED: f64 = 262_144.0;

fn report(name: &str, order: u8, times: &[[f64; 2]; PAIRS]) {
    let log_ratios = times.map(|[a, b]| (a / b).ln());
    let log_sum = log_ratios.iter().sum::<f64>();
    let assignments = (0..=u8::MAX).filter(|mask| mask.count_ones() == 4);
    let mut extreme = 0;
    for mask in assignments {
        // A different order swaps the observed times in just those pairs.
        let permuted = log_ratios
            .iter()
            .enumerate()
            .map(|(i, &x)| {
                if (mask ^ order) & (1 << i) == 0 {
                    x
                } else {
                    -x
                }
            })
            .sum::<f64>();
        if permuted.abs() + 1e-12 >= log_sum.abs() {
            extreme += 1;
        }
    }

    // At alpha = .05 only a unique maximum and its reverse reject (2/70).
    // At the lower endpoint the smallest adjusted AB contrast ties the
    // largest reversed BA contrast. The upper endpoint reverses that ranking.
    let mut bounds = [(f64::INFINITY, f64::NEG_INFINITY); 2];
    for (i, &x) in log_ratios.iter().enumerate() {
        let (lo, hi) = &mut bounds[((order >> i) & 1) as usize];
        *lo = lo.min(x);
        *hi = hi.max(x);
    }
    let [(min_ba, max_ba), (min_ab, max_ab)] = bounds;
    let pooled =
        [0, 1].map(|arm| RETAINED * PAIRS as f64 / times.iter().map(|t| t[arm]).sum::<f64>());
    println!(
        "{name}: {:.2} -> {:.2} retained decisions/s, paired B/A {:.6} [{:.6}, {:.6}], p={extreme}/70",
        pooled[0],
        pooled[1],
        (log_sum / PAIRS as f64).exp(),
        ((min_ab + min_ba) / 2.0).exp(),
        ((max_ab + max_ba) / 2.0).exp()
    );
}

fn main() {
    let csv =
        fs::read_to_string("docs/bench-l4-20261212.csv").expect("run from the workspace root");
    let mut rows = csv.lines();
    assert!(
        rows.next()
            .unwrap()
            .starts_with("pair,order,restore,A_col_s,A_opt_s,B_col_s,B_opt_s,")
    );
    let mut order = 0u8;
    let mut training = [[0.0; 2]; PAIRS];
    let mut rollout = training;
    for i in 0..PAIRS {
        let mut cols = rows.next().unwrap().split(',');
        assert_eq!(cols.next().unwrap().parse::<usize>().unwrap(), i + 1);
        match cols.next().unwrap() {
            "AB" => order |= 1 << i,
            "BA" => (),
            _ => panic!("invalid pair order"),
        }
        let _restore = cols.next().unwrap();
        let mut seconds = || cols.next().unwrap().parse::<f64>().unwrap();
        for arm in 0..2 {
            let (col, opt) = (seconds(), seconds());
            assert!(col > 0.0 && opt > 0.0 && (col + opt).is_finite());
            rollout[i][arm] = col;
            training[i][arm] = col + opt;
        }
    }
    assert!(rows.next().is_none() && order.count_ones() == 4);
    report("training", order, &training);
    report("rollout", order, &rollout);
}
