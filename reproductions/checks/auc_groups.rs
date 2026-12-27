//! Reference for the paired ROC AUC diagnostic in Scikit-learn in Rust #760.
//! Compare two fixed forecasts, then leave out each group. No model is refit.
//! Two sorts and two sweeps. O(n log n) time and O(n + g) extra space.
use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy)]
pub struct Row {
    pub group: usize,
    pub positive: bool,
    pub scores: [f64; 2],
}

/// The two numerators share a denominator. Each tied pair contributes one
/// and each strictly ordered win contributes two. Compare integers first.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Counts {
    pub twice_wins: [u128; 2],
    pub pairs: u128,
}

impl Counts {
    /// First AUC minus second AUC. A one-class remainder has no AUC.
    pub fn difference(self) -> Option<f64> {
        if self.pairs == 0 {
            return None;
        }
        let [a, b] = self.twice_wins;
        let magnitude = a.abs_diff(b) as f64 / (2.0 * self.pairs as f64);
        Some(if a < b { -magnitude } else { magnitude })
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct Comparison {
    pub full: Counts,
    pub without: Vec<(usize, Counts)>,
}

type Classes = [u128; 2];

fn sweep(
    rows: &[Row],
    model: usize,
    group: &[usize],
    groups: usize,
    positives: u128,
) -> (u128, Vec<u128>) {
    let score = |i: usize| rows[i].scores[model];
    let mut order: Vec<_> = (0..rows.len()).collect();
    order.sort_unstable_by(|&a, &b| score(a).total_cmp(&score(b)));
    let mut wins = 0;
    let mut lower: Classes = [0; 2];
    let mut lower_neg = vec![0; groups];
    let mut removed = vec![0; groups];
    let mut tied = vec![[0; 2]; groups];
    let mut touched = Vec::new();

    // Equal scores enter together, including opposite signed zeroes.
    for block in order.chunk_by(|&a, &b| score(a) == score(b)) {
        let mut all: Classes = [0; 2];
        for &i in block {
            let id = group[i];
            if tied[id] == [0; 2] {
                touched.push(id);
            }
            let class = usize::from(rows[i].positive);
            tied[id][class] += 1;
            all[class] += 1;
        }
        wins += all[1] * (2 * lower[0] + all[0]);
        let higher_pos = positives - lower[1] - all[1];
        for id in touched.drain(..) {
            let [neg, pos] = std::mem::take(&mut tied[id]);
            // Count each lost pair once. Include all pairs whose negative
            // is removed, then only positives paired with other groups.
            removed[id] += neg * (2 * higher_pos + all[1]);
            removed[id] += pos * (2 * (lower[0] - lower_neg[id]) + (all[0] - neg));
            lower_neg[id] += neg;
        }
        lower[0] += all[0];
        lower[1] += all[1];
    }
    (wins, removed)
}

pub fn compare(rows: &[Row]) -> Result<Comparison, &'static str> {
    let mut index = BTreeMap::new();
    let mut group = Vec::with_capacity(rows.len());
    let mut counts = Vec::new();
    let mut total: Classes = [0; 2];
    for row in rows {
        if !row.scores.iter().all(|x| x.is_finite()) {
            return Err("nonfinite score");
        }
        let id = *index.entry(row.group).or_insert_with(|| {
            counts.push([0; 2]);
            counts.len() - 1
        });
        group.push(id);
        let class = usize::from(row.positive);
        counts[id][class] += 1;
        total[class] += 1;
    }
    if total.contains(&0) {
        return Err("need both classes in the original data");
    }
    let (a, ra) = sweep(rows, 0, &group, index.len(), total[1]);
    let (b, rb) = sweep(rows, 1, &group, index.len(), total[1]);
    let full = Counts {
        twice_wins: [a, b],
        pairs: total[0] * total[1],
    };
    let without = index
        .into_iter()
        .map(|(key, id)| {
            let [neg, pos] = counts[id];
            let pairs = (total[0] - neg) * (total[1] - pos);
            (
                key,
                Counts {
                    twice_wins: [a - ra[id], b - rb[id]],
                    pairs,
                },
            )
        })
        .collect();
    Ok(Comparison { full, without })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn brute_force(rows: &[Row], omitted: Option<usize>) -> Counts {
        let mut out = Counts {
            twice_wins: [0; 2],
            pairs: 0,
        };
        for p in rows
            .iter()
            .filter(|r| r.positive && Some(r.group) != omitted)
        {
            for n in rows
                .iter()
                .filter(|r| !r.positive && Some(r.group) != omitted)
            {
                out.pairs += 1;
                for m in 0..2 {
                    out.twice_wins[m] += if p.scores[m] > n.scores[m] {
                        2
                    } else if p.scores[m] == n.scores[m] {
                        1
                    } else {
                        0
                    };
                }
            }
        }
        out
    }

    fn verify(rows: &[Row]) -> Comparison {
        let result = compare(rows).unwrap();
        assert_eq!(result.full, brute_force(rows, None));
        for &(group, counts) in &result.without {
            assert_eq!(counts, brute_force(rows, Some(group)));
            assert_eq!(counts.difference().is_some(), counts.pairs > 0);
        }
        result
    }

    #[test]
    fn matches_weighted_example_760() {
        let a = [3., 3., 3., 2., 7., 1., 2., 7.];
        let b = [8., 6., 3., 5., 7., 3., 7., 4.];
        let rows: Vec<_> = (0..8)
            .map(|i| Row {
                group: [7, 9, 16, 21][i / 2],
                positive: i % 2 == 1,
                scores: [a[i], b[i]],
            })
            .collect();
        let result = verify(&rows);
        assert_eq!(result.full.difference(), Some(0.15625));
        for ((group, count), (expected, gain)) in result.without.iter().copied().zip([
            (7, 1. / 18.),
            (9, 4. / 9.),
            (16, 5. / 18.),
            (21, -1. / 6.),
        ]) {
            assert_eq!(group, expected);
            assert_eq!(count.difference(), Some(gain));
        }
        let mut reversed = rows.clone();
        reversed.reverse();
        assert_eq!(compare(&reversed).unwrap(), result);
    }

    #[test]
    fn exhaustive_four_rows_with_ties_and_sparse_groups() {
        // Every sequence of 4 labels, 2 group IDs and 3 scores for model A.
        // The second model introduces signed zeroes and interleaved ties.
        let mut valid = 0;
        for mut code in 0..12_usize.pow(4) {
            let rows: [Row; 4] = std::array::from_fn(|i| {
                let digit = code % 12;
                code /= 12;
                Row {
                    group: [usize::MAX, 17][digit / 6],
                    positive: digit % 2 == 1,
                    scores: [[-1., 0., 1.][digit / 2 % 3], [-0., 2., 0., -2.][i]],
                }
            });
            if rows.iter().all(|row| row.positive == rows[0].positive) {
                assert!(compare(&rows).is_err());
            } else {
                verify(&rows);
                valid += 1;
            }
        }
        assert_eq!(valid, 18144);
    }

    #[test]
    fn mixed_groups_and_extreme_scores() {
        let mut rows = Vec::new();
        for k in 0..77 {
            rows.push(Row {
                group: [0, 17, 91, 7, usize::MAX][k * k % 7 % 5],
                positive: k % 5 < 2,
                scores: [
                    [-f64::MAX, -0., 0., f64::MAX, -2.][k % 5],
                    ((k * 23) % 13) as f64,
                ],
            });
        }
        let original = verify(&rows);
        for row in &mut rows {
            row.scores.swap(0, 1);
        }
        let swapped = verify(&rows);
        for ((a, x), (b, y)) in original.without.iter().zip(swapped.without.iter()) {
            assert_eq!(a, b);
            assert_eq!(x.difference(), y.difference().map(|v| -v));
        }
        for row in &mut rows {
            row.group = 3;
        }
        assert_eq!(verify(&rows).without[0].1.difference(), None);
        for x in [f64::NAN, f64::NEG_INFINITY, f64::INFINITY] {
            rows[0].scores[1] = x;
            assert_eq!(compare(&rows).unwrap_err(), "nonfinite score");
        }
        assert!(compare(&[]).is_err());
    }
}
