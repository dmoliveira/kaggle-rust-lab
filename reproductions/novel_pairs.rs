// Neither channel contains a new level. Two of four routes are new.
use std::{collections::BTreeSet, fs};
use tabrivet::{Schema, Task, data::describe_csv};
fn main() {
    let tmp = tempfile::tempdir().unwrap();
    let train = tmp.path().join("reference.csv");
    let later = tmp.path().join("incoming.csv");
    let routes = [("red", "east"), ("blue", "west")];
    let new = [
        ("red", "west"),
        ("blue", "east"),
        ("blue", "west"),
        ("red", "east"),
    ];
    let mut rows = String::from("line,dock,y\n");
    for (a, b) in routes {
        for y in [0, 1] {
            rows += &format!("{a},{b},{y}\n");
        }
    }
    fs::write(&train, rows).unwrap();
    let mut rows = String::from("line,dock\n");
    for (a, b) in new {
        rows += &format!("{a},{b}\n");
    }
    fs::write(&later, rows).unwrap();
    let mut schema = Schema::new(Task::Binary, "y", vec![]);
    schema.categorical = vec!["line".into(), "dock".into()];
    let report = describe_csv(&schema, &train, &later, &[]).unwrap();
    assert_eq!((report.train.rows, report.comparison.rows), (4, 4));
    assert_eq!(report.row_shift.novel_input, 0);
    for c in report.categorical {
        assert_eq!((c.train_levels, c.comparison_unseen), (2, 0));
        assert!(c.top.iter().all(|v| v.train == 2 && v.comparison == 2));
        println!(
            "{} levels={} unseen={} counts_match=true",
            c.name, c.train_levels, c.comparison_unseen
        );
    }
    let known = BTreeSet::from(routes);
    let novel = new.iter().filter(|pair| !known.contains(*pair)).count();
    assert_eq!(novel, 2);
    println!(
        "novel_input={} novel_joint={novel}/4",
        report.row_shift.novel_input
    );
}
