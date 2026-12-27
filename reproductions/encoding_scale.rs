// Synthetic continuous response. Both folds contain both levels twice.
use sklearn_rust::{
    array,
    preprocessing::{TargetEncoder, TargetType},
};
fn main() {
    let x = array![["a"], ["a"], ["b"], ["b"], ["a"], ["a"], ["b"], ["b"]];
    let y = array![0., 0., 1., 1., 0., 0., 1., 1.];
    let folds = array![0, 0, 0, 0, 1, 1, 1, 1];
    for (k, smooth) in [
        (0, None),
        (-536, None),
        (-537, None),
        (-538, None),
        (-537, Some(0.)),
    ] {
        let scale = 2f64.powi(k);
        assert!(scale.is_normal());
        let cfg = TargetEncoder {
            target_type: TargetType::Continuous,
            smooth,
            ..Default::default()
        };
        let (map, train) = cfg
            .fit_transform_with_folds(&x, &(&y * scale), &folds)
            .unwrap();
        let query = map.transform(&x).unwrap();
        let check = |values: &sklearn_rust::Matrix| {
            let column = values.column(0);
            let nans = column.iter().filter(|v| v.is_nan()).count();
            let mismatch = column
                .iter()
                .zip(&y)
                .filter(|(p, t)| **p / scale != **t)
                .count();
            (nans, mismatch)
        };
        let a = check(&train);
        let b = check(&query);
        if k >= -536 || smooth.is_some() {
            assert_eq!((a, b), ((0, 0), (0, 0)));
        }
        println!(
            "k={k} smooth={smooth:?} train_nan={} query_nan={} train_wrong={} query_wrong={}",
            a.0, b.0, a.1, b.1
        );
    }
}
