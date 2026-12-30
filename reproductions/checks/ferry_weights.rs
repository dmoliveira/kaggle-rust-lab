//! Check the ferry article and penalty grid against the fitted Rust voting API.
//! The three zero-penalty cases are outside the estimator's contract.
use sklearn_rust::{Labels, Matrix, Result, ensemble::SoftVotingWeights};

fn main() -> Result<()> {
    let trips = [[0.10, 0.50], [0.50, 0.10], [0.90, 0.50], [0.50, 0.90]];
    let labels = Labels::from(vec![0, 0, 1, 1]);
    let mut largest = 0_f64;
    let mut checked = 0;
    let mut threshold = None;
    for hundredths in 1..=64 {
        let k = f64::from(hundredths);
        for (columns, share) in [
            (&[0, 1][..], 0.5),
            (&[0, 1, 0][..], (16. + 2. * k) / (32. + 3. * k)),
            (&[0, 1, 1][..], (16. + k) / (32. + 3. * k)),
        ] {
            let p = Matrix::from_shape_fn((4, columns.len()), |(i, j)| trips[i][columns[j]]);
            let q = Matrix::from_shape_fn((1, columns.len()), |(_, j)| [0.80, 0.10][columns[j]]);
            let fit = SoftVotingWeights::fit(&p, &labels, k / 100.)?;
            let late = fit.predict_proba(&q)?[0];
            let total: f64 = columns
                .iter()
                .zip(fit.weights())
                .filter(|(j, _)| **j == 0)
                .map(|(_, v)| *v)
                .sum();
            largest = largest
                .max((total - share).abs())
                .max((late - (0.10 + 0.70 * share)).abs());
            assert!(fit.kkt_residual() <= SoftVotingWeights::KKT_TOLERANCE);
            if hundredths == 8 && columns == [0, 1, 0] {
                // An exact half is a tie. Do not let rounding choose the policy.
                assert!((late - 0.5).abs() < 1e-12);
                threshold = Some(late);
            } else {
                assert_eq!(late >= 0.5, 0.10 + 0.70 * share >= 0.5);
            }
            checked += 1;
        }
    }
    assert_eq!(checked, 192);
    assert!(largest < 1e-11);
    println!(
        "{checked} positive-penalty cases. Max error {largest:.3e}. Tie {:.17}",
        threshold.unwrap()
    );
    Ok(())
}
