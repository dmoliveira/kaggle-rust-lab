//! Time the transformation and a query against the same synthetic input.
use sklearn_rust::{
    Array2, Labels, Vector,
    preprocessing::{TargetEncoder, TargetType},
};
use std::{hint::black_box, time::Instant};
fn main() {
    let n = 8192;
    let x = Array2::from_shape_fn((n, 3), |(i, j)| match j {
        0 => i % 2,
        1 => (i * 113 + 5) % 257,
        _ => (i * 17 + 3) % 4093,
    });
    let folds = Labels::from_shape_fn(n, |i| i % 5);
    for (case, kind, k) in [
        ("binary", TargetType::Binary, 0),
        ("ordinary", TargetType::Continuous, 0),
        ("tiny", TargetType::Continuous, -600),
    ] {
        let scale = 2f64.powi(k);
        let y = Vector::from_shape_fn(n, |i| (i % 2) as f64 * scale);
        let cfg = TargetEncoder {
            target_type: kind,
            ..Default::default()
        };
        for i in 0..17 {
            let start = Instant::now();
            let (fit, z) = cfg
                .fit_transform_with_folds(black_box(&x), black_box(&y), black_box(&folds))
                .unwrap();
            let query = fit.transform(black_box(&x)).unwrap();
            let elapsed = start.elapsed().as_nanos();
            let errors = black_box(&z)
                .column(0)
                .iter()
                .chain(black_box(&query).column(0).iter())
                .enumerate()
                .filter(|(i, p)| **p != y[i % n])
                .count();
            assert!(z.iter().chain(query.iter()).all(|p| p.is_finite()));
            if i > 0 {
                println!("{case},{i},{elapsed},{errors}");
            }
        }
    }
}
