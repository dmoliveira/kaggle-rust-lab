//! Two checks for multiclass measurements. Every row is invented.
//! Run with python3 scripts/verify_extensions.py --example balanced.
use sklearn_rust::{
    Labels,
    metrics::native::{accuracy_score, balanced_accuracy_score},
};
use tabrivet::matrix::{
    CsrMatrix,
    classifier::{Architecture, Config},
};

fn sparse_rows(spec: &[(u32, usize, usize)]) -> (CsrMatrix, Vec<usize>) {
    let mut tokens = Vec::new();
    let mut labels = Vec::new();
    for &(word, class, count) in spec {
        tokens.extend(std::iter::repeat_n((word, 1.0), count));
        labels.extend(std::iter::repeat_n(class, count));
    }
    let ptr = (0..=labels.len()).collect();
    (CsrMatrix::from_csr_parts(4, ptr, tokens).unwrap(), labels)
}

fn checkpoints() {
    let (x, y) = sparse_rows(&[(0, 0, 50), (1, 1, 20), (2, 2, 3), (2, 1, 5), (3, 2, 100)]);
    let (v, z) = sparse_rows(&[(0, 0, 80), (1, 1, 12), (2, 2, 4), (2, 1, 10)]);
    let mut cfg = Config::new(Architecture::Logistic, 3);
    cfg.seed = 42;
    cfg.learning_rate = 0.10;
    cfg.epochs = 8;
    let fit = cfg.fit((&x, &y), (&v, &z), 1 << 20).unwrap();
    assert!(
        fit.history
            .windows(2)
            .all(|w| w[0].validation_loss > w[1].validation_loss)
    );
    assert_eq!(fit.best_epoch, 8);
    let mut best = (0, 0.);
    for end in 1..=8 {
        // Loss decreases on this fixture. Every prefix therefore returns its last weights.
        cfg.epochs = end;
        let current = cfg.fit((&x, &y), (&v, &z), 1 << 20).unwrap();
        assert_eq!(current.best_epoch, end);
        assert_eq!(current.history, fit.history[..end]);
        let prob = current.model.predict_proba(&v, 1 << 20).unwrap();
        let mut hits = [0; 3];
        let mut output = Vec::new();
        let mut loss = 0.;
        for (&label, row) in z.iter().zip(prob.rows()) {
            let top = (0..3).max_by(|i, j| row[*i].total_cmp(&row[*j])).unwrap();
            assert!(row.iter().filter(|&&v| v == row[top]).count() == 1);
            loss -= f64::from(row[label]).ln();
            hits[label] += usize::from(top == label);
            output.push(top);
        }
        loss /= z.len() as f64;
        // predict_proba stores f32, while the trainer sums losses in f64.
        assert!((loss - fit.history[end - 1].validation_loss).abs() < 1.0e-6);
        let actual = Labels::from_vec(z.clone());
        let predicted = Labels::from_vec(output);
        let acc = accuracy_score(&actual, &predicted).unwrap();
        let score = balanced_accuracy_score(&actual, &predicted).unwrap();
        let direct = (hits[0] as f64 / 80. + hits[1] as f64 / 22. + hits[2] as f64 / 4.) / 3.;
        assert!((score - direct).abs() < 1.0e-14);
        assert_eq!(hits, if end == 1 { [80, 12, 4] } else { [80, 22, 0] });
        println!(
            "Epoch {end} loss {loss:.6}, accuracy {acc:.6}, balanced {score:.6}, correct {hits:?}"
        );
        if score > best.1 {
            best = (end, score);
        }
    }
    assert_eq!(best.0, 1);
    println!(
        "Log loss chose epoch {}. Balanced accuracy chose epoch {}.",
        fit.best_epoch, best.0
    );
}

// Each block supplies group ID, true class, support and correct counts for A and B.
const BLOCKS: [(usize, usize, i64, i64, i64); 8] = [
    (7, 4, 6, 6, 2),
    (7, 17, 1, 0, 1),
    (23, 4, 3, 2, 0),
    (23, 17, 2, 2, 1),
    (91, 4, 3, 2, 1),
    (91, 91, 1, 0, 1),
    (105, 17, 1, 0, 1),
    (105, 91, 2, 1, 2),
];
const CLASSES: [usize; 3] = [4, 17, 91];
const GROUPS: [usize; 4] = [7, 23, 91, 105];
fn group_diff(counts: [i64; 4]) -> Option<f64> {
    let mut total = [0; 3];
    let mut net = [0; 3];
    for (g, label, n, a, b) in BLOCKS {
        let i = CLASSES.binary_search(&label).unwrap();
        let weight = counts[GROUPS.binary_search(&g).unwrap()];
        total[i] += weight * n;
        net[i] += weight * (b - a);
    }
    if total.contains(&0) {
        return None;
    }
    // Common denominator keeps exact ties at zero for this small, bounded fixture.
    // Products fit in i64 here because one draw has at most 28 rows.
    let denom: i64 = total.into_iter().product();
    let numerator: i64 = (0..3).map(|i| net[i] * (denom / total[i])).sum();
    Some(numerator as f64 / (3 * denom) as f64)
}
fn expanded(groups: [usize; 4]) -> (f64, f64, bool) {
    let mut truth = vec![];
    let mut a = vec![];
    let mut b = vec![];
    for group in groups {
        for (g, label, n, ha, hb) in BLOCKS {
            if group != g {
                continue;
            }
            let wrong = if label == 4 { 17 } else { 4 };
            for i in 0..n {
                truth.push(label);
                a.push(if i < ha { label } else { wrong });
                b.push(if i < hb { label } else { wrong });
            }
        }
    }
    let complete = CLASSES.iter().all(|c| truth.contains(c));
    let (y, a, b) = (
        Labels::from_vec(truth),
        Labels::from_vec(a),
        Labels::from_vec(b),
    );
    let ordinary = accuracy_score(&y, &b).unwrap() - accuracy_score(&y, &a).unwrap();
    let macro_delta =
        balanced_accuracy_score(&y, &b).unwrap() - balanced_accuracy_score(&y, &a).unwrap();
    (ordinary, macro_delta, complete)
}

fn draws() {
    let (acc, balanced, complete) = expanded(GROUPS);
    assert!(complete && (acc + 4. / 19.).abs() < 1.0e-14 && (balanced - 1. / 9.).abs() < 1.0e-14);
    let (mut wins, mut ties, mut losses, mut missing) = (0, 0, 0, 0);
    for mut code in 0..256 {
        let mut counts = [0; 4];
        let groups = std::array::from_fn(|_| {
            let j = code % 4;
            code /= 4;
            counts[j] += 1;
            GROUPS[j]
        });
        let (_, observed, complete) = expanded(groups);
        let candidate = group_diff(counts);
        assert_eq!(candidate.is_some(), complete);
        if let Some(change) = candidate {
            assert!((change - observed).abs() < 1.0e-14);
            if change > 0. {
                wins += 1
            } else if change < 0. {
                losses += 1
            } else {
                ties += 1
            }
        } else {
            // The existing scalar score averages the classes present in the draw.
            assert!(observed.is_finite());
            missing += 1;
        }
    }
    assert_eq!((wins, ties, losses, missing), (194, 6, 38, 18));
    assert_eq!(group_diff([0; 4]), None);
    println!("B minus A. Accuracy {acc:+.6}, balanced {balanced:+.6}.");
    println!("All 256 draws checked. W/T/L {wins}/{ties}/{losses}, {missing} missing a class.");
}
fn main() {
    checkpoints();
    draws();
}
