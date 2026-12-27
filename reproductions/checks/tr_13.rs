//! Reference checks for TabRivet #13. Copy to tests/tr_13.rs.
//! WeightedScores checks the existing input and report contracts. The separate
//! two-pass reference is for tiny fixtures only, independent of a streaming implementation.
use tabrivet::{Metrics, WeightedReport, WeightedScores};

type Row = (f64, f64, f64);

fn reference(rows: &[Row]) -> Option<f64> {
    // Called after the library accepts the rows. Subtract an origin before the
    // weighted mean, then scale each axis before squaring its centered values.
    let (x0, y0, _) = *rows.iter().find(|r| r.2 > 0.)?;
    let active = || rows.iter().copied().filter(|r| r.2 > 0.);
    let sx = active().map(|(x, _, _)| (x - x0).abs()).fold(0., f64::max);
    let sy = active().map(|(_, y, _)| (y - y0).abs()).fold(0., f64::max);
    if sx == 0. || sy == 0. {
        return None;
    }
    let scaled = || active().map(|(x, y, w)| ((x - x0) / sx, (y - y0) / sy, w));
    let mass = active().map(|r| r.2).sum::<f64>();
    let mx = scaled().map(|(x, _, w)| x * w).sum::<f64>() / mass;
    let my = scaled().map(|(_, y, w)| y * w).sum::<f64>() / mass;
    let (mut xx, mut yy, mut xy) = (0., 0., 0.);
    for (x, y, w) in scaled() {
        xx += w * (x - mx) * (x - mx);
        yy += w * (y - my) * (y - my);
        xy += w * (x - mx) * (y - my);
    }
    Some(xy / (xx.sqrt() * yy.sqrt()))
}

fn evaluate(rows: &[Row], expected: Option<f64>) -> WeightedReport {
    let mut scores = WeightedScores::regression();
    for &(y, p, w) in rows {
        scores.push(y, p, w).unwrap();
    }
    let report = scores.finish().unwrap();
    // A future API adapter can also compare the streaming result here.
    let actual = reference(rows);
    match (actual, expected) {
        (Some(a), Some(b)) => assert!((a - b).abs() < 2e-14, "{a} vs {b}"),
        _ => assert_eq!(actual, expected),
    }
    report
}

#[test]
fn same_errors_opposite_direction() {
    let rows = |factor: f64| {
        [
            (-1., -factor, 2.),
            (0., 0., 5.),
            (1., factor, 1.),
            (1., factor, 1.),
            (42., 99., 0.),
        ]
    };
    let a = evaluate(&rows(3.), Some(1.));
    let b = evaluate(&rows(-1.), Some(-1.));
    assert_eq!(a, b);
    assert_eq!((a.positive_rows, a.zero_rows, a.weight_sum), (4, 1, 9.));
    let Metrics::Regression {
        rows,
        rmse,
        mae,
        r2,
    } = a.metrics
    else {
        unreachable!()
    };
    assert_eq!(rows, 5);
    assert!((rmse - 4. / 3.).abs() < 1e-14 && (mae - 8. / 9.).abs() < 1e-14);
    assert!((r2.unwrap() + 3.).abs() < 1e-14);
}

#[test]
fn weights_splitting_and_reordering() {
    // Centered sums xx=10/3, yy=4/3, xy=2/3. The unweighted correlation is zero.
    let r = 1. / 10_f64.sqrt();
    for k in [-17, 0, 17] {
        let w = 2_f64.powi(k);
        let mut rows = [(-1., 1., w), (0., 0., 2. * w), (1., 1., 3. * w)];
        for _ in 0..3 {
            evaluate(&rows, Some(r));
            rows.rotate_left(1);
            let mut other = rows;
            other.reverse();
            evaluate(&other, Some(r));
        }
        evaluate(
            &[
                (-1., 1., w),
                (0., 0., 2. * w),
                (1., 1., 2. * w),
                (1., 1., w),
            ],
            Some(r),
        );
    }
}

#[test]
fn large_offset_and_small_units() {
    for (offset, scale) in [(2_f64.powi(48), 1.), (0., 2_f64.powi(-600)), (0., 1.)] {
        let row = |j: f64| (offset + scale * j, offset - 2. * scale * j, 1.);
        let a = evaluate(&[row(-1.), row(0.), row(1.)], Some(-1.));
        let Metrics::Regression { rmse, mae, r2, .. } = a.metrics else {
            unreachable!()
        };
        assert!((rmse / scale - 6_f64.sqrt()).abs() < 1e-14);
        assert!((mae / scale - 2.).abs() < 1e-14);
        assert!((r2.unwrap() + 8.).abs() < 1e-13);
    }
}

#[test]
fn undefined_correlation_is_separate_from_invalid_inputs() {
    evaluate(&[(1., 2., 1.), (1., 4., 1.)], None);
    evaluate(&[(1., 2., 1.), (4., 2., 1.)], None);
    evaluate(&[(1., 2., 1.), (4., 5., 0.)], None);
    let mut s = WeightedScores::regression();
    assert!(s.push(1., 1., -1.).is_err());
    assert!(s.push(1., 1., 1e-7).is_err());
    assert!(s.push(1., f64::NAN, 0.).is_err());
    s.push(0., 0., 0.).unwrap();
    assert!(s.finish().is_err());
}

#[test]
fn pooled_correlation_can_reverse_two_perfect_folds() {
    let a = [(0., 10., 1.), (1., 11., 1.)];
    let b = [(10., 0., 1.), (11., 1., 1.)];
    evaluate(&a, Some(1.));
    evaluate(&b, Some(1.));
    // Cross-product -99. Both centered sums of squares are 101.
    evaluate(&[a, b].concat(), Some(-99. / 101.));
}

#[test]
fn a_fold_can_be_constant_while_the_pool_varies() {
    let a = [(0., 0., 1.), (0., 0., 1.)];
    let b = [(1., 1., 1.), (2., 2., 1.)];
    evaluate(&a, None);
    evaluate(&b, Some(1.));
    evaluate(&[a, b].concat(), Some(1.));
}
