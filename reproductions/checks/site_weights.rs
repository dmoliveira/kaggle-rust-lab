//! Check all ten two-site splits under two weighting conventions.
//! Each tuple holds a site, the original error and the new error in kW.
use sklearn_rust::{Result, Vector, metrics::PairedRegressionBootstrap};
use std::cmp::Ordering;
type Reading = (usize, i32, i32);
const ROWS: [Reading; 6] = [
    (0, 3, 0),
    (0, 4, 0),
    (1, 0, 4),
    (2, 1, 1),
    (3, 2, 0),
    (4, 0, 2),
];

fn totals(rows: &[Reading], keep: impl Fn(usize) -> bool) -> [i32; 4] {
    let mut result = [0; 4];
    for &(site, a, b) in rows {
        if keep(site) {
            result[0] += 1;
            result[1] += a.abs() - b.abs();
            result[2] += a * a;
            result[3] += b * b;
        }
    }
    result
}

fn verify(by_site: bool) -> Result<()> {
    // For equal site weight, give every site two rows. The repeated readings
    // are weights on the original data and remain in their original groups.
    let mut rows = ROWS.to_vec();
    if by_site {
        rows.extend_from_slice(&ROWS[2..]);
    }
    let ids: Vec<_> = rows.iter().map(|r| r.0).collect();
    let y = Vector::zeros(rows.len());
    let a = Vector::from_iter(rows.iter().map(|r| f64::from(r.1)));
    let b = Vector::from_iter(rows.iter().map(|r| f64::from(r.2)));
    let plan = PairedRegressionBootstrap::new(&y, &a, &b, &ids)?;
    let [size, _, old, new] = totals(&rows, |_| true);
    let mut counts = [0; 3];
    for left in 0..5 {
        for right in left + 1..5 {
            let pair = [left, right];
            let split = plan.paired_partition(&pair)?;
            for (result, inside) in [(split.selected, true), (split.complement, false)] {
                let [n, absolute, u, v] = totals(&rows, |id| pair.contains(&id) == inside);
                assert_eq!(result.groups, if inside { 2 } else { 3 });
                assert_eq!(result.rows, n as usize);
                assert_eq!(result.squared_order, u.cmp(&v));
                let mean = |s: i32| f64::from(s) / f64::from(n);
                assert!((result.mae - mean(absolute)).abs() < 1e-13);
                assert!((result.mse - mean(u - v)).abs() < 1e-13);
                let dr = mean(u).sqrt() - mean(v).sqrt();
                assert!((result.rmse - dr).abs() < 1e-13);
            }
            let s = split.selected.squared_order;
            let t = split.complement.squared_order;
            counts[if [s, t].contains(&Ordering::Equal) {
                1
            } else if s != t {
                0
            } else {
                2
            }] += 1;
        }
    }
    if by_site {
        assert_eq!((size, old, new, counts), (10, 35, 42, [8, 2, 0]));
    } else {
        assert_eq!((size, old, new, counts), (6, 30, 21, [7, 2, 1]));
    }
    let label = if by_site { "Site" } else { "Reading" };
    let rmse = |s: i32| (f64::from(s) / f64::from(size)).sqrt();
    println!(
        "{label} weight. RMSE {:.3} to {:.3} kW. Reversals {}, ties {}, agreements {}.",
        rmse(old),
        rmse(new),
        counts[0],
        counts[1],
        counts[2]
    );
    Ok(())
}

fn main() -> Result<()> {
    verify(false)?;
    verify(true)
}
