//! Acceptance tests for Scikit-learn in Rust #756. Copy to tests/sk_756.rs.
//! A fixed implementation should pass. Run with --features serde for the resume test.
//! These inputs are synthetic. All expected values follow from the formulas below.
use sklearn_rust::{
    Result, Vector, array,
    metrics::native::{
        RegressionMetric::{ExplainedVariance, Mae, Mse, R2, Rmse},
        RegressionStats, r2_score, root_mean_squared_error,
    },
};

fn close(x: f64, expected: f64) {
    assert!(
        (x - expected).abs() <= 2e-14 * expected.abs().max(1.),
        "expected {expected}, got {x}"
    );
}

fn reversed(scale: f64) -> (Vector, Vector) {
    let y = array![-scale, scale, -scale, scale];
    let p = -&y;
    (y, p)
}

fn check_reversed(summary: &RegressionStats, scale: f64) -> Result<()> {
    // Residuals are 2y, so both error energies are four times target scatter.
    close(summary.score(Rmse)? / scale, 2.);
    close(summary.score(Mae)? / scale, 2.);
    for metric in [R2, ExplainedVariance] {
        close(summary.score(metric)?, -3.);
        close(summary.raw_values(metric, false)?[0], -3.);
    }
    Ok(())
}

#[test]
fn control_normal_scales_and_direct_batch_rmse() -> Result<()> {
    for k in [0, -100, -500, -540, -600, -900] {
        let s = 2_f64.powi(k);
        let (y, p) = reversed(s);
        close(root_mean_squared_error(&y, &p)? / s, 2.);
        if k >= -500 {
            check_reversed(&RegressionStats::from_vectors(&y, &p)?, s)?;
        }
    }
    Ok(())
}

#[test]
fn control_constant_and_one_row_conventions() -> Result<()> {
    let one = array![1.];
    assert!(
        RegressionStats::from_vectors(&one, &one)?
            .score(R2)?
            .is_nan()
    );
    let y = array![1., 1.];
    let stats = RegressionStats::from_vectors(&y, &y)?;
    for m in [R2, ExplainedVariance] {
        close(stats.score(m)?, 1.);
        assert!(stats.raw_values(m, false)?[0].is_nan());
    }
    Ok(())
}

#[test]
fn streaming_rmse_and_scatter_keep_small_units() -> Result<()> {
    for k in [-536, -537, -538, -539, -540, -600, -900] {
        let s = 2_f64.powi(k);
        let (y, p) = reversed(s);
        check_reversed(&RegressionStats::from_vectors(&y, &p)?, s)?;
    }
    Ok(())
}

#[test]
fn public_r2_wrapper_preserves_nonconstant_targets() -> Result<()> {
    for k in [-540, -600, -900] {
        let (y, p) = reversed(2_f64.powi(k));
        close(r2_score(&y, &p)?, -3.);
    }
    Ok(())
}

#[test]
fn merging_different_shards_in_both_orders() -> Result<()> {
    let s = 2_f64.powi(-600);
    let (y, p) = reversed(s);
    for boundary in 1..4 {
        let mut a = RegressionStats::default();
        let mut b = RegressionStats::default();
        for i in 0..4 {
            let part = if i < boundary { &mut a } else { &mut b };
            part.partial_fit_one(y[i], p[i])?;
        }
        let mut left = a.clone();
        left.merge(&b)?;
        b.merge(&a)?;
        for state in [&left, &b] {
            assert_eq!(state.count(), 4);
            check_reversed(state, s)?;
        }
    }
    Ok(())
}

#[test]
fn asymmetric_weights_ignore_a_zero_weight_outlier() -> Result<()> {
    let s = 2_f64.powi(-600);
    let y = array![[-s], [s], [1.0], [s]];
    let p = -&y;
    let stats = RegressionStats::from_weighted(&y, &p, &array![1., 2., 0., 1.])?;
    // Normalized target mean 1/2, variance 3/4, MSE 4. Residual variance is 3.
    close(stats.score(R2)?, 1. - 4. / 0.75);
    close(stats.score(ExplainedVariance)?, -3.);
    close(stats.score(Rmse)? / s, 2.);
    Ok(())
}

#[test]
fn output_weights_use_relative_target_scatter() -> Result<()> {
    let s = 2_f64.powi(-600);
    let y = array![[-s, -2. * s], [s, 2. * s]];
    let p = array![[s, -2. * s], [-s, 2. * s]];
    let stats = RegressionStats::from_batch(&y, &p)?;
    for m in [R2, ExplainedVariance] {
        // Raw scores [-3, 1], true target variance ratio 1:4.
        close(stats.variance_weighted(m, true)?, 0.2);
        close(stats.variance_weighted(m, false)?, 0.2);
        close(stats.score(m)?, -1.);
    }
    Ok(())
}

#[test]
fn only_the_residuals_are_tiny() -> Result<()> {
    let s = 2_f64.powi(-600);
    let y = array![0., 1., 0., -1.];
    let p = array![s, 1., -s, -1.];
    let stats = RegressionStats::from_vectors(&y, &p)?;
    close(stats.score(Rmse)? / s, 0.5_f64.sqrt());
    close(stats.score(Mae)? / s, 0.5);
    Ok(())
}

#[test]
fn genuinely_constant_but_imperfect() -> Result<()> {
    let s = 2_f64.powi(-600);
    let (p, _) = reversed(s);
    let stats = RegressionStats::from_vectors(&Vector::zeros(4), &p)?;
    for m in [R2, ExplainedVariance] {
        close(stats.score(m)?, 0.);
        assert_eq!(stats.raw_values(m, false)?[0], f64::NEG_INFINITY);
    }
    Ok(())
}

#[test]
fn even_mse_can_be_representable_after_normalizing_weights() -> Result<()> {
    let s = 2_f64.powi(-400);
    let y = array![[-s], [s], [-s], [s]];
    let p = -&y;
    // w * (2s)^2 underflows, but (2s)^2 = 2^-798 is a normal f64.
    for w in [1., 2_f64.powi(-300)] {
        let stats = RegressionStats::from_weighted(&y, &p, &Vector::from_elem(4, w))?;
        close(stats.score(Mse)? / (s * s), 4.);
        check_reversed(&stats, s)?;
    }
    Ok(())
}

#[cfg(feature = "serde")]
#[test]
fn resume_after_a_rejected_row() -> Result<()> {
    let s = 2_f64.powi(-600);
    let (y, p) = reversed(s);
    let mut stats = RegressionStats::default();
    for i in 0..2 {
        stats.partial_fit_one(y[i], p[i])?;
    }
    let bytes = serde_json::to_vec(&stats).unwrap();
    assert!(stats.partial_fit_one(f64::NAN, 0.).is_err());
    assert_eq!(bytes, serde_json::to_vec(&stats).unwrap());
    let mut restored: RegressionStats = serde_json::from_slice(&bytes).unwrap();
    for i in 2..4 {
        restored.partial_fit_one(y[i], p[i])?;
    }
    check_reversed(&restored, s)
}
