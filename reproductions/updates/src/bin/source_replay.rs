//! Two separate problems that arise with a known reference and a mixed sample.
//! This uses synthetic observations only. No hidden classes are used to score provenance.
use sklearn_rust::{
    Axis, Labels, Matrix, Vector, metrics::roc_auc_score, neighbors::KNeighborsClassifier,
};
use tabrivet::{Metrics, WeightedScores};

fn close(a: f64, b: f64) {
    assert!((a - b).abs() <= 1e-9, "{a} != {b}");
}

// Origin 1 means a certified item. Origin 0 means an item from the general pool.
// Either origin can contain positive items. Each item has two readings.
fn origin_auc() -> [f64; 3] {
    let origin = [0, 1, 0, 1, 1, 0, 1, 0];
    let x = Matrix::from_shape_fn((16, 1), |(i, _)| {
        10. * (i / 4) as f64 + 0.2 * (i / 2 % 2) as f64 + 0.01 * (i % 2) as f64
    });
    let y = Labels::from_shape_fn(16, |i| origin[i / 2]);
    let group = |i: usize| i / 2;
    let mut results = [0.; 3];
    for (mode, value) in results.iter_mut().enumerate() {
        let fold = |i: usize| if mode == 2 { group(i) % 2 } else { i % 2 };
        let mut scores = Vector::from_elem(16, f64::NAN);
        for k in 0..2 {
            let train: Vec<_> = (0..16).filter(|&i| mode == 0 || fold(i) != k).collect();
            let test: Vec<_> = (0..16).filter(|&i| fold(i) == k).collect();
            let overlap = test
                .iter()
                .filter(|&&i| train.iter().any(|&j| group(i) == group(j)))
                .count();
            assert_eq!(overlap, if mode == 2 { 0 } else { 8 });
            let est = KNeighborsClassifier::new().with_n_neighbors(1);
            let model = est
                .fit(&x.select(Axis(0), &train), &y.select(Axis(0), &train))
                .unwrap();
            assert_eq!(model.classes(), [0, 1]);
            let p = model.predict_proba(&x.select(Axis(0), &test)).unwrap();
            for (row, &i) in test.iter().enumerate() {
                assert!(scores[i].is_nan());
                scores[i] = p[[row, 1]];
            }
        }
        *value = roc_auc_score(&y, &scores).unwrap();
    }
    results
}

fn softplus(z: f64) -> f64 {
    z.max(0.) + (-z.abs()).exp().ln_1p()
}
fn sigmoid(z: f64) -> f64 {
    (-softplus(-z)).exp()
}

fn mean_loss(logits: &[f64], positive: bool) -> f64 {
    logits
        .iter()
        .map(|&v| softplus(if positive { -v } else { v }))
        .sum::<f64>()
        / logits.len() as f64
}

// The clipped empirical objective only. This is distinct from applying a
// corrective optimizer step when an empirical negative risk drops below zero.
fn objective(p: &[f64], u: &[f64], prior: f64) -> Option<(f64, f64, Vec<f64>)> {
    if p.is_empty()
        || u.is_empty()
        || !(0. < prior && prior < 1.)
        || !p.iter().chain(u).all(|z| z.is_finite())
    {
        return None;
    }
    let correction = mean_loss(u, false) - prior * mean_loss(p, false);
    let loss = prior * mean_loss(p, true) + correction.max(0.);
    // Take the inactive subgradient exactly at zero.
    let active = if correction > 0. { 1. } else { 0. };
    let grad = p
        .iter()
        .map(|&v| prior * ((1. - active) * sigmoid(v) - 1.) / p.len() as f64)
        .chain(u.iter().map(|&v| active * sigmoid(v) / u.len() as f64))
        .collect();
    Some((loss, correction, grad))
}

fn reference(p: &[f64], u: &[f64], prior: f64) -> f64 {
    let bce = |rows: &[f64], label: usize| {
        let mut meter = WeightedScores::classification(2).unwrap();
        for &z in rows {
            let v = sigmoid(z);
            meter.push_probabilities(label, &[1. - v, v], 1.).unwrap();
        }
        let Metrics::Classification { log_loss, .. } = meter.finish().unwrap().metrics else {
            unreachable!()
        };
        log_loss
    };
    prior * bce(p, 1) + (bce(u, 0) - prior * bce(p, 0)).max(0.)
}

fn check_gradient(p: &[f64], u: &[f64]) {
    let (loss, r, grad) = objective(p, u, 0.5).unwrap();
    assert!(r.abs() > 1e-3);
    close(loss, reference(p, u, 0.5));
    let values: Vec<_> = p.iter().chain(u).copied().collect();
    for (j, g) in grad.iter().enumerate() {
        let at = |delta: f64| {
            let mut tmp = values.clone();
            tmp[j] += delta;
            objective(&tmp[..p.len()], &tmp[p.len()..], 0.5).unwrap().0
        };
        let h = 1e-5;
        close(*g, (at(h) - at(-h)) / (2. * h));
    }
}

fn risk_example() -> [f64; 3] {
    // Construct the mixture to make the supervised risks independently checkable.
    let p = [2., 4.];
    let u = [-1., -3., 2., 4.];
    let joint = objective(&p, &u, 0.5).unwrap().0;
    let oracle = 0.5 * (mean_loss(&p, true) + mean_loss(&u[..2], false));
    let naive = 0.5 * (mean_loss(&p, true) + mean_loss(&u, false));
    close(joint, oracle);
    let left = objective(&p[..1], &u[..2], 0.5).unwrap();
    let right = objective(&p[1..], &u[2..], 0.5).unwrap();
    assert!(left.1 < 0. && right.1 > 0.);
    let independent = (left.0 + right.0) / 2.;
    assert!(joint < independent && independent < naive);
    check_gradient(&p, &u);
    check_gradient(&p[..1], &u[..2]);
    check_gradient(&p[1..], &u[2..]);
    [joint, independent, naive]
}

fn checks() {
    let aucs = origin_auc();
    assert_eq!(aucs, [1., 1., 0.]);
    let [joint, separate, naive] = risk_example();
    for prior in [f64::NAN, -0.1, 0., 1., 1.1] {
        assert!(objective(&[1.], &[1.], prior).is_none());
    }
    for bad in [&[][..], &[f64::NAN], &[f64::INFINITY]] {
        assert!(objective(bad, &[0.], 0.5).is_none() && objective(&[0.], bad, 0.5).is_none());
    }
    let (v, _, g) = objective(&[1000., -1000.], &[-1000., 1000.], 0.5).unwrap();
    assert!(v.is_finite() && g.iter().all(|v| v.is_finite()));
    let (_, zero, d) = objective(&[0.], &[-1000., 0.], 0.5).unwrap();
    assert_eq!(zero, 0.);
    assert_eq!(d, [-0.25, 0., 0.]);
    println!("Origin AUROC on training rows, row folds and item folds = {aucs:?}");
    println!(
        "Risk after pooling {joint:.9}, clipping each shard {separate:.9}, treating mixed as negative {naive:.9}"
    );
}
fn main() {
    checks();
}
#[test]
fn examples() {
    checks();
}
