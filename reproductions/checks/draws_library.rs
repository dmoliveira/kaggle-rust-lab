//! Compare whole-service sampling with explicit stop duplication.
//! Run as an example in scikit-learn-in-rust at c15c7261, with default features off.
use sklearn_rust::{
    Result, Vector,
    metrics::{PairedRegressionBootstrap, r2_score},
};

const SERVICE: [usize; 4] = [3, 8, 11, 3];

fn close(actual: f64, expected: f64) {
    let tolerance = 2e-12 * expected.abs().max(1.);
    assert!(
        (actual - expected).abs() <= tolerance,
        "{actual} vs {expected}"
    );
}

fn draws() -> Vec<[usize; 3]> {
    (0..27)
        .map(|n| {
            let mut counts = [0; 3];
            for service in [n / 9, n / 3 % 3, n % 3] {
                counts[service] += 1;
            }
            counts
        })
        .collect()
}

fn main() -> Result<()> {
    let draws = draws();
    let mut undefined = 0;
    let mut checked = 0;
    // Interleave the two readings for A and use non-contiguous service IDs.
    for late in 10..=150 {
        let stops = [0, 10, late, 2];
        let y = Vector::from_iter(stops.map(f64::from));
        for error in 0..=3 {
            let minutes = f64::from(error);
            let old = &y + minutes;
            let plan = PairedRegressionBootstrap::new(&y, &old, &y, &SERVICE)?;
            assert_eq!(plan.groups(), &[3, 8, 11]);
            close(plan.observed_mse()?, minutes.powi(2));
            let changes = plan.resample(&draws)?;
            let mse = plan.resample_mse(&draws)?;
            assert_eq!(changes.defined, draws.len());
            assert_eq!(mse.len(), draws.len());

            for (i, counts) in draws.iter().enumerate() {
                close(changes.draws()[i].mae, minutes);
                close(changes.draws()[i].rmse, minutes);
                close(mse[i], minutes.powi(2));
                close(plan.difference_mse(counts)?, mse[i]);
                let mut values = Vec::new();
                for (service, copies) in plan.groups().iter().zip(counts) {
                    for _ in 0..*copies {
                        for (row, id) in SERVICE.iter().enumerate() {
                            if id == service {
                                values.push(stops[row]);
                            }
                        }
                    }
                }
                let n = values.len() as i32;
                let spread = n * values.iter().map(|x| x * x).sum::<i32>()
                    - values.iter().sum::<i32>().pow(2);
                assert_eq!(n, 3 + counts[0] as i32);
                checked += 1;
                // Skip the ordinary scorer's fallback on constant targets.
                if spread == 0 {
                    undefined += 1;
                    assert!(counts[0] == 0 && (late == 10 || counts.contains(&3)));
                    continue;
                }
                let target = Vector::from_iter(values.into_iter().map(f64::from));
                let gain = r2_score(&target, &target)? - r2_score(&target, &(&target + minutes))?;
                close(gain, mse[i] * f64::from(n * n) / f64::from(spread));
            }
        }
    }
    assert_eq!((checked, undefined), (15228, 1152));
    println!(
        "{checked} draws, {} R² gains, {undefined} undefined",
        checked - undefined
    );

    // Give each stop a different error. A shuffle of the draw stream now matters.
    let y = Vector::from_vec(vec![0., 10., 102., 2.]);
    let older = &y + &Vector::from_vec(vec![0., 3., 2., 4.]);
    let newer = &y + &Vector::from_vec(vec![1., 1., 3., 2.]);
    let mut variants = 0;
    for (old, new, sign) in [(&older, &newer, 1.), (&newer, &older, -1.)] {
        for (offset, scale) in [(0., 1.), (2f64.powi(48), -2.), (-16., 0.125)] {
            let adjust = |x: &Vector| x * scale + offset;
            let plan =
                PairedRegressionBootstrap::new(&adjust(&y), &adjust(old), &adjust(new), &SERVICE)?;
            let expected = |[a, b, c]: [usize; 3]| {
                // A gains -1 + 12, B gains 8, C loses 5 squared minutes.
                let units = 11. * a as f64 + 8. * b as f64 - 5. * c as f64;
                sign * scale * scale * units / (2 * a + b + c) as f64
            };
            close(plan.observed_mse()?, expected([1; 3]));
            for (i, key) in plan.groups().iter().enumerate() {
                let mut counts = [1; 3];
                counts[i] = 0;
                close(plan.leave_one_out_mse(*key)?, expected(counts));
            }
            let mse = plan.resample_mse(&draws)?;
            for (j, &counts) in draws.iter().enumerate() {
                close(mse[j], expected(counts));
                close(mse[j], plan.difference_mse(&counts)?);
                variants += 1;
            }
            assert!(plan.difference_mse(&[1, 0, 1]).is_err());
            assert!(plan.difference_mse(&[1, 2]).is_err());
        }
    }
    println!("{variants} varied error checks, including swaps, shifts and rescaling");
    Ok(())
}
