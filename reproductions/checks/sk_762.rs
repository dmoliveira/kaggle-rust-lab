//! Dense positive-alpha Ridge. Compare with exact centered integer sums.
use sklearn_rust::{
    Matrix, Vector, array,
    linear_model::{Ridge, RidgeStats},
};

const B: f64 = (1_u64 << 52) as f64;

fn near(got: f64, want: f64) {
    assert!(
        (got - want).abs() < 1e-12,
        "saw {got:.17}, expected {want:.17}"
    );
}

fn slope(x: &[i64], y: &[i64], alpha: f64) -> f64 {
    // Clear the common denominator before converting to f64. The small
    // integer designs below are independent of the feature/target origins.
    let n = x.len() as i64;
    let sx: i64 = x.iter().sum();
    let sy: i64 = y.iter().sum();
    let sxx: i64 = x.iter().map(|&a| a * a).sum();
    let sxy: i64 = x.iter().zip(y).map(|(&a, &b)| a * b).sum();
    (n * sxy - sx * sy) as f64 / ((n * sxx - sx * sx) as f64 + n as f64 * alpha)
}

fn state(x: &[i64], y: &[i64], x0: f64, y0: f64) -> RidgeStats {
    let features = Matrix::from_shape_fn((x.len(), 1), |(i, _)| x0 + x[i] as f64);
    let targets = Vector::from_iter(y.iter().map(|&v| y0 + v as f64));
    RidgeStats::from_batch(&features, &targets).unwrap()
}

#[test]
fn reported_example() {
    let x = array![[B], [B + 1.]];
    let y = array![0., 1.];
    assert_eq!(x[[1, 0]] - x[[0, 0]], 1.);
    near(Ridge::new(0.5).fit(&x, &y).unwrap().coef[0], 0.5);
    near(
        RidgeStats::from_batch(&x, &y)
            .unwrap()
            .solve(0.5)
            .unwrap()
            .coef[0],
        0.5,
    );
}

#[test]
fn reversed_with_constant_column() {
    let x = array![[B + 1., 3.], [B, 3.]];
    for alpha in [0.125, 0.5, 1., 2., 16.] {
        let fit = Ridge::new(alpha).fit(&x, &array![1., 0.]).unwrap();
        near(fit.coef[0], 0.5 / (0.5 + alpha));
        near(fit.coef[1], 0.);
    }
}

#[test]
fn shifted_feature_and_target() {
    for (origin_x, origin_y) in [(B, B), (-B, -B), (B, -B), (-B, B)] {
        let sign_x = if origin_x < 0. { -1 } else { 1 };
        let sign_y = if origin_y < 0. { -1 } else { 1 };
        let x = [0, sign_x];
        let y = [0, sign_y];
        near(
            state(&x, &y, origin_x, origin_y).solve(0.5).unwrap().coef[0],
            slope(&x, &y, 0.5),
        );
    }
}

#[test]
fn response_only_partial_fit() {
    let mut a = state(&[0], &[0], 0., B);
    for i in [1., 2.] {
        a.partial_fit(&array![[i]], &array![B + i]).unwrap();
    }
    near(a.solve(0.5).unwrap().coef[0], 0.8);
}

#[test]
fn mean_needed_after_two_singletons() {
    let mut a = state(&[0], &[0], B, 0.);
    a.merge(&state(&[1], &[1], B, 0.)).unwrap();
    near(a.solve(0.5).unwrap().coef[0], 0.5);
    a.merge(&state(&[2], &[2], B, 0.)).unwrap();
    near(a.solve(0.5).unwrap().coef[0], 0.8);
}

#[test]
fn all_row_orders_and_boundaries() {
    let design = [0, 4, 1, 2];
    let response = [3, 7, 0, 5];
    let mut checked = 0;
    for i in 0..4 {
        for j in 0..4 {
            for k in 0..4 {
                if i == j || i == k || j == k {
                    continue;
                }
                let order = [i, j, k, 6 - i - j - k];
                let x = order.map(|t| design[t]);
                let y = order.map(|t| response[t]);
                for mask in 0..8 {
                    for (x0, y0) in [(0., 0.), (B, 0.), (0., B), (B, B)] {
                        let mut acc: Option<RidgeStats> = None;
                        let mut start = 0;
                        for end in 1..=4 {
                            if end < 4 && mask & (1 << (end - 1)) == 0 {
                                continue;
                            }
                            let next = state(&x[start..end], &y[start..end], x0, y0);
                            if let Some(r) = acc.as_mut() {
                                r.merge(&next).unwrap();
                            } else {
                                acc = Some(next);
                            }
                            start = end;
                        }
                        let stats = acc.unwrap();
                        assert_eq!(stats.count(), 4);
                        for alpha in [0.125, 0.5, 2.] {
                            near(stats.solve(alpha).unwrap().coef[0], slope(&x, &y, alpha));
                            checked += 1;
                        }
                    }
                }
            }
        }
    }
    assert_eq!(checked, 2304);
}

#[test]
fn parallel_and_short_last_shard() {
    let x: Vec<_> = (0..16_391).map(|i| i % 2).collect();
    let fit = state(&x, &x, B, 0.).solve(0.5).unwrap();
    near(fit.coef[0], slope(&x, &x, 0.5));
}

#[test]
fn intercept_when_representable() {
    let fit = state(&[0, 1], &[0, 1], B, 0.).solve(0.5).unwrap();
    assert_eq!(fit.intercept, -B * 0.5 + 0.25);
    near(fit.predict_one(&[B]).unwrap(), 0.25);
    near(fit.predict_one(&[B + 1.]).unwrap(), 0.75);
}

#[test]
fn ordinary_and_exact_midpoint() {
    for x0 in [0., 1., B / 2.] {
        near(
            state(&[0, 1], &[0, 1], x0, 0.).solve(0.5).unwrap().coef[0],
            0.5,
        );
    }
}

#[test]
fn already_rounded_input() {
    assert_eq!(2. * B, 2. * B + 1.);
    near(
        state(&[0, 1], &[0, 1], 2. * B, 0.).solve(0.5).unwrap().coef[0],
        0.,
    );
}

#[test]
fn unchanged_after_bad_shape() {
    let mut a = state(&[0], &[0], B, 0.);
    assert!(a.partial_fit(&array![[1., 2.]], &array![3.]).is_err());
    assert_eq!(a.count(), 1);
    a.merge(&state(&[1], &[1], B, 0.)).unwrap();
    near(a.solve(0.5).unwrap().coef[0], 0.5);
}

#[cfg(feature = "serde")]
#[test]
fn resume_after_json() {
    for (x0, y0) in [(B, 0.), (0., B), (B, B)] {
        let mut s = state(&[0], &[0], x0, y0);
        s.merge(&state(&[1], &[1], x0, y0)).unwrap();
        let encoded = serde_json::to_vec(&s).unwrap();
        let mut loaded: RidgeStats = serde_json::from_slice(&encoded).unwrap();
        loaded.merge(&state(&[2], &[2], x0, y0)).unwrap();
        near(loaded.solve(0.5).unwrap().coef[0], 0.8);
    }
}

#[cfg(feature = "serde")]
#[test]
fn old_json() {
    let old = serde_json::json!({"count":1,"mx":{"v":1,"dim":[1],"data":[B]},
        "my":0.,"gram":{"v":1,"dim":[1,1],"data":[0.]},
        "rhs":{"v":1,"dim":[1],"data":[0.]}});
    let mut s: RidgeStats = serde_json::from_value(old.clone()).unwrap();
    assert_eq!(serde_json::to_value(&s).unwrap(), old);
    s.merge(&state(&[1], &[1], B, 0.)).unwrap();
    near(s.solve(0.5).unwrap().coef[0], 0.5);
}

#[cfg(feature = "serde")]
#[test]
fn invalid_json_correction() {
    use serde_json::{from_value, json, to_value};
    for tail in [
        json!({"x":{"v":1,"dim":[2],"data":[0.,0.]},"y":0.}),
        json!({"x":{"v":1,"dim":[1],"data":[1.]},"y":0.}),
        json!({"x":{"v":1,"dim":[1],"data":[0.]},"y":1.}),
    ] {
        let mut saved = to_value(state(&[0], &[0], B, 0.)).unwrap();
        saved["tail"] = tail;
        assert!(from_value::<RidgeStats>(saved).is_err());
    }
}
