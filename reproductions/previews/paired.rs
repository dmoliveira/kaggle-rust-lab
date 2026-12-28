//! Verify two merged APIs and two model-selection pitfalls on invented data only.
use sklearn_rust::{Vector, array, linear_model::GroupedRidge, metrics::PairedRegressionBootstrap};
use tabrivet::ordinal::{Scale, Weighting};

fn close(a: f64, b: f64) {
    assert!((a - b).abs() < 1e-12, "{a} vs {b}");
}

fn scale(weighting: Weighting) -> Scale {
    Scale {
        levels: vec![0., 1., 3., 7.],
        exceedance_columns: ["gt0", "gt1", "gt3"].map(String::from).to_vec(),
        weighting,
    }
}

// Enumerate every contiguous partition of three thresholds. Retain the ordered
// partition with minimum weighted squared distance from the raw probabilities.
fn best_partition(raw: [f64; 3], w: [f64; 3]) -> [f64; 3] {
    let mut best = (f64::INFINITY, raw);
    for mask in 0..4 {
        let mut left = 0;
        let mut q = raw;
        for j in 0..3 {
            if j == 2 || (mask & (1 << j)) != 0 {
                let den = w[left..=j].iter().sum::<f64>();
                let num = (left..=j).map(|i| raw[i] * w[i]).sum::<f64>();
                q[left..=j].fill(num / den);
                left = j + 1;
            }
        }
        if q[0] >= q[1] && q[1] >= q[2] {
            let cost = (0..3).map(|i| w[i] * (q[i] - raw[i]).powi(2)).sum::<f64>();
            if cost < best.0 {
                best = (cost, q);
            }
        }
    }
    best.1
}

fn ordinal() {
    let header = ["gt0", "gt1", "gt3"];
    let mut examined = 0;
    for (mode, weights, expected) in [
        (Weighting::Gaps, [1., 2., 4.], 4.5),
        (Weighting::Equal, [1.; 3], 3.9),
    ] {
        let spec = scale(mode);
        assert!(spec.bind(&["gt0", "gt3", "gt1"]).is_err());
        let decoder = spec.bind(&header).unwrap();
        close(decoder.decode(&[0.9, 0.2, 0.8]).unwrap().mean, expected);
        assert!(decoder.decode(&[0.2, f64::NAN, 0.]).is_err());
        for code in 0..729usize {
            let raw = std::array::from_fn(|i| ((code / 9usize.pow(i as u32)) % 9) as f64 / 8.);
            let oracle = best_partition(raw, weights);
            let o = decoder.decode(&raw).unwrap();
            for (a, b) in o.tails.iter().zip(oracle) {
                close(*a, b);
            }
            assert_eq!((o.tails.len(), o.masses.len()), (3, 4));
            assert!(o.masses.iter().all(|&m| m >= 0.));
            close(o.masses.iter().sum(), 1.);
            for i in 0..3 {
                close(o.masses[i + 1..].iter().sum(), oracle[i]);
            }
            close(o.mean, oracle[0] + 2. * oracle[1] + 4. * oracle[2]);
            if weights[1] == 2. {
                close(o.mean, raw[0] + 2. * raw[1] + 4. * raw[2]);
            }
            examined += 1;
        }
    }
    println!("Ordinal decoding agrees with all {examined} exhaustive projections.");
}

// The first threshold measures only the chance of exceeding zero. The
// deployed prediction is instead a mean over all four possible target levels.
fn choose_checkpoint() {
    let spec = scale(Weighting::Gaps);
    let decoder = spec.bind(&["gt0", "gt1", "gt3"]).unwrap();
    let metrics = |tails: [[f64; 3]; 4]| {
        let mut log_loss = 0.;
        let mut sum_sq = 0.;
        for (truth, row) in spec.levels.iter().zip(&tails) {
            assert!(row[0] >= row[1] && row[1] >= row[2]);
            let p_observed = if *truth > 0. { row[0] } else { 1. - row[0] };
            log_loss -= p_observed.ln();
            sum_sq += (truth - decoder.decode(row).unwrap().mean).powi(2);
        }
        (log_loss / 4., (sum_sq / 4.).sqrt())
    };
    let a = metrics([
        [0.01, 0., 0.],
        [0.99, 0.95, 0.90],
        [0.99, 0.05, 0.02],
        [0.99, 0.05, 0.02],
    ]);
    let b = metrics([
        [0.10, 0., 0.],
        [0.90, 0.05, 0.],
        [0.90, 0.90, 0.075],
        [0.90, 0.90, 0.90],
    ]);
    assert!(a.0 < b.0 && a.1 > b.1);
    println!("First-head log loss and decoded RMSE. A {a:.8?}, B {b:.8?}");
}

// Offsets use only training labels. With residual and group variances both
// one, a group with n rows shrinks its mean residual by n/(n+1).
fn conditional() {
    let x = array![[0.], [1.], [2.], [3.]];
    let y = array![0., 1., 5., 6.];
    let keys = [19, 19, 81, 81];
    let gls = GroupedRidge {
        alpha: 1.,
        residual_variance: 1.,
        shared_variance: 1.,
    };
    let fit = gls.fit(&x, &y, &keys).unwrap();
    let pop = fit.predict_one(&[4.]).unwrap();
    let residuals = &y - &fit.predict(&x).unwrap();
    let offset = |key: usize| {
        let rows = (0..4).filter(|&i| keys[i] == key);
        rows.clone().map(|i| residuals[i]).sum::<f64>() / (1 + rows.count()) as f64
    };
    let u = [offset(19), offset(81)];
    // Independently verify the stationary conditions of the joint penalized
    // least squares problem. Positive penalties make the solution unique.
    let e = &residuals - &array![u[0], u[0], u[1], u[1]];
    let slope = fit.predict_one(&[1.]).unwrap() - fit.predict_one(&[0.]).unwrap();
    close(e.sum(), 0.);
    close(e.dot(&x.column(0)), slope);
    close(e[0] + e[1], u[0]);
    close(e[2] + e[3], u[1]);
    close(pop, 6.25);
    close(pop + offset(19), 5.45);
    close(pop + offset(81), 7.05);
    close(pop + offset(22), 6.25);
    println!(
        "Same x=4. Group 19 {:.2}, group 81 {:.2}, new group {pop:.2}.",
        pop + u[0],
        pop + u[1]
    );
}

fn bootstrap() {
    let keys = [2, 17, 17, 17, 42000, 42000, 97, 97, 97, 97];
    let y = Vector::from_iter((0..10).map(|i| i as f64 - 5.));
    let before = &y + &array![6., -1., 1., -1., 2., -3., 1., -1., 1., -1.];
    let after = &y - &array![2., -2., 2., -2., 1.5, -2., 0., 0., 0., -3.];
    let study = PairedRegressionBootstrap::new(&y, &before, &after, &keys).unwrap();
    assert_eq!(study.groups(), &[2, 17, 97, 42000]);
    let direct = |positions: &[usize]| {
        let rows: Vec<_> = positions
            .iter()
            .flat_map(|&p| (0..keys.len()).filter(move |&i| keys[i] == [2, 17, 97, 42000][p]))
            .collect();
        let n = rows.len() as f64;
        let score = |pred: &Vector| {
            let errors = rows.iter().map(|&i| (pred[i] - y[i]).abs());
            let mae = errors.clone().sum::<f64>() / n;
            let rmse = (errors.map(|v| v * v).sum::<f64>() / n).sqrt();
            [mae, rmse]
        };
        let a = score(&before);
        let b = score(&after);
        [a[0] - b[0], a[1] - b[1]]
    };
    let observed = direct(&[0, 1, 2, 3]);
    close(study.observed().mae, observed[0]);
    close(study.observed().rmse, observed[1]);
    for (index, &key) in study.groups().iter().enumerate() {
        let rows: Vec<_> = (0..4).filter(|&i| i != index).collect();
        let drop = study.leave_one_out(key).unwrap();
        let d = direct(&rows);
        close(drop.mae, d[0]);
        close(drop.rmse, d[1]);
        if key == 2 {
            assert!(drop.mae < 0. && drop.rmse < 0.);
        }
    }
    let mut expected = vec![];
    let all = (0..256usize).map(|code| {
        let indexes: [usize; 4] = std::array::from_fn(|i| (code >> (2 * i)) & 3);
        expected.push(direct(&indexes));
        let mut counts = [0; 4];
        for i in indexes {
            counts[i] += 1;
        }
        counts
    });
    let report = study.resample(all).unwrap();
    assert_eq!(report.defined, 256);
    assert_eq!(report.joint, [[33, 0, 28], [4, 0, 0], [29, 0, 162]]);
    for (real, check) in report.draws().iter().zip(&expected) {
        close(real.mae, check[0]);
        close(real.rmse, check[1]);
    }
    for k in 0..2 {
        let mut sorted: Vec<_> = expected.iter().map(|a| a[k]).collect();
        sorted.sort_by(f64::total_cmp);
        for (rank, &v) in sorted.iter().enumerate() {
            let q = report.quantile((rank + 1) as f64 / 256.).unwrap();
            close([q.mae, q.rmse][k], v);
        }
    }
    assert!(study.difference(&[4, 1, 0, 0]).is_err());
    assert!(study.difference(&[1, 1, 2]).is_err());
    assert_eq!(
        study.sample(2000, 42).unwrap(),
        study.sample(2000, 42).unwrap()
    );
    println!("Paired errors agree on all 256 draws. Both improve together in 162.");
}

fn main() {
    ordinal();
    bootstrap();
    choose_checkpoint();
    conditional();
}
