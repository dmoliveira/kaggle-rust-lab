use std::{
    fs,
    path::Path,
    time::{SystemTime, UNIX_EPOCH},
};
use tabrivet::{Config, Predictor, Schema, TargetScaling, Task, device::Backend, train};

fn check(root: &Path) {
    // A positive amount and its log1p representation are different units.
    // The CSV deliberately names the transformed column "target" in both cases.
    let file = root.join("fit.csv");
    let stop = root.join("valid.csv");
    let mut rows = String::from("x,target\n");
    for i in 0..60 {
        let amount = [9_f64, 99., 999.][i % 3];
        rows.push_str(&format!("{},{}\n", i % 3, amount.ln_1p()));
    }
    fs::write(&file, &rows).unwrap();
    fs::write(
        &stop,
        rows.lines().take(7).collect::<Vec<_>>().join("\n") + "\n",
    )
    .unwrap();
    let query = root.join("query.csv");
    fs::write(&query, "x\n0\n1\n2\n").unwrap();
    for (i, scale) in [TargetScaling::Standard, TargetScaling::Robust]
        .into_iter()
        .enumerate()
    {
        let mut schema = Schema::new(Task::Regression, "target", vec!["x".into()]);
        schema.target_scaling = scale;
        let mut c = Config::new(schema, &file, &stop);
        c.training.threads = 1;
        c.training.batch_size = 12;
        c.training.epochs = 12;
        c.training.seed = 12;
        c.training.checkpoint_epochs = 20;
        let report = train::train(
            &c,
            &root.join(format!("run{i}")),
            None,
            train::Options::default(),
        )
        .unwrap();
        let best = report.best_model.unwrap();
        let mut first = None;
        for batch in [1, 3] {
            let model = Predictor::load(&best, Backend::Cpu)
                .unwrap()
                .with_threads(1)
                .unwrap();
            let out = root.join(format!("out{i}-{batch}.csv"));
            assert_eq!(model.predict_csv(&query, &out, batch).unwrap(), 3);
            let text = fs::read_to_string(&out).unwrap();
            let pred: Vec<f64> = text
                .lines()
                .skip(1)
                .map(|v| v.split(',').last().unwrap().parse().unwrap())
                .collect();
            assert_eq!(pred.len(), 3);
            assert!(pred.iter().all(|x| x.is_finite() && *x > 0. && *x < 9.));
            if let Some(v) = first.as_ref() {
                assert_eq!(v, &pred);
            }
            first = Some(pred);
        }
        let log_values = first.unwrap();
        let amounts: Vec<_> = log_values.iter().map(|x| x.exp_m1()).collect();
        assert!(
            log_values
                .iter()
                .zip(&amounts)
                .all(|(x, y)| (*x - y.ln_1p()).abs() < 1e-12 && *x != *y)
        );
        println!(
            "{scale:?} restored_batches_match=true csv_midpoint={:.4} external_expm1={:.4}",
            log_values[1], amounts[1]
        );
    }
    let a = 9_f64.ln_1p();
    let b = 99_f64.ln_1p();
    println!(
        "mean_of_amounts={:.4} inverse_of_mean_log={:.4}",
        (a.exp_m1() + b.exp_m1()) / 2.,
        ((a + b) / 2.).exp_m1()
    );
}
fn main() {
    let tag = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let root = std::env::temp_dir().join(format!("target-roundtrip-{}-{tag}", std::process::id()));
    fs::create_dir(&root).unwrap();
    let result = std::panic::catch_unwind(|| check(&root));
    fs::remove_dir_all(root).unwrap();
    if let Err(err) = result {
        std::panic::resume_unwind(err);
    }
}
