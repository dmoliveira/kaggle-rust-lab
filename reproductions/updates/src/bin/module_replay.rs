//! Small numerical contracts for proposed modules. All inputs are synthetic.
//! Each check pairs existing Rust APIs with a transparent reference calculation.
use sklearn_rust::{array, linear_model::Ridge};
use tabrivet::{Metrics, WeightedScores};

fn close(a: f64, b: f64) {
    assert!((a - b).abs() < 1e-10, "expected {b}, got {a}");
}

fn grouped_ridge() {
    // Repeated readings from two test benches. Use one random intercept per bench.
    let x = array![[0.], [1.], [2.], [3.]];
    let y = array![0., 1., 5., 6.];
    let ridge = Ridge::new(1.);
    let plain = ridge.fit(&x, &y).unwrap();
    let equal = ridge
        .fit_with_sample_weight(&x, &y, &array![1., 1., 1., 1.])
        .unwrap();
    close(plain.coef[0], 11. / 6.);
    close(equal.coef[0], plain.coef[0]);

    // Each covariance block is I + 11'. Its inverse preserves deviations
    // from the block mean and divides the mean by three. The equal block
    // sizes imply that weighted centering still uses the global means.
    let mut product = 0.;
    let mut square = 0.;
    for i in [0, 2] {
        let mx = 0.5 * (x[[i, 0]] + x[[i + 1, 0]]);
        let my = 0.5 * (y[i] + y[i + 1]);
        for j in [i, i + 1] {
            product += (x[[j, 0]] - mx) * (y[j] - my) + (mx - 1.5) * (my - 3.) / 3.;
            square += (x[[j, 0]] - mx).powi(2) + (mx - 1.5).powi(2) / 3.;
        }
    }
    let slope = product / (square + 1.);
    let bias = 3. - 1.5 * slope;
    close(slope, 1.3);
    close(bias, 1.05);
    // Check the penalized normal equations in original row order.
    let err = (0..4)
        .map(|j| y[j] - bias - slope * x[[j, 0]])
        .collect::<Vec<_>>();
    let precision_err = (0..4)
        .map(|j| (2. * err[j] - err[j ^ 1]) / 3.)
        .collect::<Vec<_>>();
    close(precision_err.iter().sum(), 0.);
    close((0..4).map(|j| x[[j, 0]] * precision_err[j]).sum(), slope);
    println!(
        "Ridge slope {:.9}, grouped reference slope {slope:.9}, intercept {bias:.9}",
        plain.coef[0]
    );
}

#[derive(Clone, Copy)]
struct Watch {
    time: u16,
    failed: bool,
}

impl Watch {
    // A sensor is observed through its last complete week, including the endpoint.
    fn by(self, end: u16) -> Option<usize> {
        if self.failed && self.time <= end {
            Some(1)
        } else if self.time >= end {
            Some(0)
        } else {
            None
        }
    }

    // Conditional failure in (start, end], given the sensor was working at start.
    fn interval(self, start: u16, end: u16) -> Option<usize> {
        assert!(start < end);
        (self.time > start).then(|| self.by(end)).flatten()
    }
}

const END: [u16; 3] = [2, 5, 9];

fn devices() -> [Watch; 6] {
    [
        (2, true),
        (3, true),
        (9, true),
        (4, false),
        (5, false),
        (9, false),
    ]
    .map(|(time, failed)| Watch { time, failed })
}

fn risk_sets() {
    let mut survival = 1.;
    let mut start = 0;
    let mut counts = Vec::new();
    let mut curve = Vec::new();
    for end in END {
        let known = devices()
            .into_iter()
            .filter_map(|d| d.interval(start, end))
            .collect::<Vec<_>>();
        let failures: usize = known.iter().sum();
        assert!(!known.is_empty());
        let hazard = failures as f64 / known.len() as f64;
        survival *= 1. - hazard;
        counts.push((known.len(), failures));
        curve.push(survival);
        start = end;
    }
    assert_eq!(counts, [(6, 1), (4, 1), (2, 1)]);
    for (s, truth) in curve.iter().zip([5. / 6., 5. / 8., 5. / 16.]) {
        close(*s, truth);
    }
    let [first, _, _, partial, boundary, _] = devices();
    assert_eq!(first.interval(2, 5), None);
    assert_eq!(partial.interval(2, 5), None);
    assert_eq!(boundary.interval(2, 5), Some(0));
    assert_eq!(boundary.interval(5, 9), None);
    println!("At-risk rows and failures {counts:?}, survival {curve:?}");
}

fn masked_outcomes() {
    // Fixed predictions for failure by each horizon. Only known labels contribute.
    let p: [f64; 3] = [0.2, 0.4, 0.6];
    let mut support = [0; 3];
    let mut positive = [0; 3];
    let mut scores = WeightedScores::classification(2).unwrap();
    for device in devices() {
        for (j, end) in END.into_iter().enumerate() {
            if let Some(label) = device.by(end) {
                scores
                    .push_probabilities(label, &[1. - p[j], p[j]], 1.)
                    .unwrap();
                support[j] += 1;
                positive[j] += label;
            }
        }
    }
    assert_eq!(support, [6, 5, 4]);
    assert_eq!(positive, [1, 2, 3]);
    let bce =
        |n: usize, pos: usize, q: f64| -(pos as f64 * q.ln() + (n - pos) as f64 * (-q).ln_1p());
    let expected = (bce(6, 1, p[0]) + bce(5, 2, p[1]) + bce(4, 3, p[2])) / 15.;
    let Metrics::Classification { log_loss, .. } = scores.finish().unwrap().metrics else {
        unreachable!()
    };
    close(log_loss, expected);
    let zero_filled = (15. * expected + bce(1, 0, p[1]) + bce(2, 0, p[2])) / 18.;
    assert!(zero_filled > expected);
    println!(
        "Known labels {support:?}, positives {positive:?}, masked loss {expected:.9}, zero-filled {zero_filled:.9}"
    );
}

fn main() {
    grouped_ridge();
    risk_sets();
    masked_outcomes();
}
