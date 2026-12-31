//! Six fictional support messages. Each score is a probability in tenths.
//! The first three columns are mean probabilities and the last three are win shares.
use std::collections::BTreeMap;
type Message = (usize, [u8; 3]);
const SAMPLE: [Message; 6] = [
    (7, [8, 1, 1]),
    (9, [1, 8, 1]),
    (7, [7, 2, 1]),
    (2, [1, 1, 8]),
    (9, [2, 7, 1]),
    (7, [1, 8, 1]),
];

fn summarize(rows: &[Message]) -> ([f64; 6], [f64; 6], usize, usize) {
    assert!(!rows.is_empty());
    let mut groups = BTreeMap::new();
    let mut row = [0.; 6];
    for &(id, p) in rows {
        assert_eq!(p.iter().map(|&x| u16::from(x)).sum::<u16>(), 10);
        let (n, s) = groups.entry(id).or_insert((0usize, [0.; 6]));
        *n += 1;
        // First maximum in class order wins ties.
        let max = *p.iter().max().unwrap();
        let top = p.iter().position(|&x| x == max).unwrap();
        for j in 0..3 {
            s[j] += f64::from(p[j]) / 10.;
            row[j] += f64::from(p[j]) / 10.;
        }
        s[3 + top] += 1.;
        row[3 + top] += 1.;
    }
    let mut equal = [0.; 6];
    let (mut mixed, mut repeated) = (0, 0);
    for (n, s) in groups.values() {
        if *n > 1 {
            repeated += 1;
            if s[3..].iter().filter(|&&v| v > 0.).count() > 1 {
                mixed += 1;
            }
        }
        for j in 0..6 {
            equal[j] += s[j] / (*n as f64 * groups.len() as f64);
        }
    }
    (row.map(|x| x / rows.len() as f64), equal, mixed, repeated)
}
fn main() {
    let (a, b, m, n) = summarize(&SAMPLE);
    for (j, name) in ["Billing", "Delivery", "Returns"].iter().enumerate() {
        println!(
            "{name:10}  per message {:.1}%  per thread {:.1}%",
            100. * a[j + 3],
            100. * b[j + 3]
        );
    }
    println!("Mixed threads among repeated threads  {m}/{n}");
}
#[cfg(test)]
mod tests {
    use super::*;
    fn close(a: [f64; 6], b: [f64; 6]) {
        for (x, y) in a.into_iter().zip(b) {
            assert!((x - y).abs() < 1e-12);
        }
    }
    #[test]
    fn fractions() {
        let (a, b, m, n) = summarize(&SAMPLE);
        close(a, [20., 27., 13., 20., 30., 10.].map(|x| x / 60.));
        close(b, [47., 73., 60., 40., 80., 60.].map(|x| x / 180.));
        assert_eq!((m, n), (1, 2));
    }
    #[test]
    fn repeat_a_thread() {
        let (a, b, _, _) = summarize(&SAMPLE);
        let mut more = SAMPLE.to_vec();
        more.extend(SAMPLE.into_iter().filter(|x| x.0 == 7));
        let (c, d, m, n) = summarize(&more);
        assert!(c[3] > a[3]);
        close(b, d);
        assert_eq!((m, n), (1, 2));
    }
    #[test]
    fn permutations() {
        let (a, b, _, _) = summarize(&SAMPLE);
        let mut r = SAMPLE.map(|(k, p)| (usize::MAX - k, p));
        for i in 0..6 {
            for j in 0..6 {
                r.swap(i, j);
                let (c, d, m, n) = summarize(&r);
                close(a, c);
                close(b, d);
                assert_eq!((m, n), (1, 2));
            }
        }
    }
    #[test]
    fn singleton_tie() {
        let (a, b, m, n) = summarize(&[(0, [5, 5, 0])]);
        close(a, b);
        assert_eq!(a[3], 1.);
        assert_eq!((m, n), (0, 0));
    }
    #[test]
    #[should_panic]
    fn invalid() {
        summarize(&[(1, [7, 3, 1])]);
    }
}
