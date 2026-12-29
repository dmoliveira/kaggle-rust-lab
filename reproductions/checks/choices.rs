//! Two exact checks for the field note "Four hits, a bigger archive".
//! Run with rustc --edition 2024 choices.rs && ./choices
use std::cmp::Reverse;

const FIXED: [[i32; 3]; 5] = [[3, 2, 1]; 5];
const RANKED: [[i32; 3]; 5] = [[3, 1, 2], [1, 3, 2], [1, 2, 3], [2, 2, 1], [1, 3, 2]];

#[derive(Debug, Default, PartialEq, Eq)]
struct Bill {
    size: u32,
    hits: u32,
    regret: [u32; 5],
}

fn bill(scores: &[[i32; 3]; 5], k: usize, last: u32) -> Bill {
    assert!((1..=3).contains(&k) && (19..=120).contains(&last));
    let costs = [
        [10, 11, 17],
        [6, 5, 12],
        [8, 9, 3],
        [4, 4, 8],
        [20, last, 19],
    ];
    let mut out = Bill::default();
    for (row, cost) in costs.iter().enumerate() {
        let mut actions = [0, 1, 2];
        // A score tie resolves by column before the actual cost is observed.
        actions.sort_unstable_by_key(|&j| (Reverse(scores[row][j]), j));
        let chosen = actions[..k].iter().map(|&j| cost[j]).min().unwrap();
        let best = *cost.iter().min().unwrap();
        out.size += chosen;
        out.hits += u32::from(chosen == best);
        out.regret[row] = chosen - best;
    }
    out
}

type Scores = [[i32; 4]; 3];
type Matrix = [[i32; 3]; 3];

// One win contributes two half-credits. Each fold starts with two positives.
fn credits(data: &Scores) -> Matrix {
    let mut table = [[0; 3]; 3];
    for (i, pos) in data.iter().enumerate() {
        for (j, neg) in data.iter().enumerate() {
            for x in &pos[..2] {
                for y in &neg[2..] {
                    table[i][j] += i32::from(x >= y) + i32::from(x > y);
                }
            }
        }
    }
    table
}

fn delta(shift: i32) -> Matrix {
    assert!((0..=4).contains(&shift));
    let old = credits(&[[4, 3, 2, 1], [8, 7, 6, 5], [12, 11, 10, 9]]);
    let offsets = |s| [4, 2, 3, 1].map(|v| v + s);
    let mut out = credits(&[[4, 3, 2, 1], offsets(shift), offsets(2 * shift)]);
    assert_eq!(old.iter().flatten().sum::<i32>(), 48);
    for (i, row) in out.iter_mut().enumerate() {
        for (j, entry) in row.iter_mut().enumerate() {
            *entry -= old[i][j];
        }
    }
    out
}

fn check_choices() {
    assert_eq!(
        bill(&FIXED, 1, 100),
        Bill {
            size: 48,
            hits: 2,
            regret: [0, 1, 5, 0, 1]
        }
    );
    assert_eq!(
        bill(&RANKED, 1, 100),
        Bill {
            size: 122,
            hits: 4,
            regret: [0, 0, 0, 0, 81]
        }
    );
    for last in 19..=120 {
        for k in 1..=3 {
            let a = bill(&FIXED, k, last);
            let b = bill(&RANKED, k, last);
            assert_eq!(a.size, [48, 27 + last.min(20), 41][k - 1]);
            assert_eq!(b.size, [22 + last, 41, 41][k - 1]);
            assert_eq!(a.hits, [2, 3 + u32::from(last == 19), 5][k - 1]);
            assert_eq!(b.hits, 5 - u32::from(last > 19 && k == 1));
            for c in [a, b] {
                assert_eq!(c.regret.iter().sum::<u32>() + 41, c.size);
            }
        }
    }
    // Force a predictive tie where consulting cost before sorting would improve the answer.
    let mut tie = RANKED;
    tie[4] = [1, 3, 3];
    assert_eq!(bill(&tie, 1, 100).regret[4], 81);
}

fn check_pairs() {
    assert_eq!(delta(0), [[0, 7, 7], [-1, -2, 6], [-1, -2, -2]]);
    for (shift, total) in [12, 7, 1, -2, -4].into_iter().enumerate() {
        let d = delta(shift as i32);
        assert_eq!([d[0][0], d[1][1], d[2][2]], [0, -2, -2]);
        let mut between = 0;
        for (i, row) in d.iter().enumerate() {
            for (j, x) in row.iter().enumerate() {
                if i != j {
                    between += x;
                }
            }
        }
        assert_eq!(between - 4, total);
        assert_eq!(d.iter().flatten().sum::<i32>(), total);
    }
}

fn main() {
    check_choices();
    check_pairs();
    for k in 1..=3 {
        println!(
            "k={k}  fixed {:?}  ranked {:?}",
            bill(&FIXED, k, 100),
            bill(&RANKED, k, 100)
        );
    }
    for s in 0..=4 {
        let all = delta(s).iter().flatten().sum::<i32>();
        println!(
            "shift={s}  within -4/24  across {}/48  pooled {all}/72",
            all + 4
        );
    }
    println!("Verified 306 budgets and sizes plus 5 fold comparisons.");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compare_full_costs() {
        check_choices();
    }

    #[test]
    fn reconcile_pair_credits() {
        check_pairs();
    }
}
