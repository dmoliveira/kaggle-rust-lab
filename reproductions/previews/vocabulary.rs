//! Synthetic exercise for the vocabulary budget. Pass a NEW output directory.
use std::{env, fmt::Write, fs, path::PathBuf};
use tabrivet::{Schema, Task, data::describe_csv};

fn main() {
    let dir = PathBuf::from(env::args_os().nth(1).expect("pass a new example directory"));
    fs::create_dir(&dir).expect("the example directory must not exist");
    let train = dir.join("train.csv");
    let later = dir.join("later.csv");
    fs::write(&later, "lane,dock\nnew,unseen\n").unwrap();
    for (name, n, width) in [("levels", 2048, 6), ("bytes", 1024, 128)] {
        let mut schema = Schema::new(Task::Binary, "y", vec![]);
        schema.categorical = vec!["lane".into(), "dock".into()];
        schema.min_frequency = Some(3);
        let mut csv = String::from("lane,dock,y\n");
        for i in 0..n {
            writeln!(csv, "L{i:0w$},D{i:0w$},{}", i % 2, w = width - 1).unwrap();
        }
        fs::write(&train, &csv).unwrap();
        let at_limit = describe_csv(&schema, &train, &later, &[]).unwrap();
        assert_eq!(at_limit.categorical.len(), 2);
        for col in &at_limit.categorical {
            assert_eq!(col.train_levels, n);
            assert_eq!(col.train_rare, n as u64);
            assert_eq!(col.comparison_unseen, 1);
        }
        // A missing lane consumes no budget. One new dock crosses just one cap.
        csv.push_str(",Z,0\n");
        fs::write(&train, &csv).unwrap();
        let fail = describe_csv(&schema, &train, &later, &[])
            .err()
            .expect("expected rejection");
        let message = format!("{fail:#}");
        assert!(message.contains("training vocabulary exceeds"), "{message}");
        // The user must choose which column, if any, to hash. This changes semantics.
        schema.hash_buckets.insert("dock".into(), 4096);
        let ok = describe_csv(&schema, &train, &later, &[]).unwrap();
        assert_eq!(ok.categorical[0].train_levels, n);
        assert_eq!(ok.categorical[0].train_missing, 1);
        assert_eq!(ok.categorical[1].hash_buckets, Some(4096));
        println!(
            "{name}: exact accepted at {} levels and {} bytes, refused one more, explicitly hashing dock passed",
            n * 2,
            n * width * 2
        );
    }
}
