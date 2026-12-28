//! Synthetic contracts for class balance, masked training, and positive-unlabeled risk.
use std::{fs, path::Path};
use tabrivet::{
    Schema, Task,
    data::{
        BinaryBalance, GroupFolds,
        multi_binary::{self, Predictor, Recipe, Target},
    },
    pu::{
        Risk,
        Source::{Population, Positive},
        Sums,
    },
};
fn spread() {
    let groups: Vec<_> = (0..500)
        .map(|n| (n, if n < 65 { [1, 1] } else { [2, 0] }))
        .collect();
    let mut range = (u64::MAX, 0);
    for seed in 0..64 {
        let before = GroupFolds::from_binary_counts(groups.clone(), 5, seed).unwrap();
        let rows =
            GroupFolds::from_binary_counts_with(groups.clone(), 5, seed, BinaryBalance::Rows)
                .unwrap();
        assert!(before == rows);
        let after =
            GroupFolds::from_binary_counts_with(groups.clone(), 5, seed, BinaryBalance::Classes)
                .unwrap();
        assert_eq!(before.plan.sizes(), after.plan.sizes());
        let mut positives = [0; 5];
        let mut sizes = [0; 5];
        for (key, [n, p]) in &groups {
            let f = after.plan.fold(key).unwrap();
            positives[f] += p;
            sizes[f] += n + p;
        }
        assert_eq!(positives, [13; 5]);
        assert_eq!(sizes, [200; 5]);
        for c in before.coverage {
            range.0 = range.0.min(c.validation.positive);
            range.1 = range.1.max(c.validation.positive);
        }
        assert_eq!(after.class_spread().positive, 0);
        for c in after.coverage {
            assert_eq!(c.validation.pairs(), 13 * 187);
        }
    }
    assert_eq!(range, (4, 23));
    println!(
        "Class balance. Original range {range:?} unchanged. With class balancing all 320 holdouts have 13 positives."
    );
}

fn stats(values: &[f64], indices: impl Iterator<Item = usize>) -> Sums {
    let mut s = Sums::default();
    for j in indices {
        s.push(values[j], if j < 2 { Positive } else { Population })
            .unwrap();
    }
    s
}
fn pooled(v: &[f64]) -> Risk {
    stats(v, 0..v.len()).finish(0.5).unwrap()
}
fn pu() {
    let values = [2., 4., -1., -3., 2., 4.];
    let reference = pooled(&values);
    let softplus = |x: f64| x.exp().ln_1p();
    let expected = (softplus(-2.) + softplus(-4.) + softplus(-1.) + softplus(-3.)) / 4.;
    assert!((reference.loss - expected).abs() < 1e-12);
    for mask in 0..64 {
        let mut a = stats(&values, (0..6).filter(|i| mask & (1 << i) != 0));
        let b = stats(&values, (0..6).filter(|i| mask & (1 << i) == 0));
        a.merge(b).unwrap();
        assert!((a.finish(0.5).unwrap().loss - expected).abs() < 1e-12);
    }
    // Perturb each logit on either side of the clipping boundary.
    let mut checked = 0;
    for v in [values, [2., 4., -3., -4., -5., -6.]] {
        let risk = pooled(&v);
        for j in 0..6 {
            let mut a = v;
            let mut b = v;
            a[j] += 1e-5;
            b[j] -= 1e-5;
            let numerical = (pooled(&a).loss - pooled(&b).loss) / 2e-5;
            let reported = risk
                .gradient(v[j], if j < 2 { Positive } else { Population })
                .unwrap();
            assert!((numerical - reported).abs() < 1e-9);
            checked += 1;
        }
    }
    println!(
        "Positive-unlabeled risk. {:.9} across 64 two-worker allocations. {checked} gradients verified.",
        reference.loss
    );
}

fn train(path: &Path, tag: &str, hidden: &str) -> Vec<u8> {
    // Invented monitoring readings. Related observations stay in one file.
    let prefix = "reading,a,b,c,ka,kb,kc\n";
    let cells = [
        "1,1,1,1,1,1",
        "0,1,1,1,1,1",
        "0,0,1,1,1,1",
        "0,~,~,1,0,0",
        "0,0,~,1,1,0",
        "0,0,0,1,1,1",
    ];
    let file = |offset: usize| {
        let mut text = String::from(prefix);
        for (i, pattern) in cells.iter().enumerate() {
            text.push_str(&format!(
                "{},{}\n",
                offset + i,
                pattern.replace('~', hidden)
            ));
        }
        text
    };
    let write = |name: &str, body: String| {
        let f = path.join(format!("{tag}-{name}.csv"));
        fs::write(&f, body).unwrap();
        f
    };
    let train = write("train", file(1));
    let validation = write("validation", file(10));
    let mut r = Recipe {
        version: 1,
        data: tabrivet::config::Data { train, validation },
        schema: Schema::new(Task::Binary, "a", vec!["reading".to_owned()]),
        targets: ["a", "b", "c"]
            .map(|s| Target {
                name: s.to_owned(),
                mask: Some(format!("k{s}")),
                weight: 1.,
            })
            .to_vec(),
        model: Default::default(),
        training: Default::default(),
    };
    r.training.epochs = 3;
    r.training.batch_size = 2;
    let dest = path.join(format!("{tag}.safetensors"));
    let report = multi_binary::train(&r, &dest).unwrap();
    let model = Predictor::load(&dest).unwrap();
    assert_eq!(model.targets(), r.targets);
    let got = model.evaluate(&r.data.validation, 3).unwrap();
    assert_eq!(got, report.validation);
    let counts: Vec<_> = got.iter().map(|s| (s.observed, s.positive)).collect();
    assert_eq!(counts, [(6, 1), (5, 2), (4, 3)]);
    let input = write("query", "reading\n4.5\n1.2\n9.8\n13\n".to_owned());
    let output = path.join(format!("{tag}-predictions.csv"));
    assert_eq!(model.predict_csv(&input, &output, 2).unwrap(), 4);
    fs::read(output).unwrap()
}
fn main() {
    spread();
    pu();
    let root = std::path::PathBuf::from(std::env::args_os().nth(1).expect("fresh destination"));
    fs::create_dir(&root).unwrap();
    let expected = train(&root, "zero", "0");
    assert!(!expected.is_empty());
    for (tag, other) in [("one", "1"), ("excluded", "unobserved")] {
        assert_eq!(expected, train(&root, tag, other));
    }
    println!(
        "Masked training. Observed counts 6,5,4. Four query rows match for masked zeros, ones and text."
    );
}
