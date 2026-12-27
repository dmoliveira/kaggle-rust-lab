//! Copy this file to tests/tr_20.rs and grouped.rs to tests/tr_20/grouped.rs.
#[path = "tr_20/grouped.rs"]
mod grouped;
use grouped::{Diagnostic, GroupedRegression};
use std::collections::BTreeSet;
use tabrivet::{Metrics, WeightedScores};

type Row = (u64, f64, f64, f64);

fn close(got: f64, want: f64) {
    assert!(
        got.is_finite() && want.is_finite() && (got - want).abs() <= 3e-12 * want.abs().max(1.),
        "{got:.17e} != {want:.17e}"
    );
}

// Independent offline reference for small bounded examples. The extreme cases
// below use analytical answers so the reference need never square a huge error.
fn two_pass(rows: &[Row]) -> (usize, usize, f64, f64) {
    let keys: BTreeSet<_> = rows.iter().map(|r| r.0).collect();
    let mut count = 0;
    let (mut mass, mut squared, mut residual) = (0., 0., 0.);
    for &k in &keys {
        let group = || rows.iter().filter(|r| r.0 == k && r.3 > 0.);
        let w: f64 = group().map(|r| r.3).sum();
        if w == 0. {
            continue;
        }
        count += 1;
        let avg = group().map(|r| r.3 * (r.2 - r.1)).sum::<f64>() / w;
        mass += w;
        squared += w * avg * avg;
        residual += group()
            .map(|r| r.3 * (r.2 - r.1 - avg).powi(2))
            .sum::<f64>();
    }
    (
        count,
        keys.len() - count,
        (squared / mass).sqrt(),
        (residual / mass).sqrt(),
    )
}

fn run(rows: &[Row]) -> Diagnostic {
    let mut grouped = GroupedRegression::default();
    let mut ordinary = WeightedScores::regression();
    for &(key, y, p, w) in rows {
        grouped.push(key, y, p, w).unwrap();
        ordinary.push(y, p, w).unwrap();
    }
    let report = grouped.finish().unwrap();
    assert_eq!(report.scores, ordinary.finish().unwrap());
    let Metrics::Regression { rmse, .. } = report.scores.metrics else {
        unreachable!()
    };
    if rmse == 0. {
        assert_eq!(report.bias_rms.hypot(report.within_rms), 0.);
    } else {
        close(report.bias_rms.hypot(report.within_rms) / rmse, 1.);
    }
    report
}

fn compare(rows: &[Row]) -> Diagnostic {
    let r = run(rows);
    let (active, zero, bias, within) = two_pass(rows);
    assert_eq!((r.active_groups, r.zero_mass_groups), (active, zero));
    close(r.bias_rms, bias);
    close(r.within_rms, within);
    r
}

#[test]
fn three_reports_from_the_issue() {
    let y = [4., 8., 40., 80., 9.];
    let w = [1., 1., 3., 3., 0.];
    for (p, bias, spread) in [
        ([6., 10., 38., 78., 999.], 2., 0.),
        ([6., 6., 42., 78., 999.], 0., 2.),
        ([6., 10., 42., 78., 999.], 1., 3_f64.sqrt()),
    ] {
        let rows: Vec<Row> = (0..5).map(|i| ((i / 2) as u64, y[i], p[i], w[i])).collect();
        let r = compare(&rows);
        assert_eq!((r.scores.positive_rows, r.scores.zero_rows), (4, 1));
        assert_eq!((r.active_groups, r.zero_mass_groups), (2, 1));
        close(r.bias_rms, bias);
        close(r.within_rms, spread);
    }
}

#[test]
fn exhaustive_small_streams() {
    let mut checked = 0;
    for ids in 0..16 {
        for errors in 0..16 {
            for weights in 1..81 {
                let mut rows: [Row; 4] = std::array::from_fn(|i| {
                    let y = [1., 5., -3., 9.][i];
                    let e = if errors & (1 << i) == 0 { -2. } else { 3. };
                    let w = [0., 1., 3.][(weights / 3_usize.pow(i as u32)) % 3];
                    (((ids >> i) & 1) as u64, y, y + e, w)
                });
                let first = compare(&rows);
                rows.reverse();
                let last = compare(&rows);
                close(first.bias_rms, last.bias_rms);
                close(first.within_rms, last.within_rms);
                checked += 2;
            }
        }
    }
    assert_eq!(checked, 40960);
}

#[test]
fn group_count_uses_contributing_keys() {
    let a = compare(&[(7, 1., 2., 1.), (7, 1., 0., 1.)]);
    close(a.bias_rms, 0.);
    close(a.within_rms, 1.);
    let b = compare(&[(7, 1., 2., 1.), (9, 1., 0., 1.), (12, 5., -1., 0.)]);
    close(b.bias_rms, 1.);
    close(b.within_rms, 0.);
    let c = compare(&[
        (12, 1., 1., 0.),
        (12, 1., 1., 1.),
        (7, 5., 6., 0.),
        (7, 2., 4., 0.),
    ]);
    assert_eq!((c.active_groups, c.zero_mass_groups), (1, 1));
    assert!(GroupedRegression::default().finish().is_err());
    let mut s = GroupedRegression::default();
    s.push(4, 1., 2., 0.).unwrap();
    assert!(s.finish().is_err());
}

#[test]
fn repeated_keys_cross_arbitrary_batches() {
    let rows = [
        (7, 0., 2., 1.),
        (5, 1., 3., 2.),
        (7, 0., -2., 1.),
        (5, 1., 1., 4.),
        (7, 1., 5., 0.),
    ];
    let baseline = compare(&rows);
    for size in 1..=rows.len() {
        let mut group = GroupedRegression::default();
        for batch in rows.chunks(size) {
            for &(k, y, p, w) in batch {
                group.push(k, y, p, w).unwrap();
            }
        }
        assert_eq!(baseline, group.finish().unwrap());
    }
    // Check all 24 orders of the four positive rows, including interleaving.
    for i in 0..4 {
        for j in 0..4 {
            for k in 0..4 {
                if i == j || j == k || i == k {
                    continue;
                }
                let order = [i, j, k, 6 - i - j - k, 4];
                let c = compare(&order.map(|q| rows[q]));
                close(c.bias_rms, baseline.bias_rms);
                close(c.within_rms, baseline.within_rms);
            }
        }
    }
}

#[test]
fn finite_error_scale_sweep() {
    for k in [-740, -620, -500, 0, 500, 620, 740] {
        let scale = 2_f64.powi(k);
        let r = run(&[
            (0, 0., 2. * scale, 1.),
            (0, 0., 2. * scale, 1.),
            (1, 0., 2. * scale, 3.),
            (1, 0., -2. * scale, 3.),
        ]);
        close(r.bias_rms / scale, 1.);
        close(r.within_rms / scale, 3_f64.sqrt());
    }
}

#[test]
fn preserve_spread_under_a_large_residual_offset() {
    let b = (1_u64 << 52) as f64;
    let rows = [
        (0, 0., b, 1.),
        (1, 0., -b, 3.),
        (0, 0., b + 1., 1.),
        (1, 0., -b - 1., 3.),
    ];
    let result = run(&rows);
    close(result.within_rms, 0.5);
    close(result.bias_rms / b, 1.);
}

#[test]
fn weight_scale_and_concentration() {
    for scale in [1e-6, 0.25, 1., 1e4, 1e6] {
        let r = compare(&[
            (9, 0., -2., scale),
            (9, 0., 2., scale),
            (7, 0., 2., scale),
            (7, 0., 2., scale),
        ]);
        close(r.bias_rms, 2_f64.sqrt());
        close(r.within_rms, 2_f64.sqrt());
    }
    let mut rows = [(1, 0., 0., 1e6), (1, 0., 2., 1e-6)];
    for _ in 0..2 {
        let r = run(&rows);
        close(r.bias_rms * (1e6 + 1e-6) / 2e-6, 1.);
        close(r.within_rms * (1e6 + 1e-6) / 2., 1.);
        rows.reverse();
    }
}

#[test]
fn rejected_rows_are_atomic() {
    let mut s = GroupedRegression::default();
    s.push(9, 3., 4., 1.).unwrap();
    for (a, p, w) in [
        (f64::NAN, 1., 0.),
        (0., f64::INFINITY, 0.),
        (0., 1., -1.),
        (0., 1., 1e-7),
        (0., 1., 1.1e6),
        (0., 1., f64::NAN),
        (f64::MAX, -f64::MAX, 1.),
        (0., f64::MAX, 2.),
    ] {
        assert!(s.push(11, a, p, w).is_err());
    }
    s.push(9, 4., 6., 3.).unwrap();
    assert_eq!(
        s.finish().unwrap(),
        run(&[(9, 3., 4., 1.), (9, 4., 6., 3.)])
    );
}

#[test]
fn extreme_opposite_errors_reject_without_losing_first_row() {
    let mut s = GroupedRegression::default();
    s.push(8, 0., 1e308, 0.25).unwrap();
    assert!(s.push(8, 0., -1e308, 0.25).is_err());
    s.push(8, 0., 1e308, 0.25).unwrap();
    assert_eq!(
        s.finish().unwrap(),
        run(&[(8, 0., 1e308, 0.25), (8, 0., 1e308, 0.25)])
    );
}
