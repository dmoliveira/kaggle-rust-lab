//! Synthetic charging-time errors. Run with
//! python3 scripts/verify_extensions.py --example crossed
//! This program fits nothing. The split audit and fixed-forecast exercise are separate.
use sklearn_rust::{Vector, metrics::PairedRegressionBootstrap};
use std::{fs, path::Path};
use tabrivet::data::{CsvFolds, MissingLink};

type Checked<T> = Result<T, Box<dyn std::error::Error>>;

// Depot, charger family, absolute error in minutes for the incumbent.
// True time is 30 throughout. Candidate always predicts 32.
const ROWS: [(usize, usize, i32); 9] = [
    (0, 0, 5),
    (0, 0, 5),
    (0, 1, 4),
    (1, 0, 1),
    (1, 1, 1),
    (1, 2, 3),
    (2, 1, 1),
    (2, 2, 1),
    (2, 2, 1),
];

fn audit(path: &Path) -> Checked<()> {
    fs::create_dir(path)?;
    let file = path.join("tiny.csv");
    let mut text = String::from("depot,family,pair\n");
    for (i, j, _) in ROWS {
        text.push_str(&format!("{i},{j},{i}-{j}\n"));
    }
    fs::write(&file, text)?;
    let pairs = CsvFolds::from_csv(&file, "pair", 7, 42)?;
    let audits = pairs.audit_links(&["depot", "family"], MissingLink::Reject)?;
    for a in &audits {
        assert_eq!((a.distinct, a.divided, a.affected_rows), (3, 3, 9));
    }
    let failure =
        CsvFolds::from_linked_csv(&file, "depot", &["family"], MissingLink::Reject, 2, 42)
            .unwrap_err();
    assert!(failure.to_string().contains("only 1 connected components"));
    let left = CsvFolds::from_csv(&file, "depot", 3, 42)?;
    let right = CsvFolds::from_csv(&file, "family", 3, 42)?;
    let partition = |x: usize, y: usize| {
        let fold = |p: &CsvFolds, k: usize| p.plan().fold(k.to_string().as_str()).unwrap();
        let a = fold(&left, x);
        let b = fold(&right, y);
        let mut counts = [0usize; 4];
        for (i, j, _) in ROWS {
            let role = usize::from(fold(&left, i) == a) + 2 * usize::from(fold(&right, j) == b);
            assert_eq!(role, usize::from(i == x) + 2 * usize::from(j == y));
            counts[role] += 1;
        }
        counts
    };
    assert_eq!(partition(1, 1), [4, 2, 2, 1]);
    assert_eq!(partition(0, 2), [3, 3, 3, 0]);
    let mut times = [0; 4];
    let mut unsupported = 0;
    for i in 0..3 {
        for j in 0..3 {
            let n = partition(i, j);
            if n[3] == 0 {
                unsupported += 1;
            }
            for k in 0..4 {
                times[k] += n[k];
            }
        }
    }
    assert_eq!(times, [36, 18, 18, 9]);
    assert_eq!(unsupported, 2);
    println!(
        "TabRivet: both keys cross pair folds; 1 component, 7 observed intersections, 2 empty."
    );
    Ok(())
}

fn repeated_errors(values: &[i32]) -> Checked<PairedRegressionBootstrap> {
    let n = values.len();
    let y = Vector::from_elem(n, 30.);
    let candidate = Vector::from_elem(n, 32.);
    let incumbent = Vector::from_iter(values.iter().map(|&e| 30. + f64::from(e)));
    Ok(PairedRegressionBootstrap::new(
        &y,
        &incumbent,
        &candidate,
        &(0..n).collect::<Vec<_>>(),
    )?)
}

fn draws() -> Checked<()> {
    let y = Vector::from_elem(9, 30.);
    let candidate = Vector::from_elem(9, 32.);
    let incumbent = Vector::from_iter(ROWS.iter().map(|r| 30. + f64::from(r.2)));
    let keys = ROWS.map(|(i, j, _)| 3 * i + j);
    let plan = PairedRegressionBootstrap::new(&y, &incumbent, &candidate, &keys)?;
    assert_eq!(plan.groups(), &[0, 1, 3, 4, 5, 7, 8]);
    assert_eq!(plan.observed().mae, 4. / 9.);
    let triple = |k: usize| [k / 9, k / 3 % 3, k % 3];
    let mut signs = [[0usize; 3]; 3];
    let (mut skipped, mut accepted, mut other) = (0, 0, 0);
    let mut rows = 0;
    for a in 0..27 {
        let sites = triple(a);
        for b in 0..27 {
            let kinds = triple(b);
            let mut pool = vec![];
            // Independent reference: copy all rows of every selected intersection.
            for i in sites {
                for j in kinds {
                    for (p, q, v) in ROWS {
                        if (i, j) == (p, q) {
                            pool.push(v);
                        }
                    }
                }
            }
            let multiplicities = plan
                .groups()
                .iter()
                .map(|k| {
                    sites.iter().filter(|&&x| x == k / 3).count()
                        * kinds.iter().filter(|&&y| y == k % 3).count()
                })
                .collect::<Vec<_>>();
            let existing = plan.difference(&multiplicities);
            if pool.is_empty() {
                assert!(existing.is_err());
                skipped += 1;
                continue;
            }
            let n = i32::try_from(pool.len())?;
            rows += n;
            let abs = pool.iter().sum::<i32>();
            let sq = pool.iter().map(|e| e * e).sum::<i32>();
            let bin = |k: i32| usize::try_from(k.signum() + 1).unwrap();
            signs[bin(abs - 2 * n)][bin(sq - 4 * n)] += 1;
            let literal = repeated_errors(&pool)?.observed();
            assert!((literal.mae - (f64::from(abs) / f64::from(n) - 2.)).abs() < 1e-12);
            assert!((literal.rmse - ((f64::from(sq) / f64::from(n)).sqrt() - 2.)).abs() < 1e-12);
            if multiplicities.iter().sum::<usize>() == plan.groups().len() {
                let current = existing?;
                assert_eq!((current.mae, current.rmse), (literal.mae, literal.rmse));
                accepted += 1;
            } else {
                assert!(existing.is_err());
                other += 1;
            }
        }
    }
    assert_eq!((skipped, accepted, other, rows), (2, 216, 511, 6561));
    assert_eq!(signs, [[217, 9, 63], [0, 0, 15], [0, 0, 423]]);
    println!(
        "Scikit-learn in Rust: 729 draws, {skipped} empty. Original counts accept {accepted}, {other} nonempty draws need other totals."
    );
    println!("Rows MAE, columns RMSE, each worse / tied / better: {signs:?}");
    Ok(())
}

fn main() -> Checked<()> {
    let path = std::env::args_os()
        .nth(1)
        .ok_or("need new scratch directory")?;
    audit(Path::new(&path))?;
    draws()
}
