//! Two exact, invented resampling problems. No random draws or fitted predictors.
//! Run with python3 scripts/verify_extensions.py --example rechecks
use sklearn_rust::{
    Vector,
    metrics::{CrossedPairedRegressionBootstrap, PairedStratifiedRateBootstrap},
};
type Test = Result<(), Box<dyn std::error::Error>>;
fn approx(a: f64, b: f64) {
    assert!((a - b).abs() < 2e-13, "{a} != {b}");
}
fn counts<const N: usize>(mut rank: usize) -> [usize; N] {
    let mut c = [0; N];
    for _ in 0..N {
        c[rank % N] += 1;
        rank /= N;
    }
    c
}

fn machines() -> Test {
    // The columns hold accepted and inspected counts for systems A and B.
    // Empty machines remain in the set we draw from in each factory.
    let groups = [
        [1, 1, 0, 1],
        [0, 9, 3, 9],
        [0, 0, 0, 0],
        [1, 2, 1, 2],
        [0, 0, 0, 0],
    ];
    let factory = [900, 900, 900, 42, 42];
    let plan = PairedStratifiedRateBootstrap::new(&groups, &factory)?;
    approx(plan.observed(), -1. / 6.);
    assert_eq!(plan.stratum_count(), 2);
    assert!(plan.difference(&[0, 0, 1, 3, 1]).is_err());
    assert!(plan.difference(&[0, 0, 3, 0, 2])?.is_none());
    let mut draws = Vec::new();
    let mut indices = Vec::new();
    let mut reference = Vec::new();
    for i in 0..27 {
        for j in 0..4 {
            let [a, b, c] = counts::<3>(i);
            let [d, e] = counts::<2>(j);
            let selection = [a, b, c, d, e];
            let ids = [i % 3, i / 3 % 3, i / 9, 3 + j % 2, 3 + j / 2];
            let mut total = [0; 4];
            for k in ids {
                for (dst, src) in total.iter_mut().zip(groups[k]) {
                    *dst += src;
                }
            }
            let [a, n, b, m] = total;
            let result = plan.difference(&selection)?;
            if n == 0 || m == 0 {
                assert!(result.is_none());
            } else {
                let v = (a * m) as f64 / (n * m) as f64 - (b * n) as f64 / (n * m) as f64;
                approx(v, result.unwrap());
                reference.push(v);
            }
            draws.push(selection);
            indices.push(ids);
        }
    }
    let summary = plan.resample(&draws)?;
    assert_eq!(summary, plan.resample_indices(&indices)?);
    assert_eq!(
        (summary.attempted, summary.valid, summary.undefined),
        (108, 107, 1)
    );
    assert_eq!((summary.wins, summary.ties, summary.losses), (28, 3, 76));
    reference.sort_by(f64::total_cmp);
    for (i, v) in reference.iter().enumerate() {
        approx(summary.quantile(i as f64 / 106.)?.unwrap(), *v);
    }
    // Unequal denominators and an empty exposure on only one side.
    let unequal = PairedStratifiedRateBootstrap::new(&[[1, 2, 0, 0], [1, 4, 2, 3]], &[7, 7])?;
    approx(unequal.observed(), -1. / 3.);
    assert_eq!(unequal.difference(&[2, 0])?, None);
    approx(unequal.difference(&[0, 2])?.unwrap(), -5. / 12.);
    println!("Two factories, 108 draws. A ahead in 28, tied in 3, behind in 76. One undefined.");
    Ok(())
}

fn chargers() -> Test {
    // The nine sessions in the two-groups note, including two duplicated cells.
    let depot = [0, 0, 0, 1, 1, 1, 2, 2, 2];
    let family = [0, 0, 1, 0, 1, 2, 1, 2, 2];
    let error = [5, 5, 4, 1, 1, 3, 1, 1, 1];
    let y = Vector::from_elem(9, 30.);
    let base = Vector::from_iter(error.map(|x| 30. + x as f64));
    let trial = Vector::from_elem(9, 32.);
    let fit = CrossedPairedRegressionBootstrap::new(&y, &base, &trial, &depot, &family)?;
    assert_eq!(fit.observed_intersections(), 7);
    assert_eq!(fit.left_groups(), [0, 1, 2]);
    assert_eq!(fit.right_groups(), [0, 1, 2]);
    assert!(fit.difference(&[0, 2, 0], &[1, 1, 1]).is_err());
    let observed = fit.observed();
    approx(observed.mae, 4. / 9.);
    approx(observed.rmse, (80_f64 / 9.).sqrt() - 2.);
    let mut signs = [[0; 3]; 3];
    let mut empty = 0;
    for i in 0..27 {
        for j in 0..27 {
            let actual = fit.difference(&counts::<3>(i), &counts::<3>(j))?;
            // Independent reference: enumerate session copies in the selected grid.
            let mut n = 0_i32;
            let mut sum = 0;
            let mut squares = 0;
            for site in [i % 3, i / 3 % 3, i / 9] {
                for kind in [j % 3, j / 3 % 3, j / 9] {
                    for k in 0..error.len() {
                        if depot[k] == site && family[k] == kind {
                            n += 1;
                            sum += error[k];
                            squares += error[k] * error[k];
                        }
                    }
                }
            }
            if n == 0 {
                assert!(actual.is_none());
                empty += 1;
                continue;
            }
            let v = actual.unwrap();
            let side = |k: i32| (k.signum() + 1) as usize;
            signs[side(sum - 2 * n)][side(squares - 4 * n)] += 1;
            approx(v.mae, f64::from(sum) / f64::from(n) - 2.);
            approx(v.rmse, (f64::from(squares) / f64::from(n)).sqrt() - 2.);
        }
    }
    assert_eq!(empty, 2);
    assert_eq!(signs, [[217, 9, 63], [0, 0, 15], [0, 0, 423]]);
    println!("Two independently sampled axes, 729 draws. Two empty. MAE by RMSE signs {signs:?}");
    Ok(())
}
fn main() -> Test {
    machines()?;
    chargers()
}
