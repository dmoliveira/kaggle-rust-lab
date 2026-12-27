use sklearn_rust::{
    Result, Vector,
    metrics::native::{RegressionMetric::Rmse, RegressionStats},
};
use std::hint::black_box;
use std::time::Instant;
fn main() -> Result<()> {
    let n = 150_000;
    let x = Vector::from_shape_fn(n, |i| ((i * 37 % 101) as f64 - 50.) * 0.125);
    let y = Vector::from_shape_fn(n, |i| 0.75 * x[i] + ((i * 17 % 71) as f64 - 35.) * 0.0625);
    let mut out = 0.;
    for (case, k) in [("standard", 0), ("perfect", 0), ("bias", 0), ("tiny", -600)] {
        let s = 2f64.powi(k);
        let input = &x * s;
        let pred = match case {
            "perfect" => input.clone(),
            "bias" => &input + 0.5,
            _ => &y * s,
        };
        for i in 0..22 {
            let tic = Instant::now();
            for _ in 0..5 {
                let score = black_box(RegressionStats::from_vectors(
                    black_box(&input),
                    black_box(&pred),
                )?);
                out = black_box(score.score(Rmse)? / s);
            }
            let duration = tic.elapsed().as_nanos() as f64 / (n * 5) as f64;
            if i >= 2 {
                println!("{case},{i},{duration:.6},{out:.10}");
            }
        }
    }
    assert!(out.is_finite());
    Ok(())
}
