//! Copy the two sources into examples/auc_upstream/ as main.rs and auc_groups.rs.
mod auc_groups;

use auc_groups::{Row, compare};
use sklearn_rust::{Labels, Vector, metrics::leave_one_group_out_roc_auc};

fn main() {
    let mut valid = 0;
    let mut missing = 0;
    let mut omissions = 0;
    for mut code in 0..12_usize.pow(4) {
        let rows: [Row; 4] = std::array::from_fn(|i| {
            let digit = code % 12;
            code /= 12;
            Row {
                group: [usize::MAX, 17][digit / 6],
                positive: digit % 2 == 1,
                scores: [[-1., 0., 1.][digit / 2 % 3], [-0., 2., 0., -2.][i]],
            }
        });
        let labels = Labels::from_iter(rows.iter().map(|r| if r.positive { 5 } else { 2 }));
        let a = Vector::from_iter(rows.iter().map(|r| r.scores[0]));
        let b = Vector::from_iter(rows.iter().map(|r| r.scores[1]));
        let groups = rows.map(|row| row.group);
        let api = leave_one_group_out_roc_auc(&labels, &a, &b, &groups);
        let Ok(oracle) = compare(&rows) else {
            assert!(api.is_err());
            continue;
        };
        let result = api.unwrap();
        assert!((result.full.difference - oracle.full.difference().unwrap()).abs() < 3e-16);
        assert_eq!(result.omissions.len(), oracle.without.len());
        for ((group, counts), removal) in oracle.without.into_iter().zip(result.omissions) {
            omissions += 1;
            assert_eq!(removal.group, group);
            assert_eq!(removal.remaining_pairs, counts.pairs);
            if let Some(gap) = counts.difference() {
                assert!((removal.remaining.unwrap().difference - gap).abs() < 3e-16);
            } else {
                assert!(removal.remaining.is_none());
                missing += 1;
            }
        }
        valid += 1;
    }
    assert_eq!(valid, 18_144);
    println!("comparisons={valid} omissions={omissions} undefined={missing}");
}
