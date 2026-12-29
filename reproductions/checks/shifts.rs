//! Count-weighted wait-time errors on invented shifts. Run with rustc --test.
//! See shifts_library.rs for the same cases with one row per customer.

#[derive(Debug, Clone, Copy)]
pub struct Batch {
    pub shop: usize,
    pub shift: usize,
    pub count: usize,
    pub old: i64,
    pub new: i64,
}

pub fn batches(n: usize) -> Vec<Batch> {
    assert!(n <= 16);
    let split = 3 * n / 8;
    [
        (0, 0, split, 37, 32),
        (0, 1, 4, 32, 36),
        (1, 0, 4, 32, 36),
        (1, 1, 4, 37, 32),
        (1, 2, 4, 32, 32),
        (2, 1, 4, 32, 32),
        // A second delivery from North, deliberately out of order.
        (0, 0, n - split, 37, 32),
        (3, 0, 0, 32, 99),
    ]
    .into_iter()
    .map(|(shop, shift, count, old, new)| Batch {
        shop,
        shift,
        count,
        old,
        new,
    })
    .collect()
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Omit {
    None,
    Shop(usize),
    Shift(usize),
    Cell(usize, usize),
}
impl Omit {
    fn excludes(self, r: &Batch) -> bool {
        match self {
            Omit::None => false,
            Omit::Shop(i) => r.shop == i,
            Omit::Shift(j) => r.shift == j,
            Omit::Cell(i, j) => r.shop == i && r.shift == j,
        }
    }
}
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Summary {
    pub customers: usize,
    pub abs_saved: i64,
    pub square_saved: i64,
    pub mae_gain: f64,
    pub rmse_gain: f64,
}
pub fn measure(rows: &[Batch], omit: Omit) -> Option<Summary> {
    let mut customers = 0;
    let (mut abs_saved, mut old_sq, mut new_sq) = (0, 0, 0);
    for r in rows.iter().filter(|r| r.count > 0 && !omit.excludes(r)) {
        let a = (r.old - 30).abs();
        let b = (r.new - 30).abs();
        let w = r.count as i64;
        customers += r.count;
        abs_saved += w * (a - b);
        old_sq += w * a * a;
        new_sq += w * b * b;
    }
    if customers == 0 {
        return None;
    }
    let mean = |x: i64| x as f64 / customers as f64;
    Some(Summary {
        customers,
        abs_saved,
        square_saved: old_sq - new_sq,
        mae_gain: mean(abs_saved),
        rmse_gain: mean(old_sq).sqrt() - mean(new_sq).sqrt(),
    })
}
pub fn expected(rows: &[Batch]) -> std::collections::BTreeMap<Omit, Option<Summary>> {
    let mut keys = std::collections::BTreeSet::from([Omit::None]);
    for r in rows.iter().filter(|r| r.count > 0) {
        keys.extend([
            Omit::Shop(r.shop),
            Omit::Shift(r.shift),
            Omit::Cell(r.shop, r.shift),
        ]);
    }
    keys.into_iter().map(|k| (k, measure(rows, k))).collect()
}
pub fn examples() -> usize {
    let mut checks = 0;
    for n in 0..=16 {
        let mut rows = batches(n);
        let first = expected(&rows);
        assert_eq!(first.len(), if n == 0 { 12 } else { 13 });
        let all = first[&Omit::None].unwrap();
        assert_eq!(all.customers, n + 20);
        assert_eq!(all.abs_saved, 5 * n as i64 - 12);
        assert_eq!(all.square_saved, 45 * n as i64 - 76);
        if n > 0 {
            let less = first[&Omit::Cell(0, 0)].unwrap();
            assert_eq!(
                (less.customers, less.abs_saved, less.square_saved),
                (20, -12, -76)
            );
        }
        if n == 8 {
            for i in 0..rows.len() {
                let mut smaller = rows.clone();
                smaller.remove(i);
                let value = measure(&smaller, Omit::None).unwrap();
                assert!(value.mae_gain > 0. && value.rmse_gain > 0.);
            }
            for (&key, &item) in &first {
                let record = item.unwrap();
                let flipped = key == Omit::Cell(0, 0);
                assert_eq!(record.mae_gain < 0., flipped);
                assert_eq!(record.rmse_gain < 0., flipped);
            }
        }
        rows.reverse();
        assert_eq!(first, expected(&rows));
        checks += first.len() - 1;
    }
    assert_eq!(checks, 203);
    checks
}
#[allow(dead_code)]
fn main() {
    println!(
        "Verified 17 customer counts and {} omissions in both orders.",
        examples()
    );
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sweep() {
        assert_eq!(examples(), 203)
    }
    #[test]
    fn split_verdict() {
        let m = measure(&batches(2), Omit::None).unwrap();
        assert!(m.mae_gain < 0. && m.rmse_gain > 0.);
    }
    #[test]
    fn no_evidence() {
        let q = batches(8);
        assert_eq!(measure(&[], Omit::None), None);
        assert_eq!(measure(&q[..1], Omit::Cell(0, 0)), None);
        assert!(
            expected(&q)
                .keys()
                .all(|key| !matches!(key, Omit::Shop(3) | Omit::Cell(3, 0)))
        );
    }
}
