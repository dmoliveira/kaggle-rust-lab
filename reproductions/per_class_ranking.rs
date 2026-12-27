// Four synthetic classes. One is absent, two rows tie on a class score.
use tabrivet::ClassificationScores;

fn main() {
    let y = [0, 0, 1, 2, 2, 2];
    let p = [
        [0.70, 0.10, 0.15, 0.05],
        [0.35, 0.45, 0.15, 0.05],
        [0.35, 0.40, 0.20, 0.05],
        [0.40, 0.05, 0.50, 0.05],
        [0.25, 0.10, 0.60, 0.05],
        [0.15, 0.70, 0.10, 0.05],
    ];
    let mut acc = ClassificationScores::new(4).unwrap();
    for (&label, row) in y.iter().zip(&p) {
        acc.push_probabilities_f64(label, row).unwrap();
    }
    let report = acc.finish().unwrap();
    assert_eq!((report.roc_auc, report.average_precision), (None, None));
    println!(
        "multiclass auc={:?} ap={:?}",
        report.roc_auc, report.average_precision
    );
    let mut macro_sum = 0.0;
    let mut weighted_sum = 0.0;
    let mut valid = 0;
    for c in 0..4 {
        let mut binary = ClassificationScores::new(2).unwrap();
        let mut support = 0;
        let mut wins = 0.0;
        for (&label, row) in y.iter().zip(&p) {
            let target = usize::from(label == c);
            let v = row[c];
            binary
                .push_probabilities_f64(target, &[1.0 - v, v])
                .unwrap();
            if label == c {
                support += 1;
                for (&other, q) in y.iter().zip(&p) {
                    if other != c {
                        wins += if v > q[c] {
                            1.0
                        } else if v == q[c] {
                            0.5
                        } else {
                            0.0
                        };
                    }
                }
            }
        }
        let r = binary.finish().unwrap();
        if support == 0 || support == y.len() {
            assert_eq!(r.roc_auc, None);
            println!("class={c} positives={support} auc=undefined");
        } else {
            let auc = r.roc_auc.unwrap();
            let pairs = support * (y.len() - support);
            assert!((auc - wins / pairs as f64).abs() < 1e-12);
            println!(
                "class={c} positives={support} auc={auc:.6} ap={:.6}",
                r.average_precision.unwrap()
            );
            valid += 1;
            macro_sum += auc;
            weighted_sum += auc * support as f64;
        }
    }
    let macro_auc = macro_sum / valid as f64;
    let weighted_auc = weighted_sum / y.len() as f64;
    assert_eq!(valid, 3);
    assert!((macro_auc - weighted_auc).abs() > 0.001);
    println!("defined={valid}/4 macro={macro_auc:.6} weighted={weighted_auc:.6}");
}
