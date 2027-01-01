//! Four invented calibration readings. Run with rustc --edition 2024.
//! Solve the two-column normal equations after eliminating the intercept.
const RAW: [[f64; 3]; 4] = [[8., 9., 2.], [9., 8., 2.], [11., 12., 8.], [12., 11., 8.]];

fn fit(rows: &[[f64; 3]], alpha: f64, factor: [f64; 2]) -> [f64; 3] {
    let avg = |j: usize| rows.iter().map(|r| r[j]).sum::<f64>() / rows.len() as f64;
    let (x, y, t) = (avg(0), avg(1), avg(2));
    let [p, q] = factor;
    let (mut a, mut b, mut c) = (alpha + p * p, p * q, alpha + q * q);
    let (mut h, mut k) = (0., 0.);
    for &[i, j, z] in rows {
        let (u, v) = (i - x, j - y);
        a += u * u;
        b += u * v;
        c += v * v;
        h += u * (z - t);
        k += v * (z - t);
    }
    let det = a * c - b * b;
    assert!(det > 0.);
    let (u, v) = ((c * h - b * k) / det, (a * k - b * h) / det);
    [u, v, t - u * x - v * y]
}

fn rmse([a, b, intercept]: [f64; 3], delta: f64) -> f64 {
    let loss: f64 = RAW
        .iter()
        .map(|[x, y, t]| (a * (x + delta) + b * (y + delta) + intercept - t).powi(2))
        .sum();
    (loss / RAW.len() as f64).sqrt()
}

fn main() {
    let ordinary = fit(&RAW, 2., [0., 0.]);
    let shared = fit(&RAW, 2., [2., 2.]);
    let opposite = fit(&RAW, 2., [2., -2.]);
    // With equal labels and two views at ±0.5, multiplying deviations
    // by sqrt(1+3) gives ±1. Doubling all rows also doubles alpha.
    let expanded: Vec<_> = RAW
        .into_iter()
        .flat_map(|[x, y, z]| [[x - 1., y - 1., z], [x + 1., y + 1., z]])
        .collect();
    let views = fit(&expanded, 4., [0., 0.]);
    for j in 0..3 {
        assert!((ordinary[j] - opposite[j]).abs() < 1e-12);
        assert!((shared[j] - views[j]).abs() < 1e-12);
    }
    assert!((ordinary[0] - 0.9).abs() < 1e-12);
    assert!((shared[0] - 9. / 14.).abs() < 1e-12);
    let tie = (2.0_f64 / 3.).sqrt();
    assert!((rmse(ordinary, tie) - rmse(shared, tie)).abs() < 1e-12);
    println!("same shift on both sensors | plain RMSE | shared penalty RMSE");
    for delta in [0., 0.5, 1., 1.5] {
        let (first, second) = (rmse(ordinary, delta), rmse(shared, delta));
        assert_eq!(first < second, delta < tie);
        println!("{delta:.1} | {first:.6} | {second:.6}");
    }
    println!("Equal RMSE at a shift of {tie:.6}");
}
