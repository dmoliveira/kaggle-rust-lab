//! Seven imaginary repairs. Build with rustc --edition=2024 tickets.rs.
//! Add --test to check all 90 configurations without installing crates.

use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Side {
    Train,
    Test,
    Exclude,
}

#[derive(Clone, Copy)]
struct Scan {
    ticket: u8,
    kind: char,
    time: Option<u32>,
    crew: &'static [u8],
}

fn scans(n: usize) -> Vec<Scan> {
    assert!((1..=9).contains(&n));
    let a = Scan {
        ticket: 11,
        kind: 'A',
        time: Some(10),
        crew: &[1, 2],
    };
    let mut data = vec![a];
    for _ in 1..n {
        data.push(Scan { crew: &[2], ..a });
    }
    data.extend([
        Scan {
            ticket: 12,
            kind: 'A',
            time: None,
            crew: &[5, 6],
        },
        Scan {
            ticket: 12,
            kind: 'A',
            time: None,
            crew: &[6],
        },
        Scan {
            ticket: 13,
            kind: 'A',
            time: None,
            crew: &[2, 5],
        },
        Scan {
            ticket: 13,
            kind: 'A',
            time: None,
            crew: &[2],
        },
        Scan {
            ticket: 14,
            kind: 'C',
            time: None,
            crew: &[1],
        },
        Scan {
            ticket: 14,
            kind: 'C',
            time: None,
            crew: &[6],
        },
        Scan {
            ticket: 15,
            kind: 'A',
            time: Some(70),
            crew: &[3],
        },
        Scan {
            ticket: 16,
            kind: 'C',
            time: None,
            crew: &[5],
        },
        Scan {
            ticket: 17,
            kind: 'B',
            time: Some(100),
            crew: &[4],
        },
    ]);
    data
}

fn assign(rows: &[Scan], held: &[u8]) -> BTreeMap<u8, Side> {
    let mut teams = BTreeMap::<u8, BTreeSet<u8>>::new();
    for r in rows {
        assert!(!r.crew.is_empty());
        teams.entry(r.ticket).or_default().extend(r.crew);
    }
    teams
        .into_iter()
        .map(|(k, t)| {
            let count = t.iter().filter(|id| held.contains(id)).count();
            (
                k,
                if count == 0 {
                    Side::Train
                } else if count == t.len() {
                    Side::Test
                } else {
                    Side::Exclude
                },
            )
        })
        .collect()
}

// Count a ticket once by checking that its repeated measurements really are identical.
// This gives an independent check on weighting each scan by 1 / scans per ticket.
fn forecasts(rows: &[Scan], held: &[u8], alpha: u32, equal: bool) -> [f64; 2] {
    let split = assign(rows, held);
    let mut seen = BTreeMap::new();
    let mut all = (0, 0);
    let mut a = (0, 0);
    for r in rows.iter().filter(|r| split[&r.ticket] == Side::Train) {
        let minutes = r.time.expect("missing training response");
        if let Some(earlier) = seen.insert(r.ticket, (r.kind, minutes)) {
            assert_eq!(earlier, (r.kind, minutes));
            if equal {
                continue;
            }
        }
        all.0 += minutes;
        all.1 += 1_u32;
        if r.kind == 'A' {
            a.0 += minutes;
            a.1 += 1_u32;
        }
        assert_ne!(r.kind, 'C');
    }
    assert!(all.1 > 0);
    let prior = f64::from(all.0) / f64::from(all.1);
    let blended = if a.1 == 0 {
        prior
    } else {
        (f64::from(a.0) + f64::from(alpha) * prior) / f64::from(a.1 + alpha)
    };
    [blended, prior]
}

fn main() {
    let rows = scans(3);
    let held = [5, 6];
    println!("{:?}", assign(&rows, &held));
    for (name, equal) in [("scan", false), ("ticket", true)] {
        let [a, c] = forecasts(&rows, &held, 2, equal);
        println!("One vote per {name:<6}  A = {a:.1} min   C = {c:.1} min");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn within_and_across_scans() {
        let x = scans(3);
        let s = assign(&x, &[5, 6]);
        assert_eq!(s[&13], Side::Exclude);
        assert_eq!(s[&14], Side::Exclude);
        assert_eq!(s[&11], Side::Train);
        assert_eq!(s[&12], Side::Test);
        let t = assign(&x, &[2, 5, 6]);
        assert_eq!(t[&13], Side::Test);
        assert_eq!(t[&11], Side::Exclude);
    }

    #[test]
    fn credit_and_coverage() {
        for n in 1..=9 {
            let mut x = scans(n);
            for held in [&[5, 6][..], &[2, 5, 6][..]] {
                let s = assign(&x, held);
                assert_eq!(s.len(), 7);
                let team = |side| {
                    x.iter()
                        .filter(|q| s[&q.ticket] == side)
                        .flat_map(|q| q.crew)
                        .collect::<BTreeSet<_>>()
                };
                assert!(team(Side::Train).is_disjoint(&team(Side::Test)));
                for alpha in 0..=4 {
                    for equal in [false, true] {
                        let k = if held.contains(&2) {
                            0.0
                        } else if equal {
                            1.0
                        } else {
                            n as f64
                        };
                        let p = (170.0 + k * 10.0) / (2.0 + k);
                        let a = f64::from(alpha);
                        let f = (70.0 + k * 10.0 + a * p) / (1.0 + k + a);
                        let [actual, fallback] = forecasts(&x, held, alpha, equal);
                        assert!((f - actual).abs() < 1e-10 && (p - fallback).abs() < 1e-10);
                        x.reverse();
                        assert_eq!([actual, fallback], forecasts(&x, held, alpha, equal));
                    }
                }
            }
        }
    }

    #[test]
    fn labels_outside_training_do_not_matter() {
        let mut x = scans(3);
        let held = [2, 5, 6];
        let before = forecasts(&x, &held, 2, true);
        let route = assign(&x, &held);
        for r in &mut x {
            if route[&r.ticket] != Side::Train {
                r.time = Some(999);
            }
        }
        assert_eq!(forecasts(&x, &held, 2, true), before);
    }
}
