use sklearn_rust::{
    Matrix, Vector,
    metrics::native::{
        RegressionMetric::{ExplainedVariance, R2, Rmse},
        RegressionStats, r2_score, root_mean_squared_error,
    },
};

fn main() {
    for exponent in [0, -500, -540, -600] {
        let s = 2.0_f64.powi(exponent);
        let y = Vector::from_vec(vec![-s, s, -s, s]);
        let p = -&y;
        let truth = Matrix::from_shape_vec((4, 1), y.to_vec()).unwrap();
        let pred = Matrix::from_shape_vec((4, 1), p.to_vec()).unwrap();
        let batch = RegressionStats::from_vectors(&y, &p).unwrap();
        let weighted = RegressionStats::from_weighted(&truth, &pred, &Vector::ones(4)).unwrap();
        let mut merged = RegressionStats::default();
        for (&v, &w) in y.iter().zip(&p) {
            let mut row = RegressionStats::default();
            row.partial_fit_one(v, w).unwrap();
            merged.merge(&row).unwrap();
        }
        let reference = root_mean_squared_error(&y, &p).unwrap();
        let rmse = batch.score(Rmse).unwrap();
        let r2 = batch.score(R2).unwrap();
        let ev = batch.score(ExplainedVariance).unwrap();
        assert_eq!(reference, 2. * s);
        assert_eq!(r2_score(&y, &p).unwrap(), r2);
        for v in [&weighted, &merged] {
            assert_eq!(v.score(Rmse).unwrap(), rmse);
            assert_eq!(v.score(R2).unwrap(), r2);
            assert_eq!(v.score(ExplainedVariance).unwrap(), ev);
        }
        let raw = batch.raw_values(R2, false).unwrap()[0];
        println!(
            "2^{exponent}  reference/s={}  stream/s={}  R2={:.6}  EV={:.6}  raw_R2={:.6}",
            reference / s,
            rmse / s,
            r2,
            ev,
            raw
        );
    }
}
