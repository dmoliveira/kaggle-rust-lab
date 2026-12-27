// Two fixed forecasts on four synthetic production runs, two items per run.
use sklearn_rust::{
    Labels, Vector,
    metrics::{roc_auc_score, roc_auc_score_with_sample_weight},
};
fn run(y: &Labels, s: &Vector, w: &Vector) -> f64 {
    let a = roc_auc_score_with_sample_weight(y, s, w).unwrap();
    let keep = || (0..y.len()).filter(|&i| w[i] > 0.);
    let kept_y = Labels::from_iter(keep().map(|i| y[i]));
    let kept_s = Vector::from_iter(keep().map(|i| s[i]));
    let b = roc_auc_score(&kept_y, &kept_s).unwrap();
    assert!((a - b).abs() < 1e-12);
    let (mut pairs, mut wins) = (0usize, 0.0);
    for i in keep().filter(|&i| y[i] == 1) {
        for j in keep().filter(|&j| y[j] == 0) {
            pairs += 1;
            wins += if s[i] == s[j] {
                0.5
            } else if s[i] > s[j] {
                1.0
            } else {
                0.0
            };
        }
    }
    assert!((a - wins / pairs as f64).abs() < 1e-12);
    a
}
fn main() {
    let y = Labels::from_vec(vec![0, 1, 0, 1, 0, 1, 0, 1]);
    let g = [7, 7, 9, 9, 16, 16, 21, 21];
    let a = Vector::from_vec(vec![3., 3., 3., 2., 7., 1., 2., 7.]);
    let b = Vector::from_vec(vec![8., 6., 3., 5., 7., 3., 7., 4.]);
    let delta = |w: &Vector| run(&y, &a, w) - run(&y, &b, w);
    let full = delta(&Vector::ones(8));
    assert_eq!(full, 0.15625);
    let worst = (0..8)
        .map(|i| {
            let mut w = Vector::ones(8);
            w[i] = 0.0;
            delta(&w)
        })
        .fold(f64::INFINITY, f64::min);
    assert_eq!(worst, 0.);
    println!("full={full:.6} minimum_after_one_row={worst:.6}");
    for (id, expected) in [(7, 1. / 18.), (9, 4. / 9.), (16, 5. / 18.), (21, -1. / 6.)] {
        let w = Vector::from_iter(g.map(|j| f64::from(i32::from(j != id))));
        let gap = delta(&w);
        assert!((gap - expected).abs() < 1e-12);
        println!("without_group={id} auc_a_minus_b={gap:.6}");
    }
    let one_class = Vector::from_iter(y.iter().map(|&k| k as f64));
    assert!(roc_auc_score_with_sample_weight(&y, &a, &one_class).is_err());
}
