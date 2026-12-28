//! Replay the vocabulary and AUC reports with the two merged implementations.
//! All inputs are generated here. Run in a new directory.
use sklearn_rust::{Labels, Vector, array, metrics::PairedAucBootstrap};
use std::{env, fmt::Write, fs, hint::black_box, path::Path, time::Instant};
use tabrivet::{
    Schema, Task,
    data::{VocabularyBound, VocabularyBudgetExceeded, vocabulary_csv},
};

fn categories(dir: &Path) {
    fs::create_dir(dir).unwrap();
    let train = dir.join("train.csv");
    for (bound, n, width) in [
        (VocabularyBound::Levels, 2048, 6),
        (VocabularyBound::KeyBytes, 1024, 128),
        (VocabularyBound::Both, 2048, 64),
    ] {
        let mut schema = Schema::new(Task::Binary, "y", vec![]);
        schema.categorical = vec!["lane".into(), "dock".into()];
        schema.min_frequency = Some(3);
        let mut csv = String::from("lane,dock,y\n");
        for i in 0..n {
            writeln!(csv, "L{i:0w$},D{i:0w$},{}", i % 2, w = width - 1).unwrap();
        }
        fs::write(&train, &csv).unwrap();
        let ok = vocabulary_csv(&schema, &train).unwrap();
        assert_eq!(ok.rows, n as u64);
        assert_eq!(ok.exact.levels, 2 * n);
        assert_eq!(ok.exact.key_bytes, 2 * n * width);
        assert_eq!(ok.columns.len(), 2);
        assert!(ok.columns.iter().all(|col| col.below_min_frequency == n));
        assert_eq!(ok.configured_hash_buckets, 0);

        // The missing lane is counted on the rejected row. A four-byte
        // Unicode scalar adds one distinct key and exactly four bytes.
        csv.push_str(",🦀,0\n");
        fs::write(&train, &csv).unwrap();
        let refusal = vocabulary_csv(&schema, &train).unwrap_err();
        let details = refusal.downcast_ref::<VocabularyBudgetExceeded>().unwrap();
        assert_eq!(details.exceeded, bound);
        assert_eq!(details.row, 1 + n as u64);
        assert_eq!(details.partial.rows, n as u64);
        assert_eq!(details.partial.exact, ok.exact);
        assert_eq!(details.partial.columns[0].missing_rows, 1);
        assert_eq!(details.feature, "dock");
        assert_eq!(details.attempted.levels, 2 * n + 1);
        assert_eq!(details.attempted.key_bytes, 2 * n * width + 4);
        assert_eq!(details.largest_by_levels[0].name, "lane");
        assert!(!format!("{details:?} {refusal:#}").contains('🦀'));

        schema.hash_buckets.insert("dock".into(), 4096);
        let hashed = vocabulary_csv(&schema, &train).unwrap();
        assert_eq!(hashed.rows, 1 + n as u64);
        assert_eq!(hashed.exact.levels, n);
        assert_eq!(hashed.exact.key_bytes, n * width);
        assert_eq!(hashed.configured_hash_buckets, 4096);
        assert!((1..=n + 1).contains(&hashed.occupied_hash_buckets));
        println!(
            "{bound:?} stopped at row {}, omitted the key, used {} of 4096 buckets after opt-in",
            details.row, hashed.occupied_hash_buckets
        );
    }
}

fn exact_draws() {
    let y = array![9, 4, 9, 9, 4, 4, 9, 9, 4];
    let a = array![1., -0., 0., 1., -2., 2., 2., -1., 1.];
    let b = array![0., 1., 0., 2., 2., 1., 1., 1., 2.];
    let groups = [41, 5, 41, 72, 31, 31, 5, 72, 72];
    let mut invalid = 0;
    for (first, second) in [(&a, &b), (&b, &a), (&a, &a)] {
        let scan = PairedAucBootstrap::new(&y, first, second, &groups).unwrap();
        let table = scan.prepare_draws().unwrap();
        assert_eq!(table.groups(), scan.groups());
        assert_eq!(
            table.sample(4000, 14597).unwrap(),
            scan.sample(4000, 14597).unwrap()
        );
        assert!(table.difference(&[1, 2]).is_err());
        for mut index in 0..256 {
            let mut counts = [0; 4];
            let mut rows = vec![];
            for _ in 0..4 {
                let code = index % 4;
                index /= 4;
                counts[code] += 1;
                rows.extend((0..groups.len()).filter(|&i| groups[i] == scan.groups()[code]));
            }
            // Literal copies are independent of the pair-table and sort algorithms.
            let (mut points, mut total) = (0_i32, 0_i32);
            for &i in &rows {
                for &j in &rows {
                    if y[i] == 9 && y[j] == 4 {
                        let credit = |v: &Vector| i32::from(v[i] >= v[j]) + i32::from(v[i] > v[j]);
                        points += credit(first) - credit(second);
                        total += 2;
                    }
                }
            }
            let direct = (total > 0).then(|| f64::from(points) / f64::from(total));
            invalid += usize::from(direct.is_none());
            assert_eq!(scan.difference(&counts).unwrap(), direct);
            assert_eq!(table.difference(&counts).unwrap(), direct);
        }
    }
    assert_eq!(invalid, 6);
    println!("768 ordered draws agree, including six undefined. All three seeded reports agree.");
}

fn times(n: usize, k: usize, draws: usize) {
    let mut state = 41_u64;
    let mut next = || {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
        (state >> 32) as usize
    };
    let y = Labels::from_iter((0..n).map(|_| if next() % 7 < 2 { 9 } else { 4 }));
    let a = Vector::from_iter((0..n).map(|_| (next() % 23) as f64));
    let b = Vector::from_iter((0..n).map(|_| (next() % 50003) as f64));
    let g: Vec<_> = (0..n).map(|i| i % k).collect();
    if k > 128 {
        let scan = PairedAucBootstrap::new(&y, &a, &b, &g).unwrap();
        assert!(scan.prepare_draws().is_err());
        assert_eq!(scan.sample(draws, 71).unwrap().attempted, draws);
        println!("{k} groups rejected for preparation. Sorted scan still runs.");
        return;
    }
    let mut pairs = Vec::new();
    for round in 0..8 {
        let mut elapsed = [0.; 2];
        let mut prior = None;
        for mode in [round % 2, 1 - round % 2] {
            let start = Instant::now();
            let plan = PairedAucBootstrap::new(&y, &a, &b, &g).unwrap();
            let obs = black_box(
                if mode == 0 {
                    plan.sample(draws, 71)
                } else {
                    plan.prepare_draws().unwrap().sample(draws, 71)
                }
                .unwrap(),
            );
            elapsed[mode] = start.elapsed().as_secs_f64() * 1000.;
            if let Some(p) = prior {
                assert_eq!(p, obs);
            }
            prior = Some(obs);
        }
        pairs.push(elapsed);
    }
    let median = |column: usize| {
        let mut sorted: Vec<_> = pairs.iter().map(|row| row[column]).collect();
        sorted.sort_by(f64::total_cmp);
        (sorted[3] + sorted[4]) / 2.
    };
    println!("{n} rows, {k} groups, {draws} draws. Scan and table in ms {pairs:.4?}");
    println!(
        "Medians including setup {:.4} and {:.4} ms",
        median(0),
        median(1)
    );
}

fn main() {
    let dir = env::args_os().nth(1).expect("fresh directory required");
    categories(Path::new(&dir));
    exact_draws();
    for (n, k, r) in [
        (1000, 32, 1),
        (50_000, 16, 500),
        (50_000, 128, 50),
        (1000, 129, 5),
    ] {
        times(n, k, r);
    }
}
