//! Six invented routes. Verify linked endpoints and a paired average precision comparison.
use sklearn_rust::{
    Labels, Vector,
    metrics::PairedAveragePrecisionBootstrap,
    model_selection::{endpoint_groups, group_k_fold},
};
use std::collections::{BTreeMap, BTreeSet};
use tabrivet::WeightedBinaryScores;

const FROM: [usize; 6] = [10, 20, 30, 50, 60, 80];
const TO: [usize; 6] = [20, 30, 40, 60, 70, 90];
const LABEL: [usize; 6] = [1, 0, 1, 1, 0, 0];
const FIRST: [u32; 6] = [90, 40, 80, 45, 75, 35];
const SECOND: [u32; 6] = [65, 65, 45, 92, 25, 35];

fn shared(folds: &[usize], columns: &[&[usize]]) -> Vec<usize> {
    let mut by_id: BTreeMap<_, BTreeSet<_>> = BTreeMap::new();
    for column in columns {
        for (&id, &fold) in column.iter().zip(folds) {
            by_id.entry(id).or_default().insert(fold);
        }
    }
    by_id
        .into_iter()
        .filter_map(|(k, v)| (v.len() > 1).then_some(k))
        .collect()
}

fn splits() -> Vec<usize> {
    let loose = [0, 1, 2, 0, 1, 2];
    assert!(shared(&loose, &[&FROM]).is_empty());
    assert!(shared(&loose, &[&TO]).is_empty());
    assert_eq!(shared(&loose, &[&FROM, &TO]), [20, 30, 60]);
    let g = endpoint_groups(&FROM, &TO).unwrap();
    assert_eq!(g, [10, 10, 10, 50, 50, 80]);
    assert_eq!(g, endpoint_groups(&TO, &FROM).unwrap());
    assert!(group_k_fold(&g, 4, 17).is_err());
    let mut folded = vec![usize::MAX; 6];
    for (k, s) in group_k_fold(&g, 3, 17).unwrap().iter().enumerate() {
        for &i in &s.test {
            assert_eq!(folded[i], usize::MAX);
            folded[i] = k;
        }
    }
    assert!(!folded.contains(&usize::MAX));
    assert!(shared(&folded, &[&FROM, &TO]).is_empty());
    let mut transfer = FROM;
    transfer[3] = 40;
    let linked = endpoint_groups(&transfer, &TO).unwrap();
    assert_eq!(linked, [10, 10, 10, 10, 10, 80]);
    assert_eq!(shared(&loose, &[&transfer, &TO]), [20, 30, 40, 60]);
    assert!(group_k_fold(&linked, 3, 17).is_err());
    assert!(group_k_fold(&linked, 2, 17).is_ok());
    println!("Separate columns flag 0 and 0. Together they flag 3. Grouping flags 0.");
    g
}

// Count each positive at its own cutoff. All tied rows enter the count together.
fn by_threshold(scores: &[u32], w: &[usize]) -> Option<f64> {
    let positive: usize = (0..6).filter(|&i| LABEL[i] == 1).map(|i| w[i]).sum();
    if positive == 0 {
        return None;
    }
    let mut result = 0.;
    for i in 0..6 {
        if w[i] == 0 || LABEL[i] == 0 {
            continue;
        }
        let (mut hits, mut total) = (0, 0);
        for j in 0..6 {
            if scores[j] >= scores[i] {
                hits += w[j] * LABEL[j];
                total += w[j];
            }
        }
        result += (hits * w[i]) as f64 / (total * positive) as f64;
    }
    Some(result)
}
fn tab(scores: &[u32], w: &[usize]) -> Option<f64> {
    let mut t = WeightedBinaryScores::new();
    for i in 0..6 {
        let p = scores[i] as f64 / 100.;
        t.push_probabilities(LABEL[i], &[1. - p, p], w[i] as f64)
            .unwrap();
    }
    let ap = t.finish().unwrap().average_precision;
    let exact = by_threshold(scores, w);
    assert_eq!(ap.is_some(), exact.is_some());
    if let (Some(a), Some(b)) = (ap, exact) {
        assert!((a - b).abs() < 1e-14);
    }
    ap
}

fn main() {
    let groups = splits();
    let probabilities = |s: [u32; 6]| Vector::from(s.map(|x| x as f64 / 100.).to_vec());
    let plan = PairedAveragePrecisionBootstrap::new(
        &Labels::from(LABEL.to_vec()),
        &probabilities(FIRST),
        &probabilities(SECOND),
        &groups,
    )
    .unwrap();
    assert_eq!(plan.groups(), [10, 50, 80]);
    let index: Vec<_> = groups
        .iter()
        .map(|g| plan.groups().binary_search(g).unwrap())
        .collect();
    let mut tally = [0; 4];
    for mut i in 0..27 {
        let mut copies = [0; 3];
        for _ in 0..3 {
            copies[i % 3] += 1;
            i /= 3;
        }
        let w = index.iter().map(|&j| copies[j]).collect::<Vec<_>>();
        match (
            tab(&FIRST, &w),
            tab(&SECOND, &w),
            plan.difference(&copies).unwrap(),
        ) {
            (Some(a), Some(b), Some(delta)) => {
                assert!((a - b - delta).abs() < 1e-14);
                if copies == [1, 1, 1] {
                    assert!((a - 11. / 12.).abs() < 1e-14 && (b - 29. / 36.).abs() < 1e-14)
                }
                if copies == [1, 2, 0] {
                    assert!((a - 5. / 6.).abs() < 1e-14 && (b - 71. / 80.).abs() < 1e-14)
                }
                tally[if delta > 0. {
                    0
                } else if delta < 0. {
                    1
                } else {
                    2
                }] += 1;
            }
            (None, None, None) => {
                assert_eq!(copies, [0, 0, 3]);
                tally[3] += 1;
            }
            _ => panic!("Inconsistent handling of a draw with no positives"),
        }
    }
    assert_eq!(tally, [16, 10, 0, 1]);
    println!("27 ordered draws. A 16, B 10, tied 0, undefined 1.");
}
