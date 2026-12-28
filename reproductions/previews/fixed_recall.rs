//! Check the fixed-class API on the 19 invented observations in balanced.rs.
//! Run with python3 scripts/verify_extensions.py --example fixed_recall.
use sklearn_rust::{Labels, metrics::PairedBalancedAccuracyBootstrap as Comparison};

// Group, label, support, hits for A, hits for B. Groups and labels use sparse keys.
const BLOCKS: [(usize, usize, usize, usize, usize); 8] = [
    (7, 4, 6, 6, 2),
    (7, 17, 1, 0, 1),
    (23, 4, 3, 2, 0),
    (23, 17, 2, 2, 1),
    (91, 4, 3, 2, 1),
    (91, 91, 1, 0, 1),
    (105, 17, 1, 0, 1),
    (105, 91, 2, 1, 2),
];

// Work directly from group multiplicities. Class 4 has six examples in the
// first group, three in the second and three in the third. Its change in
// correct predictions is -4, -2 and -1 respectively. Repeat for 17 and 91.
fn expected([w, x, y, z]: [usize; 4]) -> Option<f64> {
    let [w, x, y, z] = [w, x, y, z].map(|v| v as i64);
    let (a, b, c) = (6 * w + 3 * x + 3 * y, w + 2 * x + z, y + 2 * z);
    if a * b * c == 0 {
        return None;
    }
    // The small integer products here preserve exact ties.
    let hits = (-4 * w - 2 * x - y) * b * c + (w - x + z) * a * c + (y + z) * a * b;
    Some(hits as f64 / (3 * a * b * c) as f64)
}

fn main() {
    let (mut groups, mut truth, mut a, mut b) = (vec![], vec![], vec![], vec![]);
    for (g, label, n, ha, hb) in BLOCKS {
        let wrong = if label == 4 { 17 } else { 4 };
        for i in 0..n {
            groups.push(g);
            truth.push(label);
            a.push(if i < ha { label } else { wrong });
            b.push(if i < hb { label } else { wrong });
        }
    }
    let [truth, a, b] = [truth, a, b].map(Labels::from_vec);
    let forward = Comparison::new(&truth, &b, &a, &groups).unwrap();
    let reverse = Comparison::new(&truth, &a, &b, &groups).unwrap();
    assert_eq!(forward.classes(), &[4, 17, 91]);
    assert_eq!(forward.groups(), &[7, 23, 91, 105]);
    let draws = (0..256).map(|mut code| {
        let mut counts = [0; 4];
        for _ in 0..4 {
            counts[code % 4] += 1;
            code /= 4;
        }
        let result = forward.difference(&counts).unwrap();
        match (result, expected(counts)) {
            (Some(got), Some(want)) => {
                assert!((got - want).abs() < 1e-14);
                assert_eq!(got.total_cmp(&0.), want.total_cmp(&0.));
            }
            (None, None) => {}
            _ => panic!("Different class coverage for {counts:?}"),
        }
        assert_eq!(reverse.difference(&counts).unwrap(), result.map(|x| -x));
        counts
    });
    let report = forward.resample(draws).unwrap();
    assert_eq!(report.observed, 1. / 9.);
    assert_eq!(
        (report.attempted, report.valid, report.undefined),
        (256, 238, 18)
    );
    assert_eq!((report.wins, report.ties, report.losses), (194, 6, 38));
    let unsupported = forward.resample([[4, 0, 0, 0]]).unwrap();
    assert_eq!(unsupported.quantile(0.5).unwrap(), None);
    assert_eq!(unsupported.undefined, 1);
    println!(
        "B minus A {:+.6}. All 256 draws match in both directions.",
        report.observed
    );
    println!("194 wins, 6 ties, 38 losses and 18 draws missing a class.");
}
