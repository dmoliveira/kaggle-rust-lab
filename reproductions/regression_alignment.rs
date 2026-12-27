use tabrivet::{Metrics, WeightedScores};
fn main() {
    for factor in [3., -1., 0.] {
        let mut scorer = WeightedScores::regression();
        let (mut weight, mut ysum, mut psum, mut yy, mut pp, mut yp) = (0., 0., 0., 0., 0., 0.);
        // A balanced, nonconstant signal with unequal weights and one ignored row.
        for (y, w) in [(-1., 2.), (0., 5.), (1., 1.), (1., 1.), (42., 0.)] {
            let p = if w == 0. { 99. } else { factor * y };
            scorer.push(y, p, w).unwrap();
            weight += w;
            ysum += w * y;
            psum += w * p;
            yy += w * y * y;
            pp += w * p * p;
            yp += w * y * p;
        }
        let d = (yy - ysum * ysum / weight) * (pp - psum * psum / weight);
        let corr = (d > 0.).then(|| (yp - ysum * psum / weight) / d.sqrt());
        let report = scorer.finish().unwrap();
        let Metrics::Regression {
            rows,
            rmse,
            mae,
            r2,
        } = report.metrics
        else {
            unreachable!()
        };
        assert_eq!((rows, report.positive_rows, report.zero_rows), (5, 4, 1));
        println!(
            "scale={factor}  RMSE={rmse:.6}  MAE={mae:.6}  R2={:.6}  independent r={corr:?}",
            r2.unwrap()
        );
    }
}
