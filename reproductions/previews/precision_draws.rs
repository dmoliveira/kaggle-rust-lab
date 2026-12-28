//! Whole-group resampling for binary average precision on 12 invented rows.
//! Run with python3 scripts/verify_extensions.py --example precision_draws.
//! The small evaluator below is an independent consistency check. Use integer
//! copies of observations, with fixed scores and no refitting between draws.
use sklearn_rust::{
    Labels, Vector,
    metrics::{average_precision_score, average_precision_score_with_sample_weight},
};
use tabrivet::ClassificationScores;

pub struct Ranking {
    // Each entry ends at the last row of a distinct descending threshold.
    rows: Vec<(usize, usize, bool)>,
    groups: usize,
}

impl Ranking {
    // The assertions bound arithmetic and inputs in this example only.
    pub fn new(y: &[usize], scores: &[f64], group: &[usize], groups: usize) -> Self {
        assert!((1..=1_000_000).contains(&y.len()) && (1..=4096).contains(&groups));
        assert_eq!((scores.len(), group.len()), (y.len(), y.len()));
        assert!(group.iter().all(|&g| g < groups));
        assert!(y.iter().all(|&v| v <= 1) && scores.iter().all(|v| v.is_finite()));
        let mut ix: Vec<_> = (0..y.len()).collect();
        ix.sort_unstable_by(|&i, &j| scores[j].total_cmp(&scores[i]));
        let rows = ix
            .iter()
            .enumerate()
            .map(|(j, &i)| {
                let end = j + 1 == ix.len() || scores[i] != scores[ix[j + 1]];
                (group[i], y[i], end)
            })
            .collect();
        Self { rows, groups }
    }

    pub fn ap(&self, copies: &[usize]) -> Option<f64> {
        assert!(copies.len() == self.groups && copies.iter().all(|&c| c <= self.groups));
        let (mut seen, mut hits, mut step) = (0u64, 0u64, 0u64);
        let mut total = 0.0;
        for &(g, y, end) in &self.rows {
            let m = copies[g] as u64;
            seen += m;
            step += m * y as u64;
            if end && step != 0 {
                hits += step;
                total += (hits as f64 / seen as f64) * step as f64;
                step = 0;
            }
        }
        // This paired comparison skips draws without positives. The scalar
        // library APIs may have different, intentional conventions for them.
        (hits > 0).then(|| total / hits as f64)
    }
}

pub fn validate(
    y: &[usize],
    scores: &[f64],
    group: &[usize],
    copies: &[usize],
    expected: Option<f64>,
) {
    let mut tr = ClassificationScores::new(2).unwrap();
    let mut a = Vec::new();
    let mut b = Vec::new();
    let mut w = Vec::new();
    for ((&t, &p), &g) in y.iter().zip(scores).zip(group) {
        w.push(copies[g] as f64);
        for _ in 0..copies[g] {
            tr.push_probabilities_f64(t, &[1.0 - p, p]).unwrap();
            a.push(t);
            b.push(p);
        }
    }
    let sk_copies = average_precision_score(&Labels::from(a), &Vector::from(b)).unwrap();
    let sk_weights = average_precision_score_with_sample_weight(
        &Labels::from(y.to_vec()),
        &Vector::from(scores.to_vec()),
        &Vector::from(w),
    )
    .unwrap();
    let actual = tr.finish().unwrap().average_precision;
    assert_eq!(actual.is_some(), expected.is_some());
    let target = expected.unwrap_or(0.0);
    for ap in [actual.unwrap_or(0.0), sk_weights, sk_copies] {
        assert!((ap - target).abs() < 1e-11, "AP {ap} expected {target}");
    }
}

fn main() {
    let y = [1, 0, 0, 1, 0, 0, 1, 0, 0, 0, 0, 0];
    let g = [0, 0, 0, 1, 1, 1, 2, 2, 2, 3, 3, 3];
    let a = [
        0.90, 0.80, 0.70, 0.60, 0.50, 0.45, 0.30, 0.20, 0.10, 0.95, 0.85, 0.65,
    ];
    let b = [
        0.90, 0.30, 0.10, 0.80, 0.80, 0.20, 0.70, 0.10, 0.10, 0.50, 0.40, 0.25,
    ];
    let x = Ranking::new(&y, &a, &g, 4);
    let z = Ranking::new(&y, &b, &g, 4);
    let avg = |r: &Ranking| {
        (0..4)
            .filter_map(|i| {
                let mut c = [0; 4];
                c[i] = 1;
                r.ap(&c)
            })
            .sum::<f64>()
            / 3.0
    };
    let all = [1; 4];
    assert_eq!(avg(&x), 1.0);
    assert!((avg(&z) - 5.0 / 6.0).abs() < 1e-12);
    let (ax, bx) = (x.ap(&all).unwrap(), z.ap(&all).unwrap());
    assert!((ax - (0.5 + 2.0 / 7.0 + 0.3) / 3.0).abs() < 1e-12);
    assert!((bx - 29.0 / 36.0).abs() < 1e-12);
    println!(
        "Mean over supported groups A {:.8} B {:.8}",
        avg(&x),
        avg(&z)
    );
    println!("Pooled AP A {ax:.8} B {bx:.8}");
    let mut tally = [0usize; 4];
    for draw in 0usize..256 {
        let mut counts = [0; 4];
        for index in 0..4 {
            counts[(draw >> (2 * index)) & 3] += 1;
        }
        let (u, v) = (x.ap(&counts), z.ap(&counts));
        validate(&y, &a, &g, &counts, u);
        validate(&y, &b, &g, &counts, v);
        match (u, v) {
            (Some(l), Some(r)) if (r - l).abs() <= 1e-12 => tally[1] += 1,
            (Some(l), Some(r)) => tally[if r > l { 0 } else { 2 }] += 1,
            (None, None) => tally[3] += 1,
            _ => unreachable!("both models have the same labels and weights"),
        }
    }
    assert_eq!(tally[3], 1);
    println!("All 256 ordered draws, B wins / ties / losses / unsupported {tally:?}");
    for (actual, p, want) in [
        ([0, 1], [-0.0, 0.0], Some(0.5)),
        ([1, 1], [0.4, 0.4], Some(1.0)),
        ([0, 0], [0.1, 0.2], None),
    ] {
        assert_eq!(Ranking::new(&actual, &p, &[0, 0], 1).ap(&[1]), want);
        validate(&actual, &p, &[0, 0], &[1], want);
    }
}
