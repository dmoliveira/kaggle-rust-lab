use sklearn_rust::{
    Vector, array,
    metrics::native::{
        RegressionMetric::{Mse, Rmse},
        RegressionStats,
    },
};

fn main() {
    // Deliberately nonnegative data with a zero target.
    let truth: Vector = array![0., 1., 99., 9999.];
    for (label, pred) in [
        ("A", array![1., 1., 99., 9999.]),
        ("B", array![0., 1., 99., 10049.]),
    ] {
        let raw = RegressionStats::from_vectors(&truth, &pred)
            .unwrap()
            .score(Rmse)
            .unwrap();
        let y = truth.mapv(f64::ln_1p);
        let p = pred.mapv(f64::ln_1p);
        let log = RegressionStats::from_vectors(&y, &p)
            .unwrap()
            .score(Rmse)
            .unwrap();
        let mut streaming = RegressionStats::default();
        for (y, p) in y.into_iter().zip(p) {
            streaming.partial_fit_one(y, p).unwrap();
        }
        assert!((streaming.score(Rmse).unwrap() - log).abs() < 1e-14);
        let exact = if label == "A" {
            2_f64.ln() / 2.
        } else {
            0.005_f64.ln_1p() / 2.
        };
        assert!((log - exact).abs() < 1e-14);
        println!("{label} RMSE={raw:.6} log1p_RMSE={log:.9}");
    }
    // Output 0 has errors 3*ln(2) and ln(2). Output 1 is exact.
    let y = array![[0., 0.], [0., 0.], [0., 0.]].mapv(f64::ln_1p);
    let p = array![[7., 0.], [1., 0.], [999., 999.]].mapv(f64::ln_1p);
    let weights = array![1., 3., 0.];
    let summary = RegressionStats::from_weighted(&y, &p, &weights).unwrap();
    let mut joined = RegressionStats::from_weighted(
        &y.slice_axis(sklearn_rust::Axis(0), (0..1).into())
            .to_owned(),
        &p.slice_axis(sklearn_rust::Axis(0), (0..1).into())
            .to_owned(),
        &array![1.],
    )
    .unwrap();
    joined
        .merge(
            &RegressionStats::from_weighted(
                &y.slice_axis(sklearn_rust::Axis(0), (1..).into()).to_owned(),
                &p.slice_axis(sklearn_rust::Axis(0), (1..).into()).to_owned(),
                &array![3., 0.],
            )
            .unwrap(),
        )
        .unwrap();
    let each = summary.raw_values(Rmse, true).unwrap();
    let average = summary.score(Rmse).unwrap();
    let after = summary.score(Mse).unwrap().sqrt();
    assert!((average - joined.score(Rmse).unwrap()).abs() < 1e-14);
    assert!((average - 3_f64.sqrt() * 2_f64.ln() / 2.).abs() < 1e-14);
    assert!((after - 1.5_f64.sqrt() * 2_f64.ln()).abs() < 1e-14);
    assert!((average - after).abs() > 0.2);
    println!(
        "outputs=({:.9},{:.9}) average_of_roots={average:.9} root_of_average={after:.9}",
        each[0], each[1]
    );
}
