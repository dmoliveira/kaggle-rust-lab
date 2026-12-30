//! Reconstruct the clips and compare two ways to average a diagonal covariance.
//! Compile with plain rustc for the reference, or with --cfg with_csp to check
//! every measurement against scikit-learn in Rust as well. See the reproduction guide.
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy)]
struct Clip {
    recorder: usize,
    take: usize,
    first: f64,
}

fn record(extra: usize, repeats: usize) -> Vec<Clip> {
    assert!(extra <= 8 && (1..=9).contains(&repeats));
    let mut rows = Vec::new();
    for take in 0..=1 {
        for recorder in 0..2 {
            let first = if recorder == 0 { 0.9 } else { 0.1 };
            let count = if recorder == take { repeats } else { 1 };
            for _ in 0..count {
                rows.push(Clip {
                    recorder,
                    take,
                    first,
                });
            }
        }
        for slot in 0..extra {
            rows.push(Clip {
                recorder: 2 + 2 * slot + take,
                take,
                first: if take == 0 { 0.9 } else { 0.1 },
            });
        }
    }
    rows
}

fn shared(rows: &[Clip]) -> Vec<Clip> {
    let present = |take| {
        rows.iter()
            .filter(|c| c.take == take)
            .map(|c| c.recorder)
            .collect::<BTreeSet<_>>()
    };
    let a = present(0);
    let b = present(1);
    rows.iter()
        .copied()
        .filter(|c| a.contains(&c.recorder) && b.contains(&c.recorder))
        .collect()
}

fn mean(rows: &[Clip], take: usize, by_recorder: bool) -> f64 {
    let mut contributions = BTreeMap::new();
    for (i, clip) in rows.iter().enumerate().filter(|(_, c)| c.take == take) {
        let id = if by_recorder { clip.recorder } else { i };
        let entry = contributions.entry(id).or_insert((0., 0usize));
        entry.0 += clip.first;
        entry.1 += 1;
    }
    assert!(!contributions.is_empty());
    contributions
        .values()
        .map(|(sum, count)| sum / *count as f64)
        .sum::<f64>()
        / contributions.len() as f64
}

fn share(rows: &[Clip], by_recorder: bool) -> f64 {
    let a = mean(rows, 0, by_recorder);
    let b = mean(rows, 1, by_recorder);
    let fraction = a / (a + b);
    #[cfg(with_csp)]
    library_check(rows, by_recorder, fraction);
    fraction
}

// Clip counts are left intact here, even on the shared population.
// Group weighting must do the balancing inside the library.
#[cfg(with_csp)]
fn library_check(rows: &[Clip], by_recorder: bool, expected: f64) {
    use sklearn_rust::{
        Labels, array,
        decomposition::{CommonSpatialPatterns, CspWeighting},
    };
    let x = rows
        .iter()
        .map(|r| array![[r.first, 0.], [0., 1. - r.first]])
        .collect::<Vec<_>>();
    let y = Labels::from_iter(rows.iter().map(|r| r.take));
    let ids = rows.iter().map(|r| r.recorder).collect::<Vec<_>>();
    let cfg = CommonSpatialPatterns {
        weighting: if by_recorder {
            CspWeighting::Groups
        } else {
            CspWeighting::Trials
        },
        trace_normalize: true,
        shrinkage: 0.,
        ..Default::default()
    };
    let fit = cfg
        .fit_covariances(&x, &y, by_recorder.then_some(ids.as_slice()))
        .unwrap();
    assert_eq!(fit.classes(), [0, 1]);
    assert_eq!(fit.eigenvalues().len(), 2);
    // Only the spectrum is identifiable when the two roots coincide.
    for (&actual, reference) in fit.eigenvalues().iter().zip([expected, 1. - expected]) {
        assert!((actual - reference).abs() < 1e-12);
    }
}

fn compare(rows: &[Clip]) -> [f64; 3] {
    [
        share(rows, false),
        share(rows, true),
        share(&shared(rows), true),
    ]
}

fn main() {
    println!("extra,repeats,clips_per_take,shared_clips_per_take,weighted,equal,paired");
    for extra in 0..=8 {
        for repeats in 1..=9 {
            let rows = record(extra, repeats);
            let [weighted, equal, paired] = compare(&rows);
            let clips = rows.len() / 2;
            let kept = shared(&rows).len() / 2;
            println!("{extra},{repeats},{clips},{kept},{weighted:.15},{equal:.15},{paired:.15}");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn close(a: f64, b: f64) {
        assert!((a - b).abs() < 1e-12, "{a} versus {b}");
    }
    #[test]
    fn separate_the_two_effects() {
        for (extra, repeats, w, e) in [
            (0, 1, 0.5, 0.5),
            (0, 9, 0.82, 0.5),
            (4, 1, 23. / 30., 23. / 30.),
            (4, 9, 59. / 70., 23. / 30.),
        ] {
            let [clips, devices, paired] = compare(&record(extra, repeats));
            close(clips, w);
            close(devices, e);
            close(paired, 0.5);
        }
    }
    #[test]
    fn equal_votes_still_have_to_average_each_device_first() {
        let mut v = record(0, 3);
        v[0].first = 0.3;
        close(mean(&v, 0, true), 0.4);
        close(mean(&v, 0, false), 0.55);
    }
    #[test]
    fn all_settings_are_order_independent() {
        for e in 0..=8 {
            for r in 1..=9 {
                let mut rows = record(e, r);
                let points = compare(&rows);
                assert_eq!(shared(&rows).len(), 2 * (r + 1));
                close(points[2], 0.5);
                assert!(points[0] + 1e-12 >= points[1] && points[1] + 1e-12 >= points[2]);
                rows.reverse();
                for (x, y) in compare(&rows).into_iter().zip(points) {
                    close(x, y);
                }
            }
        }
    }
    #[test]
    fn empty_intersection_does_not_supply_evidence() {
        let rows = record(2, 1)
            .into_iter()
            .filter(|c| c.recorder >= 2)
            .collect::<Vec<_>>();
        assert!(shared(&rows).is_empty());
    }
}
