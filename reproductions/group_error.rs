use tabrivet::{Metrics, WeightedScores};

fn audit(tag: &str, p: [f64; 5]) {
    let y = [4., 8., 40., 80., 9.];
    let group = [0, 0, 1, 1, 2];
    let w = [1., 1., 3., 3., 0.];
    let mut scores = WeightedScores::regression();
    let mut total = [0.; 3];
    let mut error = [0.; 3];
    for i in 0..y.len() {
        scores.push(y[i], p[i], w[i]).unwrap();
        total[group[i]] += w[i];
        error[group[i]] += w[i] * (p[i] - y[i]);
    }
    let report = scores.finish().unwrap();
    assert_eq!(report.positive_rows, 4);
    assert_eq!(report.zero_rows, 1);
    let Metrics::Regression { rmse, mae, r2, .. } = report.metrics else {
        unreachable!()
    };
    let mass = report.weight_sum;
    let mut between = 0.;
    let mut within = 0.;
    for i in 0..y.len() {
        if w[i] == 0. {
            continue;
        }
        let g = group[i];
        let mean = error[g] / total[g];
        between += w[i] * mean * mean;
        within += w[i] * (p[i] - y[i] - mean).powi(2);
    }
    let b = (between / mass).sqrt();
    let v = (within / mass).sqrt();
    assert!((rmse - b.hypot(v)).abs() < 1e-12);
    println!(
        "{tag} RMSE={rmse:.3} MAE={mae:.3} R2={:.6} bias={b:.3} variation={v:.3}",
        r2.unwrap()
    );
}

fn main() {
    audit("fixed", [6., 10., 38., 78., 999.]);
    audit("moving", [6., 6., 42., 78., 999.]);
    audit("mixed", [6., 10., 42., 78., 999.]);
}
