//! Check both checkpoint policies against a complete trajectory of validation scores.
//! This experiment generates all its own inputs in a new directory.
use std::{
    fs::{self, File},
    io::{BufWriter, Write},
    path::Path,
};
use tabrivet::{Backend, Config, Predictor, SelectionMetric, train};
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
const END: u32 = 26;
const WAIT: u32 = 6;
fn uniform(state: &mut u64) -> f64 {
    *state = state
        .wrapping_mul(6364136223846793005)
        .wrapping_add(1442695040888963407);
    ((*state >> 11) as f64) / (1u64 << 53) as f64
}
fn fixture(filename: &str, seed: u64, n: usize) -> Result<usize> {
    let mut state = seed;
    let mut count = 0;
    let mut out = BufWriter::new(File::create_new(filename)?);
    writeln!(out, "a,b,c,d,e,f,label")?;
    for _ in 0..n {
        let [a, b, c, d, e, f, j] = std::array::from_fn(|_| uniform(&mut state));
        let positive =
            usize::from(1.4 * a + 0.9 * b + 0.6 * c + 0.25 * (d - 0.5).abs() + 1.8 * j > 3.55);
        count += positive;
        writeln!(out, "{a:.8},{b:.8},{c:.8},{d:.8},{e:.8},{f:.8},{positive}")?;
    }
    out.flush()?;
    assert!(count > 0 && count < n);
    Ok(count)
}
fn score(path: &Path, file: &str) -> Result<(f64, f64)> {
    let m = Predictor::load(path, Backend::Cpu)?.with_threads(1)?;
    let r = m.classification_report(Path::new(file), 32)?;
    Ok((r.metrics.score(), r.roc_auc.ok_or("both classes required")?))
}
fn expected(seq: &[(f64, f64)], by_auc: bool) -> (u32, u32) {
    let mut best = f64::NEG_INFINITY;
    let mut chosen = 0;
    for (epoch, &(loss, auc)) in (1u32..).zip(seq) {
        let key = if by_auc { auc } else { -loss };
        if key > best {
            best = key;
            chosen = epoch;
        }
        if epoch - chosen >= WAIT {
            return (chosen, epoch);
        }
    }
    (chosen, END)
}
fn main() -> Result<()> {
    let dir = std::env::args_os()
        .nth(1)
        .ok_or("pass a new scratch directory")?;
    fs::create_dir(&dir)?;
    std::env::set_current_dir(&dir)?;
    let n = [
        fixture("fit.csv", 271, 720)?,
        fixture("stop.csv", 251, 112)?,
        fixture("eval.csv", 349, 1500)?,
    ];
    println!("positive counts {n:?}");
    fs::write(
        "recipe.toml",
        r#"version=1
[data]
train="fit.csv"
validation="stop.csv"
[schema]
task="binary"
features=["a","b","c","d","e","f"]
target="label"
[model]
width=16
blocks=0
shared_members=3
[training]
epochs=1
patience=0
threads=1
batch_size=32
seed=157
device="cpu"
checkpoint_steps=0
checkpoint_epochs=1
learning_rate=0.003
"#,
    )?;
    let mut cfg = Config::load(Path::new("recipe.toml"))?;
    let reference = Path::new("trace");
    let mut trace = Vec::new();
    for epoch in 1..=END {
        let run = if epoch == 1 {
            train::train(&cfg, reference, None, Default::default())?
        } else {
            train::resume(reference, Some(epoch), Default::default())?
        };
        assert_eq!(run.completed_epochs, epoch);
        let pair = score(&run.checkpoint, "stop.csv")?;
        assert!((pair.0 - run.last.unwrap().score()).abs() < 1e-6);
        trace.push(pair);
    }
    cfg.training.epochs = END;
    cfg.training.patience = WAIT;
    let mut chosen = Vec::new();
    for (name, metric, by_auc) in [
        ("loss", SelectionMetric::TaskDefault, false),
        ("auc", SelectionMetric::RocAuc, true),
    ] {
        cfg.training.selection_metric = metric;
        let fit = train::train(&cfg, Path::new(name), None, Default::default())?;
        let (best, last) = expected(&trace, by_auc);
        let sel = fit.best.unwrap();
        assert_eq!((sel.epoch, fit.completed_epochs), (best, last));
        let path = fit.best_model.unwrap();
        let (loss, auc) = score(&path, "stop.csv")?;
        let recorded = trace[(best - 1) as usize];
        assert!((loss - recorded.0).abs() < 1e-6 && (auc - recorded.1).abs() < 1e-9);
        assert_eq!(sel.roc_auc.is_some(), by_auc);
        if let Some(v) = sel.roc_auc {
            assert!((auc - v).abs() < 1e-9);
        }
        println!(
            "{name} epoch={best} stopped={last} validation_loss={loss:.6} validation_auc={auc:.6}"
        );
        chosen.push((name, path));
    }
    for (name, path) in chosen {
        let (loss, auc) = score(&path, "eval.csv")?;
        println!("{name} held_out_loss={loss:.6} held_out_auc={auc:.6}");
    }
    Ok(())
}
