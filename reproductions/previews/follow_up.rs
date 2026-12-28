//! Run with python3 scripts/verify_extensions.py --example follow_up.
//! Three independent checks on the eight invented pumps in follow_up.py.
//! The examples are deliberately tiny. A full ranking query must fit before
//! using the training sampler as an exact counter.
use sklearn_rust::survival::{RiskDirection, RiskSet, within_stratum_concordance};
use tabrivet::{
    RankWeighting,
    ranking::{PAIRS_PER_QUERY, ranknet_pairs},
};

const STOP: [u8; 8] = [1, 1, 1, 3, 4, 2, 3, 4];
const FAILED: [bool; 8] = [true, false, true, true, false, true, false, true];
const A: [i32; 8] = [5, 5, 4, 3, 1, 1, 3, 2];
const B: [i32; 8] = [2, 1, 2, 4, 3, 4, 3, 1];
type Checked<T> = Result<T, Box<dyn std::error::Error>>;
type Edges = Vec<(usize, usize)>;

fn risk_pairs(ids: &[usize]) -> Checked<Edges> {
    let times: Vec<_> = ids.iter().map(|&i| f64::from(STOP[i])).collect();
    let events: Vec<_> = ids.iter().map(|&i| FAILED[i]).collect();
    let rows = RiskSet::new(&times, &events, &[1., 2., 3., 4.])?;
    // At each cut, pair its failures with rows known to be working
    // through that cut. Failures at the same cut are left unordered.
    let mut pairs = vec![];
    for a in rows.rows().filter(|r| r.failed) {
        for b in rows
            .rows()
            .filter(|r| !r.failed && r.interval == a.interval)
        {
            pairs.push((a.row, b.row));
        }
    }
    pairs.sort_unstable();
    Ok(pairs)
}
fn query_pairs(ids: &[usize], score: &[i32; 8]) -> Checked<Edges> {
    let mut pairs = vec![];
    for (i, &a) in ids.iter().enumerate() {
        if !FAILED[a] {
            continue;
        }
        let mut rows = vec![i];
        for (j, &b) in ids.iter().enumerate() {
            if STOP[b] > STOP[a] || (STOP[b] == STOP[a] && !FAILED[b]) {
                rows.push(j);
            }
        }
        if rows.len() == 1 {
            continue;
        }
        assert!(rows.len() - 1 <= PAIRS_PER_QUERY);
        let mut grades = vec![0; rows.len()];
        grades[0] = 1;
        let pred: Vec<_> = rows.iter().map(|&j| score[ids[j]] as f32).collect();
        let q = ranknet_pairs(&grades, &pred, 399, RankWeighting::Uniform)?;
        assert_eq!(q.pairs.len(), rows.len() - 1);
        for edge in q.pairs {
            pairs.push((rows[edge.higher], rows[edge.lower]));
        }
    }
    pairs.sort_unstable();
    Ok(pairs)
}
fn twice(ids: &[usize], pairs: &Edges, score: &[i32; 8]) -> i64 {
    pairs
        .iter()
        .map(|&(i, j)| {
            let (a, b) = (score[ids[i]], score[ids[j]]);
            2 * i64::from(a > b) + i64::from(a == b)
        })
        .sum()
}
fn block(ids: &[usize]) -> Checked<(i64, i64, i64)> {
    let p = risk_pairs(ids)?;
    for scores in [&A, &B] {
        assert_eq!(p, query_pairs(ids, scores)?);
        let inverted = scores.map(|v| -v);
        assert_eq!(
            twice(ids, &p, scores) + twice(ids, &p, &inverted),
            2 * p.len() as i64
        );
        let mut rev = ids.to_vec();
        rev.reverse();
        assert_eq!(
            twice(&rev, &risk_pairs(&rev)?, scores),
            twice(ids, &p, scores)
        );
    }
    assert_eq!(twice(ids, &p, &[0; 8]), p.len() as i64);
    Ok((p.len() as i64, twice(ids, &p, &A), twice(ids, &p, &B)))
}

type Tally = (i64, i64, i64);
fn draws(start: usize, n: usize) -> Checked<Vec<(Vec<usize>, Tally)>> {
    (0..n.pow(n as u32))
        .map(|mut seed| {
            let ids: Vec<_> = (0..n)
                .map(|_| {
                    let i = seed % n;
                    seed /= n;
                    start + i
                })
                .collect();
            let counts = block(&ids)?;
            Ok((ids, counts))
        })
        .collect()
}
fn same(actual: Option<f64>, expected: Option<f64>) {
    match (actual, expected) {
        (None, None) => (),
        (Some(a), Some(b)) => assert!((a - b).abs() < 1e-12, "{a} vs {b}"),
        _ => panic!("Support differs"),
    }
}
fn compare(left: &[usize], right: &[usize], l: Tally, r: Tally) -> Checked<()> {
    let ids: Vec<_> = left.iter().chain(right).copied().collect();
    let days: Vec<_> = ids.iter().map(|&i| f64::from(STOP[i])).collect();
    let event: Vec<_> = ids.iter().map(|&i| FAILED[i]).collect();
    let group: Vec<_> = ids.iter().map(|&i| usize::from(i >= 5)).collect();
    let supported = usize::from(l.0 > 0) + usize::from(r.0 > 0);
    for (rows, a, b) in [(&A, l.1, r.1), (&B, l.2, r.2)] {
        let risk: Vec<_> = ids.iter().map(|&i| f64::from(rows[i])).collect();
        let v = within_stratum_concordance(
            &days,
            &event,
            &risk,
            &group,
            RiskDirection::HigherIsEarlier,
        )?;
        assert_eq!(
            (v.supported_groups, v.unsupported_groups),
            (supported, 2 - supported)
        );
        assert_eq!(v.require_complete().is_ok(), supported == 2);
        assert_eq!(v.groups.len(), 2);
        let mut sum = 0.;
        for (i, t, hits) in [(0, l.0, a), (1, r.0, b)] {
            assert_eq!(v.groups[i].group, i);
            let counts = &v.groups[i].counts;
            assert_eq!(counts.comparable, t as u128);
            assert_eq!(2 * counts.concordant + counts.tied, hits as u128);
            let value = (t > 0).then(|| hits as f64 / (2 * t) as f64);
            same(counts.score, value);
            sum += value.unwrap_or(0.);
        }
        same(
            v.macro_score,
            (supported > 0).then(|| sum / supported as f64),
        );
        same(
            v.pair_weighted_score,
            (supported > 0).then(|| (a + b) as f64 / (2 * (l.0 + r.0)) as f64),
        );
    }
    Ok(())
}
fn result(delta: i64, supported: bool) -> usize {
    if !supported {
        3
    } else {
        match delta.signum() {
            1 => 0,
            0 => 1,
            _ => 2,
        }
    }
}
fn main() -> Checked<()> {
    let a = block(&[0, 1, 2, 3, 4])?;
    let b = block(&[5, 6, 7])?;
    assert_eq!((a, b), ((7, 11, 6), (2, 0, 4)));
    compare(&[0, 1, 2, 3, 4], &[5, 6, 7], a, b)?;
    let q = draws(0, 5)?;
    let t = draws(5, 3)?;
    let mut equal_sites = [0; 4];
    let mut equal_pairs = [0; 4];
    for (left, l) in &q {
        let (p, a, b) = *l;
        for (right, h) in &t {
            let (r, c, d) = *h;
            compare(left, right, (p, a, b), (r, c, d))?;
            equal_sites[result((b - a) * r + (d - c) * p, p * r != 0)] += 1;
            equal_pairs[result(b - a + d - c, p + r != 0)] += 1;
        }
    }
    assert_eq!(equal_sites, [46980, 7560, 0, 29835]);
    assert_eq!(equal_pairs, [28800, 8640, 46080, 855]);
    println!(
        "{} draws. B wins / ties / A wins / undefined",
        q.len() * t.len()
    );
    println!("Equal sites (both required) {equal_sites:?}");
    println!("Equal pairs (any usable pair) {equal_pairs:?}");
    Ok(())
}
