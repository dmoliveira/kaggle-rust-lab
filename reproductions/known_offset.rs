use tabrivet::{Metrics, WeightedScores};

fn score(y: [f64; 4], p: [f64; 4]) -> (f64, f64, f64) {
    let mut scores = WeightedScores::regression();
    for (target, estimate) in y.into_iter().zip(p) {
        scores.push(target, estimate, 1.).unwrap();
    }
    let Metrics::Regression { rmse, mae, r2, .. } = scores.finish().unwrap().metrics else {
        unreachable!()
    };
    (rmse, mae, r2.unwrap())
}

fn main() {
    // Know each meter's initial reading. Predict its change, report its final value.
    let start = [10., 20., 30., 40.];
    let end = [10., 21., 32., 43.];
    let change = std::array::from_fn(|i| end[i] - start[i]);
    let estimate = [1.; 4];
    let restored = std::array::from_fn(|i| start[i] + estimate[i]);
    let wrong = std::array::from_fn(|i| start[3 - i] + estimate[i]);
    let delta = score(change, estimate);
    let final_reading = score(end, restored);
    assert_eq!(delta.0, final_reading.0);
    assert_eq!(delta.1, final_reading.1);
    assert!((delta.2 + 0.2).abs() < 1e-12);
    assert!((final_reading.2 - (1. - 6. / 605.)).abs() < 1e-12);
    for (mode, (rmse, mae, r2)) in [
        ("change", delta),
        ("restored", final_reading),
        ("forgotten", score(end, estimate)),
        ("reversed", score(end, wrong)),
    ] {
        println!("{mode} RMSE={rmse:.6} MAE={mae:.6} R2={r2:.6}");
    }
}
