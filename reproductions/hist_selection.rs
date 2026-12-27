// Completely synthetic. All arrays come from this seeded, fixed-width generator.
use sklearn_rust::{Labels, Matrix, ensemble::{HistBoostingOptions, HistGradientBoostingClassifier},
                   metrics::roc_auc_score};

fn main() {
    let mut state = 42u64;
    let mut uniform = || {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
        (state >> 32) as f64 / 4294967296.
    };
    let mut data = |n| {
        let x = Matrix::from_shape_fn((n, 5), |_| uniform() * 2. - 1.);
        let y = Labels::from_shape_fn(n, |i| usize::from(
            1.4*x[(i,0)] + 2.*x[(i,1)]*x[(i,2)] + 2.5*(uniform()-0.5) > 0.8));
        (x, y)
    };
    let (x, y) = data(900);
    let (xv, yv) = data(301);
    let clf = HistGradientBoostingClassifier { options: HistBoostingOptions {
        max_iter: 80, max_leaf_nodes: Some(7), min_samples_leaf: 12,
        max_bins: 32, learning_rate: 0.14, early_stopping: Some(false),
        random_state: 42, ..Default::default()
    }};
    let model = clf.fit(&x,&y).unwrap();
    assert_eq!(model.classes(), &[0, 1]);
    let final_proba = model.predict_proba(&xv).unwrap();
    let mut best_loss = (0, f64::INFINITY, 0.);
    let mut best_auc = (0, f64::INFINITY, 0.);
    let mut selected = None;
    for (k,p) in model.staged_predict_proba(xv.clone()).unwrap().enumerate() {
        let loss = -yv.iter().enumerate().map(|(i,&c)| p[(i,c)].ln()).sum::<f64>() / yv.len() as f64;
        let auc = roc_auc_score(&yv, &p.column(1).to_owned()).unwrap();
        let row = (k+1, loss, auc);
        if loss < best_loss.1 { best_loss = row; }
        if auc > best_auc.2 { best_auc = row; selected = Some(p.clone()); }
        if k+1 == model.n_iter() {
            assert_eq!(p, final_proba);
            println!("last {row:.9?}");
        }
    }
    println!("minimum loss {best_loss:.9?}\nmaximum AUC {best_auc:.9?}");
    assert_ne!(best_loss.0, best_auc.0);
    let mut replay = clf;
    replay.options.max_iter = best_auc.0;
    let pred = replay.fit(&x, &y).unwrap().predict_proba(&xv).unwrap();
    assert_eq!(pred, selected.unwrap());
    println!("same-row refit matches the chosen stage");
}
