//! Independent example with invented forecasts. Keys identify rows even if files arrive out of order.
//! A complete export proves alignment. It cannot prove that training respected the exclusions.
#![cfg(test)]

use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, Debug)]
struct Row {
    item: usize,
    truth: f64,
}

#[derive(Clone, Copy, Debug)]
struct Forecast {
    repeat: usize,
    row: usize,
    observed: Row,
    fold: usize,
    value: f64,
}

type Source = BTreeMap<usize, Row>;
type Key = (usize, usize);
type Items = BTreeMap<usize, Vec<f64>>;

/// All models must use the same declared source and repeat/fold assignments.
/// Let a source row contribute once per repeat, then take the mean within each item.
fn align(
    source: &Source,
    plan: &BTreeMap<Key, usize>,
    repeats: usize,
    folds: usize,
    models: &[Vec<Forecast>],
) -> Result<Items, &'static str> {
    if repeats == 0 || folds < 2 || source.is_empty() || models.len() < 2 {
        return Err("shape");
    }
    let expected = repeats.checked_mul(source.len()).ok_or("overflow")?;
    if plan.len() != expected || models.iter().any(|m| m.len() != expected) {
        return Err("count");
    }
    for r in 0..repeats {
        let mut membership = BTreeMap::new();
        let mut covered = BTreeSet::new();
        for (&id, row) in source {
            let f = *plan.get(&(r, id)).ok_or("unplanned row")?;
            if f >= folds
                || membership
                    .insert(row.item, f)
                    .is_some_and(|prior| prior != f)
            {
                return Err("fold conflict");
            }
            covered.insert(f);
        }
        if covered.len() != folds {
            return Err("empty fold");
        }
    }
    let mut loss = Vec::new();
    for model in models {
        let mut table = BTreeMap::new();
        for rec in model {
            let original = source.get(&rec.row).ok_or("row id")?;
            let key = (rec.repeat, rec.row);
            if plan.get(&key) != Some(&rec.fold) {
                return Err("fold assignment");
            }
            if rec.observed.item != original.item || rec.observed.truth != original.truth {
                return Err("source mismatch");
            }
            let absolute = (rec.value - original.truth).abs();
            if !absolute.is_finite() {
                return Err("loss");
            }
            if table.insert(key, absolute).is_some() {
                return Err("duplicate prediction");
            }
        }
        loss.push(table);
    }
    let mut totals = Items::new();
    let mut counts = BTreeMap::<usize, usize>::new();
    for (&row, source) in source {
        let item = totals
            .entry(source.item)
            .or_insert_with(|| vec![0.; models.len() - 1]);
        *counts.entry(source.item).or_default() += 1;
        for r in 0..repeats {
            let k = (r, row);
            for (cost, sum) in loss.iter().skip(1).zip(item.iter_mut()) {
                *sum += loss[0][&k] - cost[&k];
            }
        }
    }
    for (id, values) in &mut totals {
        for val in values {
            *val /= (counts[id] * repeats) as f64;
            if !val.is_finite() {
                return Err("nonfinite aggregate");
            }
        }
    }
    Ok(totals)
}

// Each character denotes an item with one or more readings. The source order is interleaved.
// A, B, C are candidate models. The first forecast in the fixture is the reference.
const ITEMS: &[u8] = b"abcdefghbcdghbdd";
const WORSE: [&[u8]; 3] = [b"h", b"ab", b"cde"];

fn fixture(repeats: usize) -> (Source, BTreeMap<Key, usize>, Vec<Vec<Forecast>>) {
    let mut source = Source::new();
    let mut plan = BTreeMap::new();
    let mut files = vec![vec![]; 4];
    for (i, &letter) in ITEMS.iter().enumerate() {
        let row = 811 + i * 23;
        let observed = Row {
            item: (letter - b'a') as usize * 19 + 5,
            truth: 100.0 + i as f64,
        };
        source.insert(row, observed);
        for r in 0..repeats {
            let j = (letter - b'a') as usize;
            let fold = match r % 3 {
                0 => j % 4,
                1 => j / 2,
                _ => (j ^ (j / 4)) % 4,
            };
            plan.insert((r, row), fold);
            let error = if i % 2 == 0 { 1.0 } else { -1.0 };
            for (index, file) in files.iter_mut().enumerate() {
                let diff = if index == 0 {
                    0.0
                } else {
                    let sign = if WORSE[index - 1].contains(&letter) {
                        -1.0
                    } else {
                        1.0
                    };
                    sign * (r % 3) as f64
                };
                let value = observed.truth + error * (3.0 - diff);
                file.push(Forecast {
                    repeat: r,
                    row,
                    observed,
                    fold,
                    value,
                });
            }
        }
    }
    for (k, file) in files.iter_mut().enumerate() {
        file.rotate_left(2 * k + 1);
        if k % 2 == 0 {
            file.reverse();
        }
    }
    (source, plan, files)
}

fn observed() -> Vec<Vec<f64>> {
    let (source, plan, files) = fixture(3);
    align(&source, &plan, 3, 4, &files)
        .unwrap()
        .into_values()
        .collect()
}

#[test]
fn repeated_measurements_still_have_eight_units() {
    // Expected item differences calculated independently by hand.
    let expected = [
        [1., -1., 1.],
        [1., -1., 1.],
        [1., 1., -1.],
        [1., 1., -1.],
        [1., 1., -1.],
        [1., 1., 1.],
        [1., 1., 1.],
        [-1., 1., 1.],
    ];
    for r in [3, 6, 9] {
        let (source, plan, mut files) = fixture(r);
        for _ in 0..3 {
            let aligned = align(&source, &plan, r, 4, &files).unwrap();
            assert_eq!(aligned.len(), 8);
            for (actual, wanted) in aligned.values().zip(expected) {
                assert_eq!(actual.as_slice(), wanted);
            }
            for v in &mut files {
                v.reverse();
                v.rotate_left(r);
            }
        }
    }
    // Distinguish a mean per row from a mean per item even with agreement on most signs.
    let (source, plan, mut files) = fixture(3);
    let item = observed();
    assert_eq!(item.iter().map(|v| v[2]).sum::<f64>() / 8., 0.25);
    let row_total: f64 = files[3]
        .iter()
        .map(|f| 3. - (f.value - f.observed.truth).abs())
        .sum();
    assert_eq!(row_total / 48., 0.125);
    // Change just one of the three readings of item b in one repeat.
    let rec = files[1]
        .iter_mut()
        .find(|f| f.row == 811 + 23 && f.repeat == 1)
        .unwrap();
    rec.value -= 1.;
    let delta = align(&source, &plan, 3, 4, &files).unwrap();
    assert!((delta[&24][0] - (1. - 1. / 9.)).abs() < 1e-14);
    println!(
        "16 readings × 3 repeats × 4 models → 8 matched items. Equal item gains +0.75, +0.50, +0.25."
    );
}

#[test]
fn broken_pairings_do_not_produce_scores() {
    let (source, plan, files) = fixture(3);
    let fold = |files: &[Vec<Forecast>]| align(&source, &plan, 3, 4, files);
    for i in 0..4 {
        for k in 0..48 {
            let mut bad = files.clone();
            bad[i][k] = bad[i][(k + 1) % 48];
            assert_eq!(fold(&bad).unwrap_err(), "duplicate prediction");
            let mut bad = files.clone();
            let row = bad[i][k];
            for replacement in [
                Forecast { row: 0, ..row },
                Forecast { repeat: 3, ..row },
                Forecast {
                    fold: (row.fold + 1) % 4,
                    ..row
                },
                Forecast {
                    observed: Row {
                        item: 1,
                        ..row.observed
                    },
                    ..row
                },
                Forecast {
                    observed: Row {
                        truth: row.observed.truth + 1.,
                        ..row.observed
                    },
                    ..row
                },
                Forecast {
                    value: f64::NAN,
                    ..row
                },
                Forecast {
                    value: f64::INFINITY,
                    ..row
                },
            ] {
                bad[i][k] = replacement;
                assert!(fold(&bad).is_err());
            }
            bad[i].pop();
            assert_eq!(fold(&bad).unwrap_err(), "count");
        }
    }
    let mut invalid = plan.clone();
    let previous = invalid[&(0, 834)];
    invalid.insert((0, 834), (previous + 1) % 4);
    assert_eq!(
        align(&source, &invalid, 3, 4, &files).unwrap_err(),
        "fold conflict"
    );
    assert_eq!(
        align(&source, &plan, 3, 5, &files).unwrap_err(),
        "empty fold"
    );
    assert!(fold(&files[..1]).is_err());
}

/// One sign per item, shared across candidates. This small oracle exhausts all assignments.
/// Interpret as a randomization reference only under independent, jointly sign-symmetric items.
fn reference(items: &[Vec<f64>]) -> Result<(Vec<usize>, Vec<usize>, usize), &'static str> {
    let columns = items.first().ok_or("no items")?.len();
    if columns == 0
        || items.len() > 16
        || items
            .iter()
            .any(|v| v.len() != columns || v.iter().any(|x| !x.is_finite()))
    {
        return Err("matrix");
    }
    let draws = 1_usize << items.len();
    let mut one = vec![0; columns];
    let mut many = vec![0; columns];
    let sums = |mask: usize| -> Result<Vec<f64>, &'static str> {
        let mut result = vec![0.; columns];
        for (i, row) in items.iter().enumerate() {
            let sign = if mask & (1 << i) == 0 { 1. } else { -1. };
            for (v, x) in result.iter_mut().zip(row) {
                *v += x * sign;
            }
        }
        if result.iter().any(|x| !x.is_finite()) {
            return Err("overflow");
        }
        Ok(result)
    };
    let original = sums(0)?;
    for code in 0..draws {
        let v = sums(code)?;
        let best = v.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        for j in 0..columns {
            one[j] += usize::from(v[j] >= original[j]);
            many[j] += usize::from(best >= original[j]);
        }
    }
    Ok((one, many, draws))
}

#[test]
fn one_predeclared_model_or_best_of_three() {
    let x = observed();
    let (one, many, n) = reference(&x).unwrap();
    assert_eq!(n, 256);
    assert_eq!(one, [9, 37, 93]);
    assert_eq!(many[0], 27);
    // Independent Hamming-distance oracle. At most one mismatch gives sum >= 6.
    let patterns: Vec<_> = WORSE
        .iter()
        .map(|s| s.iter().fold(0_u32, |bits, x| bits | (1 << (*x - b'a'))))
        .collect();
    let mut counts = [0; 3];
    for bits in 0..256_u32 {
        let misses = patterns
            .iter()
            .map(|m| (bits ^ m).count_ones())
            .min()
            .unwrap();
        for (k, c) in counts.iter_mut().enumerate() {
            *c += usize::from(misses <= k as u32 + 1);
        }
    }
    assert_eq!(many, counts);
    let mut y = x.clone();
    y.reverse();
    for r in &mut y {
        r.push(r[0]);
    }
    let (a, b, _) = reference(&y).unwrap();
    assert_eq!(&a[..3], one);
    assert_eq!(&b[..3], many);
    assert_eq!(b[3], many[0]);
    let tied: Vec<_> = x.iter().map(|v| vec![v[0]; 3]).collect();
    assert_eq!(reference(&tied).unwrap().1, [9; 3]);
    println!(
        "All {n} sign assignments. Per candidate {one:?}, best of three {many:?}. Three copies of A give 9 matches."
    );
}

#[test]
fn reference_rejects_bad_dimensions_but_counts_ties() {
    let zero = vec![vec![0., 0.]; 8];
    assert_eq!(reference(&zero).unwrap(), (vec![256; 2], vec![256; 2], 256));
    for x in [
        vec![],
        vec![vec![]],
        vec![vec![0.]; 17],
        vec![vec![1.], vec![1., 2.]],
        vec![vec![f64::INFINITY]],
        vec![vec![f64::MAX]; 2],
    ] {
        assert!(reference(&x).is_err());
    }
}
