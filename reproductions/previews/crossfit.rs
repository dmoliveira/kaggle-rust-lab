//! Two native libraries, one partition and an intervention on every evaluation label.
use sklearn_rust::{
    Labels, Matrix, Vector,
    ensemble::{StackingClassifier, StackingRegressor, SyncTrainer, Trainer},
    linear_model::Ridge,
    model_selection::Split,
};
use std::{
    cell::RefCell,
    error::Error,
    fs,
    num::NonZeroUsize,
    path::Path,
    rc::Rc,
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering::Relaxed},
    },
};
use tabrivet::{
    Config, Schema, Task,
    cross_validation::nested::{LabelUse, Plan, Role, Split as Layout},
};

const LAYOUT: Layout = Layout {
    outer_folds: 4,
    inner_folds: 3,
    outer_seed: 108,
    inner_seed: 815,
};
const OUT: Role = Role::OuterEvaluation;

#[derive(Debug, PartialEq)]
struct Trace {
    roles: Vec<Role>,
    first: Vec<f64>,
    second: Matrix,
    held: Vector,
    bad_control: Vec<f64>,
}

fn inside(role: Role) -> usize {
    match role {
        Role::InnerTraining { inner } => inner,
        Role::OuterEvaluation => panic!("evaluation row in training"),
    }
}

fn partitions(rows: &[usize], roles: &[Role]) -> Vec<Split> {
    (0..LAYOUT.inner_folds)
        .map(|fold| {
            // Reverse training and test row order to expose an incorrect gather or scatter.
            let (test, train) = (0..rows.len())
                .rev()
                .partition(|&j| inside(roles[rows[j]]) == fold);
            Split { train, test }
        })
        .collect()
}

fn response_probe(count: Arc<AtomicUsize>) -> SyncTrainer<f64> {
    Box::new(move |x, y| {
        count.fetch_add(1, Relaxed);
        let keys = x.column(0).to_owned();
        let mean = y.sum() / y.len() as f64;
        Ok(Box::new(move |q| {
            Ok(q.column(0).mapv(|key| {
                if keys.iter().any(|k| *k == key) {
                    999.0
                } else {
                    mean
                }
            }))
        }))
    })
}

fn class_probe(count: Arc<AtomicUsize>) -> SyncTrainer<usize> {
    Box::new(move |x, _| {
        count.fetch_add(1, Relaxed);
        let keys = x.column(0).to_owned();
        Ok(Box::new(move |q| {
            Ok(q.column(0).mapv(|key| {
                if keys.iter().any(|k| *k == key) {
                    17
                } else {
                    9
                }
            }))
        }))
    })
}

fn as_serial<T: 'static>(f: SyncTrainer<T>) -> Trainer<T> {
    f
}

fn exercise(
    x: &Matrix,
    y: &Vector,
    q: &Matrix,
    g: &[usize],
    splits: &[Split],
) -> Result<(Matrix, Vector), Box<dyn Error>> {
    let calls = Arc::new(AtomicUsize::new(0));
    let z = Rc::new(RefCell::new(Matrix::zeros((0, 0))));
    let seen = Rc::clone(&z);
    let mean = StackingRegressor {
        folds: splits.len(),
        base: vec![as_serial(response_probe(calls.clone()))],
        final_estimator: Box::new(move |scores, _| {
            seen.borrow_mut().clone_from(scores);
            Ok(Box::new(|query| Ok(query.column(0).to_owned())))
        }),
    };
    let c = Rc::new(RefCell::new(Matrix::zeros((0, 0))));
    let seen = Rc::clone(&c);
    let binary = StackingClassifier {
        folds: splits.len(),
        base: vec![as_serial(class_probe(calls.clone()))],
        final_estimator: Box::new(move |scores, _| {
            seen.borrow_mut().clone_from(scores);
            Ok(Box::new(|query| {
                Ok(query.column(0).mapv(|v| if v == 1. { 9 } else { 17 }))
            }))
        }),
    };
    let classes = Labels::from_iter(g.iter().map(|key| if key % 2 == 0 { 9 } else { 17 }));
    let width = NonZeroUsize::new(2).unwrap();
    let b1 = [response_probe(calls.clone())];
    let b2 = [class_probe(calls.clone())];
    // Corrupt only the group keys, in the last two folds. All row partitions remain valid.
    let mut conflict = g.to_vec();
    conflict[splits[2].test[0]] = g[splits[1].test[0]];
    assert!(mean.fit_with_splits(x, y, splits, Some(&conflict)).is_err());
    assert!(
        binary
            .fit_with_splits(x, &classes, splits, Some(&conflict))
            .is_err()
    );
    assert!(
        StackingRegressor::fit_bounded_with_splits(
            splits,
            Some(&conflict),
            &b1,
            &mean.final_estimator,
            width,
            x,
            y
        )
        .is_err()
    );
    assert!(
        StackingClassifier::fit_bounded_with_splits(
            splits,
            Some(&conflict),
            &b2,
            &binary.final_estimator,
            width,
            x,
            &classes
        )
        .is_err()
    );
    assert_eq!(calls.load(Relaxed), 0);

    let mut expected = Matrix::zeros((x.nrows(), 1));
    for s in splits {
        let avg = s.train.iter().map(|&i| y[i]).sum::<f64>() / s.train.len() as f64;
        for &j in &s.test {
            assert!(s.train.iter().all(|&i| g[i] != g[j]));
            expected[[j, 0]] = avg;
        }
    }
    let expected_class =
        Matrix::from_shape_fn((x.nrows(), 2), |(_, j)| if j == 0 { 1. } else { 0. });
    let mut held = None;
    for bounded in [false, true] {
        let a = if bounded {
            StackingRegressor::fit_bounded_with_splits(
                splits,
                Some(g),
                &b1,
                &mean.final_estimator,
                width,
                x,
                y,
            )?
        } else {
            mean.fit_with_splits(x, y, splits, Some(g))?
        };
        let b = if bounded {
            StackingClassifier::fit_bounded_with_splits(
                splits,
                Some(g),
                &b2,
                &binary.final_estimator,
                width,
                x,
                &classes,
            )?
        } else {
            binary.fit_with_splits(x, &classes, splits, Some(g))?
        };
        assert_eq!(*z.borrow(), expected);
        assert_eq!(*c.borrow(), expected_class);
        let scored = a.predict(q)?;
        assert!(scored.iter().all(|v| *v == y.sum() / y.len() as f64));
        assert!(b.predict(q)?.iter().all(|v| *v == 9));
        if let Some(prev) = held.as_ref() {
            assert_eq!(prev, &scored);
        }
        held = Some(scored);
        z.borrow_mut().fill(-1.);
        c.borrow_mut().fill(-1.);
    }
    assert_eq!(calls.load(Relaxed), 4 * (splits.len() + 1));
    Ok((expected, held.unwrap()))
}

fn run(
    root: &Path,
    fold: usize,
    groups: &[usize],
    change: &[Role],
) -> Result<Trace, Box<dyn Error>> {
    fs::create_dir(root)?;
    let mut cfg = Config::new(
        Schema::new(Task::Regression, "y", vec!["reading".into()]),
        root.join("input.csv"),
        root.join("selection.csv"),
    );
    cfg.training.threads = 1;
    cfg.training.epochs = 3;
    cfg.training.batch_size = 8;
    cfg.model.width = 8;
    cfg.model.blocks = 1;
    let mut input = String::from("item,reading,y\n");
    let mut targets = Vec::new();
    for (i, &g) in groups.iter().enumerate() {
        let reading = (13 * g + 7 * i) % 37;
        let y = (reading / 5 + g % 6) as f64 + if change.get(i) == Some(&OUT) { 40. } else { 0. };
        input.push_str(&format!("g{g},{reading},{y}\n"));
        targets.push(y);
    }
    fs::write(&cfg.data.train, input)?;
    fs::write(
        &cfg.data.validation,
        "item,reading,y\ns1,4,1\ns2,9,3\ns3,16,4\ns4,36,10\n",
    )?;
    let plan = Plan::new(&cfg, Some("item"), LAYOUT)?;
    let outer = plan.outer(fold)?;
    let mut roles = Vec::new();
    outer.visit(|row, role| {
        assert_eq!(row as usize, roles.len() + 1);
        let key = format!("g{}", groups[roles.len()]);
        assert_eq!(outer.assignment(&key), Some(role));
        roles.push(role);
        Ok(())
    })?;
    assert_eq!(roles.len(), groups.len());
    if !change.is_empty() {
        assert_eq!(roles, change);
    }
    for &fit in &roles {
        for (&g, &kind) in groups.iter().zip(&roles) {
            let name = format!("g{g}");
            for usage in [LabelUse::Training, LabelUse::Preprocessing] {
                assert_eq!(
                    outer.check_label(fit, usage, &name).is_ok(),
                    kind != OUT && kind != fit
                );
            }
            assert!(outer.check_label(fit, LabelUse::Checkpoint, &name).is_err());
        }
        assert!(outer.check_label(fit, LabelUse::Checkpoint, "s4").is_ok());
    }
    let dir = root.join("run");
    outer.run(&dir, None)?;
    let lineage = outer.verify(&dir)?;
    let csv = fs::read_to_string(dir.join("out-of-fold.csv"))?;
    let mut first = Vec::new();
    for (i, line) in csv.lines().skip(1).enumerate() {
        let row: Vec<_> = line.split(',').collect();
        assert_eq!(row[0].parse::<usize>()?, i + 1);
        assert_eq!(lineage.fits[row[1].parse::<usize>()?].predictions, roles[i]);
        first.push(row[2].parse::<f64>()?);
    }
    assert_eq!(first.len(), groups.len());
    assert!(first.iter().all(|v| v.is_finite()));
    let (train, test): (Vec<_>, Vec<_>) = (0..groups.len()).partition(|&i| roles[i] != OUT);
    let splits = partitions(&train, &roles);
    let keys =
        |ids: &[usize]| Matrix::from_shape_fn((ids.len(), 1), |(j, _)| groups[ids[j]] as f64);
    let y = Vector::from_iter(train.iter().map(|&i| targets[i]));
    let g: Vec<_> = train.iter().map(|&i| groups[i]).collect();
    let (local, query) = exercise(&keys(&train), &y, &keys(&test), &g, &splits)?;
    let second = Matrix::from_shape_fn((train.len(), 2), |(j, k)| {
        if k == 0 {
            first[train[j]]
        } else {
            local[[j, 0]]
        }
    });
    let eval = Matrix::from_shape_fn((test.len(), 2), |(j, k)| {
        if k == 0 { first[test[j]] } else { query[j] }
    });
    let held = Ridge::new(1.).fit(&second, &y)?.predict(&eval)?;
    assert!(held.iter().all(|v| v.is_finite()));
    // Deliberately unsafe control. Leave a row's item out, but allow every other item.
    let bad_control = train
        .iter()
        .map(|&i| {
            let ids: Vec<_> = (0..groups.len())
                .filter(|&j| groups[j] != groups[i])
                .collect();
            ids.iter().map(|&j| targets[j]).sum::<f64>() / ids.len() as f64
        })
        .collect();
    Ok(Trace {
        roles,
        first,
        second,
        held,
        bad_control,
    })
}

fn main() -> Result<(), Box<dyn Error>> {
    let dir = std::env::args_os()
        .nth(1)
        .expect("provide a new temporary output directory");
    let root = Path::new(&dir);
    fs::create_dir(root)?;
    let groups: Vec<_> = (0..5)
        .flat_map(|i| (0..19).filter(move |g| i < 2 + g % 4))
        .collect();
    let mut coverage = vec![0; groups.len()];
    let mut exposed = 0;
    for k in 0..LAYOUT.outer_folds {
        let a = run(&root.join(format!("plain-{k}")), k, &groups, &[])?;
        let b = run(&root.join(format!("changed-{k}")), k, &groups, &a.roles)?;
        assert_eq!(a.roles, b.roles);
        assert_eq!(a.first, b.first);
        assert_eq!(a.second, b.second);
        assert_eq!(a.held, b.held);
        for (left, right) in a.bad_control.iter().zip(b.bad_control) {
            assert!(right > *left);
            exposed += 1;
        }
        for (v, role) in coverage.iter_mut().zip(a.roles) {
            *v += usize::from(role == OUT);
        }
    }
    assert!(coverage.iter().all(|n| *n == 1));
    assert_eq!(exposed, groups.len() * (LAYOUT.outer_folds - 1));
    println!(
        "{} held forecasts unchanged. {exposed} training rows unchanged with nested fits, all changed in the control.",
        groups.len()
    );
    println!(
        "32 incompatible partitions rejected before training. Serial and bounded outputs agree."
    );
    Ok(())
}
