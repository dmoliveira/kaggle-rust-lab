//! Two synthetic tests of information flow through two-stage predictors.
use sklearn_rust::{
    Matrix, Vector,
    ensemble::{StackingRegressor, Trainer},
    model_selection::group_k_fold,
};
use std::{cell::RefCell, rc::Rc};
use tabrivet::data::GroupFolds;

// Diagnostic probe. If a reading has an identical twin, copy its target.
fn twin_probe() -> Trainer<f64> {
    Box::new(|x, y| {
        let lookup: Vec<_> = x.column(0).iter().copied().zip(y.iter().copied()).collect();
        Ok(Box::new(move |q| {
            Ok(q.column(0).mapv(|v| {
                lookup
                    .iter()
                    .find(|(key, _)| v == *key)
                    .map_or(0., |pair| pair.1)
            }))
        }))
    })
}

fn repeated_readings() {
    let g = [0, 1, 2, 3, 0, 1, 2, 3];
    let x = Matrix::from_shape_fn((8, 1), |(i, _)| (g[i] as f64 + 0.5) / 4.);
    let y = Vector::from_vec(vec![-1., 1., 1., -1., -1., 1., 1., -1.]);
    let seen = Rc::new(RefCell::new(Matrix::zeros((0, 0))));
    let captured = Rc::clone(&seen);
    let fit = StackingRegressor {
        folds: 2,
        base: vec![twin_probe()],
        final_estimator: Box::new(move |z, _| {
            *captured.borrow_mut() = z.clone();
            Ok(Box::new(|query| Ok(query.column(0).to_owned())))
        }),
    }
    .fit(&x, &y)
    .unwrap();
    let meta = seen.borrow();
    assert_eq!(meta.dim(), (8, 1));
    assert_eq!(meta.column(0), y);
    assert_eq!(fit.predict(&x).unwrap(), y);

    // Only change the partition. Restore the input order before comparison.
    let mut check = [0_u8; 8];
    let mut held = Vector::zeros(8);
    let take = |ids: &[usize]| Matrix::from_shape_fn((ids.len(), 1), |(j, _)| x[[ids[j], 0]]);
    for s in group_k_fold(&g, 2, 71).unwrap() {
        assert!(
            s.train
                .iter()
                .all(|i| s.test.iter().all(|j| g[*i] != g[*j]))
        );
        let train = take(&s.train);
        let response = Vector::from_iter(s.train.iter().map(|i| y[*i]));
        let predict = twin_probe()(&train, &response).unwrap();
        let predictions = predict(&take(&s.test)).unwrap();
        for (&i, v) in s.test.iter().zip(predictions) {
            held[i] = v;
            check[i] += 1;
        }
    }
    assert_eq!(check, [1; 8]);
    assert_eq!(held, Vector::zeros(8));
    let rmse = |v: &Vector| ((v - &y).mapv(|r| r * r).sum() / y.len() as f64).sqrt();
    assert_eq!(rmse(&meta.column(0).to_owned()), 0.);
    assert_eq!(rmse(&held), 1.);
    println!("Repeated readings. Row splits RMSE 0. Group splits RMSE 1.");
}

// Train a constant mean on every fold except the one being scored.
// Return only features that a second model would use in outer training.
fn train_features(y: &[f64], domain: usize) -> ([f64; 4], usize) {
    let plan = GroupFolds::from_counts((0..domain).map(|g| (g, 2)), domain, 17).unwrap();
    let mut crossed = 0;
    let mut features = [0.; 4];
    for (j, value) in features.iter_mut().enumerate() {
        let fold = plan.fold(&j).unwrap();
        let train = (0..domain)
            .filter(|i| plan.fold(i).unwrap() != fold)
            .collect::<Vec<_>>();
        assert!(!train.contains(&j));
        crossed += train.iter().filter(|&&i| i >= 4).count();
        *value = train.iter().map(|&i| y[i] * 2.).sum::<f64>() / (2 * train.len()) as f64;
    }
    (features, crossed)
}

fn indirect_exposure() {
    let before = [0., 1., 2., 3., 4., 5.];
    let mut after = before;
    after[4] += 10.;
    after[5] += 10.;
    let (all, crossed) = train_features(&before, 6);
    let (inner, clean) = train_features(&before, 4);
    assert_eq!((crossed, clean), (8, 0));
    assert_eq!(all, [3., 2.8, 2.6, 2.4]);
    assert_eq!(inner, [2., 5. / 3., 4. / 3., 1.]);
    assert_eq!(inner, train_features(&after, 4).0);
    for (a, b) in all.iter().zip(train_features(&after, 6).0) {
        assert!((b - a - 4.).abs() < 1e-12);
    }
    // The outer test features are produced by refitting on groups 0 through 3.
    assert_eq!(before[..4].iter().sum::<f64>() / 4., 1.5);
    assert_eq!(before[..4], after[..4]);
    println!("Changing two held-out labels by +10. Global feature change +4. Nested change 0.");
}

fn main() {
    repeated_readings();
    indirect_exposure();
}
