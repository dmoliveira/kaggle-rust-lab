//! Three draws of whole train services. The browser computes a centered
//! sum from totals. Here we add squared pairwise differences instead.
use std::io::{self, Write};

fn reduce(top: u64, bottom: u64) -> Option<(u64, u64)> {
    if bottom == 0 {
        return None;
    }
    let (mut a, mut b) = (top, bottom);
    while b != 0 {
        (a, b) = (b, a % b);
    }
    Some((top / a, bottom / a))
}

#[derive(Debug, PartialEq, Eq)]
struct Draw {
    stops: u64,
    sum: u64,
    spread: u64,
    gain: Option<(u64, u64)>,
}

fn score(route: &str, late: u64, error: u64) -> Draw {
    assert!(route.len() == 3 && (10..=150).contains(&late) && error <= 3);
    let mut delays = Vec::with_capacity(6);
    for ch in route.bytes() {
        match ch {
            b'A' => delays.extend([0u64, 2]),
            b'B' => delays.push(10),
            b'C' => delays.push(late),
            _ => panic!("unknown service"),
        }
    }
    let stops = delays.len() as u64;
    // Pairwise sum = n times the centered target sum of squares.
    let mut spread = 0;
    let mut reduction = 0;
    for (i, &y) in delays.iter().enumerate() {
        for &x in &delays[..i] {
            spread += x.abs_diff(y).pow(2);
        }
        let (old, new) = (y + error, y);
        reduction += y.abs_diff(old).pow(2) - y.abs_diff(new).pow(2);
    }
    Draw {
        stops,
        sum: delays.iter().sum(),
        spread,
        gain: reduce(stops * reduction, spread),
    }
}

fn routes() -> impl Iterator<Item = String> {
    (0..27).map(|q| {
        [q / 9, q / 3 % 3, q % 3]
            .map(|k| char::from(b'A' + k))
            .into_iter()
            .collect()
    })
}

fn main() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    writeln!(
        out,
        "late,error,draw,stops,total,spread,numerator,denominator"
    )?;
    for late in 10..=150 {
        for error in 0..=3 {
            for route in routes() {
                let r = score(&route, late, error);
                let (a, b) = r.gain.unwrap_or((0, 0));
                writeln!(
                    out,
                    "{late},{error},{route},{},{},{},{a},{b}",
                    r.stops, r.sum, r.spread
                )?;
            }
        }
    }
    out.flush()
}

#[test]
fn original_and_repeated_lines() {
    assert_eq!(
        score("ABC", 102, 1),
        Draw {
            stops: 4,
            sum: 114,
            spread: 29036,
            gain: Some((4, 7259))
        }
    );
    assert_eq!(score("ABB", 102, 1).gain, Some((4, 83)));
    assert_eq!(score("AAA", 102, 1).gain, Some((1, 1)));
    assert_eq!(score("ACC", 102, 1).gain, Some((4, 10203)));
    assert_eq!(score("CBC", 102, 1).gain, Some((9, 16928)));
}
#[test]
fn constants_remain_undefined() {
    for error in 0..=3 {
        for (late, n) in [(102, 2), (10, 8)] {
            assert_eq!(
                routes()
                    .filter(|s| score(s, late, error).gain.is_none())
                    .count(),
                n
            );
        }
    }
}
#[test]
fn permutations_preserve_the_fraction() {
    for mut s in routes() {
        let r = score(&s, 102, 1);
        let c = s.remove(0);
        s.push(c);
        assert_eq!(score(&s, 102, 1), r);
    }
}
#[test]
fn squared_error_and_no_change() {
    assert_eq!(score("ABC", 102, 2).gain, Some((16, 7259)));
    assert_eq!(score("AAA", 102, 3).gain, Some((9, 1)));
    assert_eq!(score("AAA", 102, 0).gain, Some((0, 1)));
}
#[test]
fn conditional_summary() {
    let mut g: Vec<_> = routes().filter_map(|s| score(&s, 102, 1).gain).collect();
    g.sort_by(|(a, b), (c, d)| (a * d).cmp(&(c * b)));
    assert_eq!(g.len(), 25);
    assert_eq!(g[12], (4, 7259));
    g.dedup();
    assert_eq!(g.len(), 7);
}
