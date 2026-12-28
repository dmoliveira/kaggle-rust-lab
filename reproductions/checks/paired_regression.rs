//! Exact four-item reference for two paired regression errors. No dependencies.
#![cfg(test)]

use std::collections::BTreeMap;

#[derive(Clone, Copy)]
struct Reading {
    item: u32,
    actual: f64,
    incumbent: f64,
    candidate: f64,
}

#[derive(Clone, Copy, Default)]
struct Loss {
    n: u64,
    l1: [f64; 2],
    l2: [f64; 2],
}

type Summary = BTreeMap<u32, Loss>;

fn summarize(rows: &[Reading]) -> Option<Summary> {
    let mut totals = Summary::new();
    for r in rows {
        let acc = totals.entry(r.item).or_default();
        acc.n += 1;
        for (k, pred) in [r.incumbent, r.candidate].into_iter().enumerate() {
            let e = (pred - r.actual).abs();
            acc.l1[k] += e;
            acc.l2[k] += e * e;
            if !acc.l2[k].is_finite() {
                return None;
            }
        }
    }
    (!totals.is_empty()).then_some(totals)
}

// One item can be selected several times. Give both forecasts exactly the same multiplicity.
fn gains(pool: &Summary, draw: &[u32]) -> Option<[f64; 2]> {
    let mut all = Loss::default();
    for id in draw {
        let a = pool.get(id)?;
        all.n += a.n;
        for k in 0..2 {
            all.l1[k] += a.l1[k];
            all.l2[k] += a.l2[k];
        }
    }
    if all.n == 0 || !all.l2.iter().all(|v| v.is_finite()) {
        return None;
    }
    let n = all.n as f64;
    Some([
        (all.l1[0] - all.l1[1]) / n,
        (all.l2[0] / n).sqrt() - (all.l2[1] / n).sqrt(),
    ])
}

// Slow oracle explicitly repeats every reading in each sampled item.
fn expanded(rows: &[Reading], draw: &[u32]) -> [f64; 2] {
    let sample: Vec<_> = draw
        .iter()
        .flat_map(|id| rows.iter().filter(move |r| r.item == *id))
        .collect();
    let n = sample.len() as f64;
    let score = |f: fn(&Reading) -> f64| {
        let err = sample.iter().map(|r| r.actual - f(r));
        let mae = err.clone().map(f64::abs).sum::<f64>() / n;
        let rmse = (err.map(|v| v.powi(2)).sum::<f64>() / n).sqrt();
        (mae, rmse)
    };
    let a = score(|r| r.incumbent);
    let b = score(|r| r.candidate);
    [a.0 - b.0, a.1 - b.1]
}

const KEYS: [u32; 4] = [2, 17, 42000, 97];
fn readings() -> Vec<Reading> {
    let mut rows = Vec::new();
    for (i, (item, old, new)) in [
        (2, 6., 2.),
        (17, 1., 2.),
        (17, 1., 2.),
        (17, 1., 2.),
        (42000, 2., 1.5),
        (42000, 3., 2.),
        (97, 1., 0.),
        (97, 1., 0.),
        (97, 1., 0.),
        (97, 1., 3.),
    ]
    .into_iter()
    .enumerate()
    {
        let actual = i as f64 - 5.;
        let sign = if i % 2 == 0 { 1. } else { -1. };
        rows.push(Reading {
            item,
            actual,
            incumbent: actual + sign * old,
            candidate: actual - sign * new,
        });
    }
    rows.rotate_left(2);
    rows
}

fn close(d: [f64; 2], e: [f64; 2]) {
    for (a, b) in d.into_iter().zip(e) {
        assert!((a - b).abs() < 1e-12);
    }
}

#[test]
fn drop_the_smallest_item() {
    let rows = readings();
    let pool = summarize(&rows).unwrap();
    let all = gains(&pool, &KEYS).unwrap();
    let omit = gains(&pool, &KEYS[1..]).unwrap();
    close(all, expanded(&rows, &KEYS));
    close(
        all,
        [3.5 / 10., (56_f64 / 10.).sqrt() - (31.25_f64 / 10.).sqrt()],
    );
    close(
        omit,
        [-0.5 / 9., (20_f64 / 9.).sqrt() - (27.25_f64 / 9.).sqrt()],
    );
    close(omit, expanded(&rows, &KEYS[1..]));
    assert!(all[0] > 0. && all[1] > 0. && omit[0] < 0. && omit[1] < 0.);
    println!("Both gains {all:?}. Without item 2 {omit:?}.");
}

#[test]
fn enumerate_the_paired_distribution() {
    let mut rows = readings();
    let pool = summarize(&rows).unwrap();
    rows.reverse();
    let reverse = summarize(&rows).unwrap();
    let mut table = [[0usize; 3]; 3];
    let sign = |diff: f64| {
        if diff > 0. {
            2
        } else if diff < 0. {
            0
        } else {
            1
        }
    };
    let mut ds = [Vec::new(), Vec::new()];
    for code in 0..256 {
        let ids: Vec<_> = (0..4).map(|i| KEYS[(code >> (2 * i)) & 3usize]).collect();
        let point = gains(&pool, &ids).unwrap();
        close(point, expanded(&rows, &ids));
        close(point, gains(&reverse, &ids).unwrap());
        table[sign(point[0])][sign(point[1])] += 1;
        for j in 0..2 {
            ds[j].push(point[j]);
        }
    }
    assert_eq!(table.iter().flatten().sum::<usize>(), 256);
    assert_eq!(table, [[33, 0, 28], [4, 0, 0], [29, 0, 162]]);
    assert!(table[0][0] > 0 && table[2][0] > 0 && table[2][2] > 0);
    println!("Rows MAE and columns RMSE in loss, tie, win order {table:?}.");
    for (i, v) in ds.iter_mut().enumerate() {
        v.sort_by(f64::total_cmp);
        // Inverse empirical CDF: rank ceil(n * p) starting at 1.
        let interval = [v[6], v[127], v[249]];
        assert!(interval[0] < 0. && interval[2] > 0.);
        println!("Metric {i} 2.5%, 50%, 97.5% {interval:?}.");
    }
}

#[test]
fn valid_zero_gain_and_invalid_inputs() {
    assert!(summarize(&[]).is_none());
    let mut rows = readings();
    for r in &mut rows {
        r.candidate = r.incumbent;
    }
    let pool = summarize(&rows).unwrap();
    assert_eq!(gains(&pool, &KEYS), Some([0., 0.]));
    assert!(gains(&pool, &[]).is_none());
    assert!(gains(&pool, &[1234]).is_none());
    rows[0].incumbent = f64::INFINITY;
    assert!(summarize(&rows).is_none());
    rows[0].incumbent = 0.;
    rows[0].actual = f64::NAN;
    assert!(summarize(&rows).is_none());
}
