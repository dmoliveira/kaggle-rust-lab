//! Guard the model's units, held-out scope and finite arithmetic.
use sklearn_rust::{
    Array2, Axis, Labels, Matrix, Vector, array,
    preprocessing::{TargetEncoder, TargetType},
};

fn continuous(smooth: Option<f64>) -> TargetEncoder<usize> {
    TargetEncoder {
        target_type: TargetType::Continuous,
        smooth,
        ..Default::default()
    }
}
fn near(a: f64, b: f64) {
    assert!(
        a.is_finite() && b.is_finite() && (a - b).abs() <= 3e-12 * (1. + b.abs()),
        "observed {a}, reference {b}"
    );
}
fn check_constant(k: i32, smooth: Option<f64>) {
    let scale = 2f64.powi(k);
    let x = array![[1], [1], [2], [2], [1], [1], [2], [2]];
    let y = array![0., 0., 1., 1., 0., 0., 1., 1.] * scale;
    for ids in [
        array![0, 0, 0, 0, 1, 1, 1, 1],
        array![1, 1, 1, 1, 0, 0, 0, 0],
        array![1, 0, 0, 1, 0, 1, 1, 0],
    ] {
        let (map, z) = continuous(smooth)
            .fit_transform_with_folds(&x, &y, &ids)
            .unwrap();
        for m in [
            z,
            map.transform(&x).unwrap(),
            continuous(smooth)
                .fit(&x, &y)
                .unwrap()
                .transform(&x)
                .unwrap(),
        ] {
            for (row, target) in m.column(0).iter().zip(&y) {
                near(*row / scale, *target / scale)
            }
        }
    }
}
#[test]
fn issue_nan() {
    check_constant(-537, None)
}
#[test]
fn silent_prior() {
    check_constant(-538, None)
}
#[test]
fn explicit_zero() {
    check_constant(-537, Some(0.))
}
#[test]
fn sweep_scales() {
    for k in [
        -1018, -910, -768, -610, -542, -540, -539, -535, -513, -480, -451, -450, -449, -40, 0, 20,
        160,
    ] {
        check_constant(k, None)
    }
}
#[test]
fn variance_weighted_nonconstant() {
    // In each training complement the target mean is 1/4, variance 3/16.
    // For category 0 the two-row mean is 1/2, variance 1/4. The weight is 3/5.
    let x = array![[0], [0], [1], [1], [0], [0], [1], [1]];
    let f = array![0, 0, 0, 0, 1, 1, 1, 1];
    for k in [0, -536, -537, -538, -971] {
        let s = 2f64.powi(k);
        let y = array![0., 1., 0., 0., 0., 1., 0., 0.] * s;
        let (model, z) = continuous(None)
            .fit_transform_with_folds(&x, &y, &f)
            .unwrap();
        let p = model.transform(&array![[0], [1], [2]]).unwrap();
        near(z[[0, 0]] / s, 0.4);
        near(z[[2, 0]] / s, 0.0);
        near(p[[0, 0]] / s, 0.4375);
        near(p[[1, 0]] / s, 0.);
        near(p[[2, 0]] / s, 0.25);
    }
}
fn columns(x: &Array2<usize>, y: &Vector, f: &Labels, smooth: Option<f64>) -> [Matrix; 2] {
    let (m, z) = continuous(smooth)
        .fit_transform_with_folds(x, y, f)
        .unwrap();
    [z, m.transform(x).unwrap()]
}
#[test]
fn changing_holdout_does_not_change_its_encoding() {
    let x = Array2::from_shape_fn((90, 3), |(i, j)| i % (4 + 5 * j));
    let f = Labels::from_shape_fn(90, |i| i % 3);
    let y = Vector::from_shape_fn(90, |i| ((i * 7) % 11) as f64 - 5.);
    let s = 2f64.powi(-600);
    for smooth in [None, Some(0.), Some(3.5)] {
        let reference = columns(&x, &y, &f, smooth);
        for k in 0..3 {
            let mut tiny = &y * s;
            for i in 0..90 {
                if f[i] == k {
                    tiny[i] = if i % 2 == 0 { 1e120 } else { -1e120 }
                }
            }
            let observed = columns(&x, &tiny, &f, smooth);
            for i in 0..90 {
                if f[i] == k {
                    for j in 0..3 {
                        near(observed[0][[i, j]] / s, reference[0][[i, j]])
                    }
                }
            }
        }
    }
}
#[test]
fn complete_refits_across_multiple_features() {
    let x = Array2::from_shape_fn((93, 3), |(i, j)| i % (7 + j * 11));
    let f = Labels::from_shape_fn(93, |i| i % 5);
    let y = Vector::from_shape_fn(93, |i| ((i * 11) % 19) as f64 - 8.);
    let ordinary = columns(&x, &y, &f, None);
    for k in [-985, -603, -535, -449, 0, 80] {
        let s = 2f64.powi(k);
        let result = columns(&x, &(&y * s), &f, None);
        for (r, w) in result.iter().zip(&ordinary) {
            for (&a, &b) in r.iter().zip(w) {
                near(a / s, b)
            }
        }
        for held in 0..5 {
            let (train, test): (Vec<_>, Vec<_>) = (0..93).partition(|&i| f[i] != held);
            let other = continuous(None)
                .fit(&x.select(Axis(0), &train), &y.select(Axis(0), &train))
                .unwrap()
                .transform(&x.select(Axis(0), &test))
                .unwrap();
            for (&a, &b) in result[0].select(Axis(0), &test).iter().zip(&other) {
                near(a / s, b)
            }
        }
    }
}
#[test]
fn constant_prior_and_unseen() {
    let x = array![[0], [1], [0], [1]];
    let s = 2f64.powi(-555);
    for c in [0., s, -s] {
        let y = Vector::from_elem(4, c);
        let (fit, z) = continuous(None)
            .fit_transform_with_folds(&x, &y, &array![0, 1, 1, 0])
            .unwrap();
        assert_eq!(z, Matrix::from_elem((4, 1), c));
        assert_eq!(fit.transform(&array![[5]]).unwrap()[[0, 0]], c);
    }
}
#[test]
fn missing_level() {
    let x = array![[f64::NAN], [1.], [f64::NAN], [1.]];
    let cfg = TargetEncoder {
        target_type: TargetType::Continuous,
        ..Default::default()
    };
    let s = 2f64.powi(-600);
    let (map, z) = cfg
        .fit_transform_with_folds(&x, &array![s, 0., s, 0.], &array![0, 0, 1, 1])
        .unwrap();
    near(z[[0, 0]] / s, 1.);
    let out = map.transform(&array![[f64::NAN], [2.]]).unwrap();
    near(out[[0, 0]] / s, 1.);
    near(out[[1, 0]] / s, 0.5);
}
#[test]
fn binary_labels_unchanged() {
    let x = array![[0], [0], [1], [1], [0], [0], [1], [1]];
    let y = array![0., 0., 1., 1., 0., 0., 1., 1.];
    let f = array![0, 0, 0, 0, 1, 1, 1, 1];
    let cfg = TargetEncoder {
        target_type: TargetType::Binary,
        ..Default::default()
    };
    let (m, t) = cfg.fit_transform_with_folds(&x, &y, &f).unwrap();
    assert_eq!(t.column(0), y);
    assert_eq!(m.transform(&x).unwrap().column(0), y);
}
