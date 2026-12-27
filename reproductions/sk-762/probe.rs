//! Time summary construction and one solve. All input generation is outside the timer.
use sklearn_rust::{Matrix, Vector, linear_model::RidgeStats};
use std::{hint::black_box, time::Instant};

fn main() {
    let n = 16_384;
    let y = Vector::from_shape_fn(n, |i| (i % 2) as f64);
    for (name, p, origin) in [
        ("narrow", 1, 0.0),
        ("ordinary", 16, 0.0),
        ("translated", 16, (1_u64 << 52) as f64),
    ] {
        let x = Matrix::from_shape_fn((n, p), |(i, j)| {
            if j == 0 {
                origin + y[i]
            } else {
                // Orthogonal to the signal and to all other nuisance columns.
                if ((i & (j << 1)).count_ones() & 1) == 0 {
                    1.
                } else {
                    -1.
                }
            }
        });
        for trial in 0..=16 {
            let start = Instant::now();
            let s = RidgeStats::from_batch(black_box(&x), black_box(&y)).unwrap();
            let fit = black_box(s.solve(n as f64 / 4.).unwrap());
            let nanos = start.elapsed().as_nanos();
            assert!(fit.coef.iter().skip(1).all(|v| v.abs() < 1e-12));
            if trial > 0 {
                println!("{name},{trial},{nanos},{:.17}", fit.coef[0]);
            }
        }
    }
}
