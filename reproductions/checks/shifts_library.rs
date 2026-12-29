//! Compare customer-level omission iterators to direct weighted recomputation.
mod shifts;
use shifts::{Omit, Summary};
use sklearn_rust::{
    Vector,
    metrics::{CrossedPairedRegressionBootstrap, RegressionChange},
};
type Table = std::collections::BTreeMap<Omit, Option<Summary>>;
fn compare(
    reference: &mut Table,
    key: Omit,
    kept: usize,
    removed: usize,
    total: usize,
    got: Option<RegressionChange>,
) {
    let wanted = reference
        .remove(&key)
        .expect("duplicate or unexpected group");
    assert_eq!(kept + removed, total);
    match (wanted, got) {
        (Some(w), Some(v)) => {
            assert_eq!(kept, w.customers);
            assert!((v.mae - w.mae_gain).abs() < 1e-12);
            assert!((v.rmse - w.rmse_gain).abs() < 1e-12);
        }
        (None, None) => assert_eq!(kept, 0),
        _ => panic!("Inconsistent empty group"),
    }
}
fn main() {
    let omissions = shifts::examples();
    let mut counts = [0; 2];
    for n in 0..=16 {
        for reverse in [false, true] {
            let mut rows = shifts::batches(n);
            if reverse {
                rows.reverse();
            }
            let mut reference = shifts::expected(&rows);
            let customers = rows
                .iter()
                .flat_map(|b| std::iter::repeat_n(*b, b.count))
                .collect::<Vec<_>>();
            let total = customers.len();
            let y = Vector::from_vec(vec![30.; total]);
            let a = Vector::from_vec(customers.iter().map(|r| r.old as f64).collect());
            let b = Vector::from_vec(customers.iter().map(|r| r.new as f64).collect());
            let shop = customers.iter().map(|r| r.shop).collect::<Vec<_>>();
            let shift = customers.iter().map(|r| r.shift).collect::<Vec<_>>();
            let plan = CrossedPairedRegressionBootstrap::new(&y, &a, &b, &shop, &shift).unwrap();
            compare(
                &mut reference,
                Omit::None,
                total,
                0,
                total,
                Some(plan.observed()),
            );
            counts[0] += 1;
            for item in plan.leave_one_left_out() {
                let r = item.unwrap();
                compare(
                    &mut reference,
                    Omit::Shop(r.key),
                    r.retained_rows,
                    r.omitted_rows,
                    total,
                    r.change,
                );
                counts[1] += 1;
            }
            for item in plan.leave_one_right_out() {
                let r = item.unwrap();
                compare(
                    &mut reference,
                    Omit::Shift(r.key),
                    r.retained_rows,
                    r.omitted_rows,
                    total,
                    r.change,
                );
                counts[1] += 1;
            }
            for item in plan.leave_one_intersection_out() {
                let r = item.unwrap();
                compare(
                    &mut reference,
                    Omit::Cell(r.left_key, r.right_key),
                    r.retained_rows,
                    r.omitted_rows,
                    total,
                    r.change,
                );
                counts[1] += 1;
            }
            assert!(reference.is_empty());
        }
    }
    assert_eq!(counts, [34, omissions * 2]);
    println!(
        "Matched {} full comparisons and {} omissions across two orders.",
        counts[0], counts[1]
    );
}
