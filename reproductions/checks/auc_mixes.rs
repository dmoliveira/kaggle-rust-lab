//! Independent replication of Scikit-learn in Rust #1068.
//! Each of four sites has a positive and a negative case. Keep the forecasts
//! fixed and enumerate all 5^4 population mixes, including the empty one.
use sklearn_rust::{Labels, Result, Vector, metrics::PairedAucBootstrap};

const FIRST: [i32; 8] = [9, 3, 4, 5, 8, 4, 6, 6];
const SECOND: [i32; 8] = [3, 4, 8, 2, 5, 5, 9, 3];

/// Every row carries its site's weight. Count positive-negative pairs
/// directly, including pairs within a site. Count a tie as half a win.
fn reference(score: &[i32; 8], weight: &[i64; 4]) -> (i64, i64) {
    let mut credit = 0;
    let mut total = 0;
    for (i, &wi) in weight.iter().enumerate() {
        for (j, &wj) in weight.iter().enumerate() {
            let twice = 1 + (score[2 * i] - score[2 * j + 1]).signum();
            credit += wi * wj * i64::from(twice);
            total += 2 * wi * wj;
        }
    }
    (credit, total)
}

fn main() -> Result<()> {
    let keys = [7, 7, 11, 11, 23, 23, 41, 41];
    let y = Labels::from_shape_fn(8, |i| 1 - i % 2);
    let a = Vector::from_shape_fn(8, |i| f64::from(FIRST[i]));
    let b = Vector::from_shape_fn(8, |i| f64::from(SECOND[i]));
    let table = PairedAucBootstrap::new(&y, &a, &b, &keys)?.prepare_mixes()?;
    assert_eq!(table.groups(), &[7, 11, 23, 41]);

    let (mut first, mut second, mut tied) = (0, 0, 0);
    for case in 0..625_i64 {
        let weights = std::array::from_fn(|k| case / 5_i64.pow(k as u32) % 5);
        let (a, total) = reference(&FIRST, &weights);
        let (b, other) = reference(&SECOND, &weights);
        assert_eq!(total, other);
        let got = table.compare(&weights.map(|v| v as f64))?;
        if total == 0 {
            assert!(got.is_none());
            continue;
        }
        let got = got.unwrap();
        let ratio = |x: i64| x as f64 / total as f64;
        assert_eq!(got.first, ratio(a));
        assert_eq!(got.second, ratio(b));
        // Compare the exact credit difference before rounding to a float.
        assert_eq!(got.difference, ratio(a - b));
        match a.cmp(&b) {
            std::cmp::Ordering::Greater => first += 1,
            std::cmp::Ordering::Less => second += 1,
            std::cmp::Ordering::Equal => tied += 1,
        }
    }
    assert_eq!(first + second + tied, 624);
    assert_eq!((first, second, tied), (297, 297, 30));
    println!("First wins {first}, second wins {second}, ties {tied}, undefined 1");
    Ok(())
}
