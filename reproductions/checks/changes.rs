//! Synthetic paired predictions for scikit-learn in Rust issue 1064.
//! Run with rustc --edition 2024 --test or compile as a standalone example.
use std::collections::BTreeMap;

#[derive(Clone, Debug, Default, PartialEq)]
struct Changes {
    kept: usize,
    fixed: usize,
    broken: usize,
    same_error: usize,
    changed_error: usize,
}
impl Changes {
    fn total(&self) -> usize {
        self.kept + self.fixed + self.broken + self.same_error + self.changed_error
    }
    fn delta(&self) -> f64 {
        (self.fixed as f64 - self.broken as f64) / self.total() as f64
    }
    fn record(&mut self, y: usize, a: usize, b: usize) {
        match (a == y, b == y) {
            (true, true) => self.kept += 1,
            (false, true) => self.fixed += 1,
            (true, false) => self.broken += 1,
            (false, false) if a == b => self.same_error += 1,
            _ => self.changed_error += 1,
        }
    }
}

// The caller aligns rows. Only labels present in the truth have support.
fn compare(y: &[usize], a: &[usize], b: &[usize]) -> Option<(Changes, f64)> {
    if y.is_empty() || y.len() != a.len() || a.len() != b.len() {
        return None;
    }
    let mut classes = BTreeMap::<usize, Changes>::new();
    let mut all = Changes::default();
    for ((&label, &before), &after) in y.iter().zip(a).zip(b) {
        all.record(label, before, after);
        classes
            .entry(label)
            .or_default()
            .record(label, before, after);
    }
    let balanced = classes.values().map(Changes::delta).sum::<f64>() / classes.len() as f64;
    Some((all, balanced))
}
const CASES: &[(&[usize], &[usize], &[usize])] = &[
    (
        &[0, 0, 1, 1, 2, 2],
        &[0, 1, 1, 2, 0, 1],
        &[1, 0, 1, 2, 1, 0],
    ),
    (&[0, 0, 0, 1], &[1, 1, 0, 1], &[0, 0, 0, 0]),
];
fn main() {
    for &(y, a, b) in CASES {
        let (counts, balanced) = compare(y, a, b).unwrap();
        println!(
            "{counts:?} accuracy {:+.2} pp, balanced {:+.2} pp",
            100. * counts.delta(),
            100. * balanced
        );
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn identical_confusion_matrices() {
        let (y, a, b) = CASES[0];
        let pairs = |p: &[usize]| {
            let mut v = y.iter().copied().zip(p.iter().copied()).collect::<Vec<_>>();
            v.sort();
            v
        };
        assert_eq!(pairs(a), pairs(b));
        let (c, d) = compare(y, a, b).unwrap();
        assert_eq!(
            c,
            Changes {
                kept: 1,
                fixed: 1,
                broken: 1,
                same_error: 1,
                changed_error: 2
            }
        );
        assert_eq!((c.delta(), d), (0., 0.));
    }
    #[test]
    fn opposite_directions() {
        let (y, a, b) = CASES[1];
        let (c, d) = compare(y, a, b).unwrap();
        assert_eq!(c.delta(), 0.25);
        assert!((d + 1. / 6.).abs() < 1e-14);
    }
    #[test]
    fn empty_or_unaligned() {
        assert!(compare(&[], &[], &[]).is_none());
        assert!(compare(&[1], &[], &[1]).is_none());
        assert!(compare(&[1], &[1], &[]).is_none());
    }
    #[test]
    fn sparse_and_prediction_only_labels() {
        let (c, d) = compare(&[usize::MAX, usize::MAX], &[4, 9], &[4, usize::MAX]).unwrap();
        assert_eq!((c.same_error, d), (1, 0.5));
    }
    #[test]
    fn exhaustive_three_rows() {
        let tri = |n: usize| [n % 3, n / 3 % 3, n / 9];
        for y in (0..27).map(tri) {
            for a in (0..27).map(tri) {
                for b in (0..27).map(tri) {
                    let (c, d) = compare(&y, &a, &b).unwrap();
                    let (r, rev) = compare(&y, &b, &a).unwrap();
                    assert_eq!((r.broken, r.fixed), (c.fixed, c.broken));
                    assert_eq!(d, -rev);
                    assert_eq!(c.total(), 3);
                    let n = (0..3).filter(|&i| a[i] != b[i]).count();
                    assert_eq!(c.fixed + c.broken + c.changed_error, n);
                    let accuracy =
                        |p: [usize; 3]| (0..3).filter(|&i| p[i] == y[i]).count() as f64 / 3.;
                    assert!((c.delta() - (accuracy(b) - accuracy(a))).abs() < 1e-14);
                    let macro_score = |p: [usize; 3]| {
                        let mut sum = 0.;
                        let mut classes = 0;
                        for k in 0..3 {
                            let support = y.iter().filter(|&&v| v == k).count();
                            if support > 0 {
                                classes += 1;
                                sum += (0..3).filter(|&i| y[i] == k && p[i] == k).count() as f64
                                    / support as f64;
                            }
                        }
                        sum / classes as f64
                    };
                    assert!((d - (macro_score(b) - macro_score(a))).abs() < 1e-14);
                }
            }
        }
    }
}
