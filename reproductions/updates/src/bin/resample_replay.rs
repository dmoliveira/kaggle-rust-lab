//! A paired group bootstrap check with exact enumeration instead of a random seed.
//! Each row has a binary label and two fixed out-of-fold scores. There is no fit.
#[derive(Clone, Copy)]
struct Row {
    group: usize,
    positive: bool,
    scores: [f64; 2],
}

fn example() -> [Row; 6] {
    let scores = [[1., 4.], [1., 1.], [2., 0.], [1., 2.], [3., 0.], [0., 2.]];
    std::array::from_fn(|i| Row {
        group: i / 2,
        positive: i % 2 == 0,
        scores: scores[i],
    })
}

// Cache one ordering for each score. Equal scores, including signed zeros,
// must be processed together before updating the running count.
struct Ranks {
    order: Vec<usize>,
    blocks: Vec<usize>,
}

impl Ranks {
    fn new(rows: &[Row], which: usize) -> Self {
        let mut order: Vec<_> = (0..rows.len()).collect();
        let score = |i: usize| rows[i].scores[which];
        assert!(order.iter().all(|&i| score(i).is_finite()));
        order.sort_unstable_by(|&a, &b| score(a).partial_cmp(&score(b)).unwrap());
        let mut blocks = vec![0];
        for i in 1..rows.len() {
            if score(order[i]) != score(order[i - 1]) {
                blocks.push(i);
            }
        }
        blocks.push(rows.len());
        Self { order, blocks }
    }
    fn counts(&self, rows: &[Row], multiplicities: &[usize]) -> (u128, u128) {
        let (mut wins, mut pos, mut neg) = (0u128, 0u128, 0u128);
        for pair in self.blocks.windows(2) {
            let mut add = [0u128; 2];
            for &i in &self.order[pair[0]..pair[1]] {
                let r = rows[i];
                add[usize::from(r.positive)] += multiplicities[r.group] as u128;
            }
            wins += add[1] * (2 * neg + add[0]);
            pos += add[1];
            neg += add[0];
        }
        (wins, pos * neg)
    }
}

fn gap(rows: &[Row], ranks: &[Ranks; 2], counts: &[usize]) -> Option<f64> {
    let (a, n) = ranks[0].counts(rows, counts);
    let (b, m) = ranks[1].counts(rows, counts);
    assert_eq!(n, m);
    if n == 0 {
        return None;
    }
    let v = a.abs_diff(b) as f64 / (2. * n as f64);
    Some(if a < b { -v } else { v })
}

// Independent check by physically repeating the selected groups.
fn direct(rows: &[Row], draw: &[usize]) -> Option<f64> {
    let mut rows_out: Vec<&Row> = Vec::new();
    for g in draw {
        rows_out.extend(rows.iter().filter(|r| r.group == *g));
    }
    let mut delta = 0i64;
    let mut pairs = 0;
    for a in rows_out.iter().filter(|r| r.positive) {
        for b in rows_out.iter().filter(|r| !r.positive) {
            let win = |i: usize| {
                2 * i64::from(a.scores[i] > b.scores[i]) + i64::from(a.scores[i] == b.scores[i])
            };
            delta += win(0) - win(1);
            pairs += 1;
        }
    }
    (pairs != 0).then(|| delta as f64 / (2. * pairs as f64))
}

// Three independent draws of one group from {A, B, C}. Ordered samples have
// equal probability. AAB, ABA and BAA share weights but are distinct draws.
fn enumerate(rows: &[Row], mut visit: impl FnMut([usize; 3], Option<f64>)) -> [usize; 4] {
    let ranks = [Ranks::new(rows, 0), Ranks::new(rows, 1)];
    let mut outcomes = [0; 4];
    for code in 0..27 {
        let draw = [code / 9, code / 3 % 3, code % 3];
        let mut weights = [0; 3];
        for i in draw {
            weights[i] += 1;
        }
        let d = gap(rows, &ranks, &weights);
        assert_eq!(d, direct(rows, &draw));
        visit(weights, d);
        outcomes[match d {
            Some(v) if v > 0. => 0,
            Some(v) if v < 0. => 2,
            Some(_) => 1,
            None => 3,
        }] += 1;
    }
    outcomes
}

fn unbalanced() -> [Row; 4] {
    [
        Row {
            group: 0,
            positive: true,
            scores: [0., -0.],
        },
        Row {
            group: 1,
            positive: false,
            scores: [-0., 1.],
        },
        Row {
            group: 1,
            positive: false,
            scores: [1., 1.],
        },
        Row {
            group: 2,
            positive: true,
            scores: [3., 2.],
        },
    ]
}

fn check(rows: &[Row; 6]) {
    let ranks = [Ranks::new(rows, 0), Ranks::new(rows, 1)];
    assert_eq!(gap(rows, &ranks, &[1, 1, 1]), Some(5. / 9.));
    assert_eq!(gap(rows, &ranks, &[0, 1, 1]), Some(1.));
    assert_eq!(gap(rows, &ranks, &[1, 0, 1]), Some(3. / 8.));
    assert_eq!(gap(rows, &ranks, &[1, 1, 0]), Some(1. / 4.));
    assert_eq!(gap(rows, &ranks, &[3, 0, 0]), Some(-0.5));
}

#[cfg(not(test))]
fn main() {
    use sklearn_rust::{
        Labels, Vector,
        metrics::{leave_one_group_out_roc_auc, roc_auc_score_with_sample_weight},
    };
    let rows = example();
    check(&rows);
    for data in [&rows[..], &unbalanced()[..]] {
        let y = Labels::from_iter(data.iter().map(|r| usize::from(r.positive)));
        let score = [0, 1].map(|j| Vector::from_iter(data.iter().map(|r| r.scores[j])));
        let groups: Vec<_> = data.iter().map(|r| r.group).collect();
        let loo = leave_one_group_out_roc_auc(&y, &score[0], &score[1], &groups).unwrap();
        if data.len() == 6 {
            assert!((loo.full.difference - 5. / 9.).abs() < 1e-14);
            assert_eq!(loo.omissions.len(), 3);
            for (r, d) in loo.omissions.iter().zip([1., 3. / 8., 1. / 4.]) {
                assert!((r.remaining.as_ref().unwrap().difference - d).abs() < 1e-14);
            }
        }
        let counts = enumerate(data, |w, d| {
            let weights = Vector::from_iter(data.iter().map(|r| w[r.group] as f64));
            let [a, b] = score
                .each_ref()
                .map(|p| roc_auc_score_with_sample_weight(&y, p, &weights));
            if let Some(expected) = d {
                assert!((a.unwrap() - b.unwrap() - expected).abs() < 1e-14);
            } else {
                assert!(a.is_err() && b.is_err());
            }
        });
        if data.len() == 6 {
            assert_eq!(counts, [23, 3, 1, 0]);
        } else {
            assert_eq!(counts[3], 9);
        }
        println!("{} rows, win/tie/loss/undefined = {counts:?}", data.len());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn all_deletions_positive_but_repetition_can_reverse_the_gap() {
        let rows = example();
        check(&rows);
        let mut hist = [0; 37];
        assert_eq!(
            enumerate(&rows, |_, d| {
                let index = (18. * d.unwrap()).round() as isize + 18;
                hist[index as usize] += 1;
            }),
            [23, 3, 1, 0]
        );
        let nonzero: Vec<_> = hist
            .into_iter()
            .enumerate()
            .filter(|&(_, n)| n > 0)
            .map(|(k, n)| (k as i32 - 18, n))
            .collect();
        assert_eq!(
            nonzero,
            [(-9, 1), (0, 3), (2, 3), (9, 3), (10, 6), (11, 3), (18, 8)]
        );
    }
    #[test]
    fn unequal_groups_and_signed_zero() {
        let rows = unbalanced();
        assert_eq!(enumerate(&rows, |_, _| {})[3], 9);
        let mut reversed = rows;
        reversed.reverse();
        let mut swapped = rows;
        for r in &mut swapped {
            r.scores.swap(0, 1);
        }
        let samples = |data: &[Row]| {
            let mut out = vec![];
            enumerate(data, |_, d| out.push(d));
            out
        };
        assert_eq!(samples(&rows), samples(&reversed));
        let opposite: Vec<_> = samples(&swapped)
            .into_iter()
            .map(|d| d.map(|v| -v))
            .collect();
        assert_eq!(samples(&rows), opposite);
    }
    #[test]
    fn identical_predictions_are_tied() {
        let mut rows = example();
        for r in &mut rows {
            r.scores[0] = r.scores[1];
        }
        assert_eq!(enumerate(&rows, |_, _| {}), [0, 27, 0, 0]);
    }
}
