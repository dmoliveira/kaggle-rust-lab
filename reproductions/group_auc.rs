// A toy quality-control task. Evaluate pairs only within a production line.
use sklearn_rust::{Labels, Vector, metrics::roc_auc_score};
type Row = (usize, usize, f64);
fn score(rows: &[Row]) -> f64 {
    let y = Labels::from_iter(rows.iter().map(|r| r.1));
    let s = Vector::from_iter(rows.iter().map(|r| r.2));
    roc_auc_score(&y, &s).unwrap()
}
fn grouped(rows: &[Row], verbose: bool) -> [f64; 2] {
    let mut sum = 0.0;
    let mut denom = 0;
    let mut wins = 0.0;
    let mut pairs = 0;
    for id in [7, 19, 52] {
        let subset: Vec<_> = rows.iter().copied().filter(|r| r.0 == id).collect();
        let n = subset.iter().filter(|r| r.1 == 5).count();
        let m = subset.len() - n;
        if n * m == 0 {
            assert_eq!(id, 52);
            if verbose {
                println!("group={id} n={n} m={m} undefined");
            }
            continue;
        }
        let mut count = 0.0;
        for a in subset.iter().filter(|r| r.1 == 5) {
            for b in subset.iter().filter(|r| r.1 == 2) {
                count += if a.2 > b.2 {
                    1.0
                } else if a.2 == b.2 {
                    0.5
                } else {
                    0.0
                };
            }
        }
        let auc = score(&subset);
        assert!((auc - count / (n * m) as f64).abs() < 1e-12);
        if verbose {
            println!("group={id} n={n} m={m} auc={auc:.6}");
        }
        sum += auc;
        denom += 1;
        wins += count;
        pairs += n * m;
    }
    assert_eq!((denom, pairs), (2, 10));
    [sum / denom as f64, wins / pairs as f64]
}
fn main() {
    let original: Vec<Row> = vec![
        (7, 5, 0.1),
        (19, 2, -0.0),
        (52, 2, 0.25),
        (19, 5, 0.0),
        (19, 2, -0.5),
        (7, 2, 0.3),
        (19, 5, 0.6),
        (19, 2, -0.25),
        (19, 5, 0.5),
    ];
    let [macro_auc, pair_auc] = grouped(&original, true);
    let mut shifted = original.clone();
    for r in &mut shifted {
        if r.0 == 19 {
            r.2 += 2.0;
        }
    }
    shifted.reverse();
    assert_eq!([macro_auc, pair_auc], grouped(&shifted, false));
    assert!((macro_auc - 17. / 36.).abs() < 1e-12 && (pair_auc - 0.85).abs() < 1e-12);
    let before = score(&original);
    let after = score(&shifted);
    assert!((before - after).abs() > 0.01);
    println!("defined=2/3 equal_groups={macro_auc:.6} equal_pairs={pair_auc:.6}");
    println!("pooled_before={before:.6} pooled_after={after:.6}");
}
