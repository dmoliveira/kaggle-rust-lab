//! Audit a fixed set of predictions. All inputs are invented.
//! Run with rustc --edition 2024 error_share.rs -o share && ./share
const ACTUAL: [i64; 5] = [0, 20, 30, 4, 1];
const FORECAST: [i64; 5] = [4, 23, 27, 5, 1];

// Return each row's share of a place. A tie at the boundary is split
// evenly across the tied rows, so the result is independent of input order.
fn weights(keys: &[i64; 5], k: usize) -> [f64; 5] {
    assert!((1..=keys.len()).contains(&k));
    let mut order = *keys;
    order.sort_unstable_by(|a, b| b.cmp(a));
    let cutoff = order[k - 1];
    let above = keys.iter().filter(|&&v| v > cutoff).count();
    let tied = keys.iter().filter(|&&v| v == cutoff).count();
    keys.map(|v| match v.cmp(&cutoff) {
        std::cmp::Ordering::Greater => 1.0,
        std::cmp::Ordering::Equal => (k - above) as f64 / tied as f64,
        std::cmp::Ordering::Less => 0.0,
    })
}

fn audit(actual: [i64; 5], forecast: [i64; 5], k: usize) -> [f64; 3] {
    let loss = std::array::from_fn(|i| (actual[i] - forecast[i]).pow(2));
    let total = loss.iter().sum::<i64>();
    assert!(total > 0, "a perfect forecast has no loss to apportion");
    let misses = weights(&loss, k);
    let values = weights(&actual, k);
    let share =
        |w: [f64; 5]| loss.iter().zip(w).map(|(e, v)| *e as f64 * v).sum::<f64>() / total as f64;
    let overlap = misses.iter().zip(values).map(|(&x, y)| x.min(y)).sum();
    [share(misses), share(values), overlap]
}

fn main() {
    println!("rows  largest misses   largest outcomes   overlap");
    for k in 1..=5 {
        let [m, v, o] = audit(ACTUAL, FORECAST, k);
        println!(
            "{k:>4}  {:>13.1}%  {:>16.1}%   {o:>5.1}",
            100. * m,
            100. * v
        );
    }
    assert_eq!(audit(ACTUAL, FORECAST, 2), [25. / 35., 18. / 35., 1.]);
}

#[test]
fn ties_preserve_mass_and_row_order_invariance() {
    assert_eq!(weights(&[16, 9, 9, 1, 0], 2), [1., 0.5, 0.5, 0., 0.]);
    for k in 1..=5 {
        let mut y = ACTUAL;
        let mut p = FORECAST;
        let expected = audit(y, p, k);
        for i in 0..5 {
            y.rotate_left(i);
            p.rotate_left(i);
            assert_eq!(audit(y, p, k), expected);
            assert_eq!(weights(&[1; 5], k).iter().sum::<f64>(), k as f64);
        }
    }
    assert_eq!(audit(ACTUAL, FORECAST, 5), [1., 1., 5.]);
}
