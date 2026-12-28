//! Cross-check two new binary group splitters and the prior size-only baselines.
use sklearn_rust::{
    Labels,
    model_selection::{group_k_fold, stratified_group_k_fold_with_coverage},
};
use std::collections::BTreeMap;
use tabrivet::data::GroupFolds;

fn counts(group: &[usize], target: &Labels) -> BTreeMap<usize, [u64; 2]> {
    let mut map = BTreeMap::new();
    for (&key, &label) in group.iter().zip(target) {
        map.entry(key).or_insert([0, 0])[label] += 1;
    }
    map
}
fn check(group: &[usize], target: &Labels, folds: &[usize], k: usize) -> Vec<[usize; 2]> {
    assert_eq!(folds.len(), group.len());
    let mut map = BTreeMap::new();
    let mut result = vec![[0, 0]; k];
    for ((&g, &y), &f) in group.iter().zip(target).zip(folds) {
        assert_eq!(*map.entry(g).or_insert(f), f);
        result[f][y] += 1;
    }
    let positives = target.sum();
    assert!(
        result
            .iter()
            .all(|&[n, p]| n > 0 && p > 0 && p < positives && n < target.len() - positives)
    );
    result
}
pub fn plans(group: &[usize], target: &Labels, k: usize, seed: u32) -> [Vec<usize>; 2] {
    let plan = GroupFolds::from_binary_counts(counts(group, target), k, seed.into()).unwrap();
    let t: Vec<usize> = group.iter().map(|g| plan.plan.fold(g).unwrap()).collect();
    let split = stratified_group_k_fold_with_coverage(target, group, k, seed).unwrap();
    split.require_all_classes().unwrap();
    let mut s = vec![usize::MAX; target.len()];
    for (f, pair) in split.splits.iter().enumerate() {
        assert_eq!(pair.train.len() + pair.test.len(), target.len());
        for &v in &pair.test {
            assert_eq!(s[v], usize::MAX);
            s[v] = f;
        }
        assert!(pair.train.iter().all(|&i| s[i] != f));
    }
    let (a, b) = (check(group, target, &t, k), check(group, target, &s, k));
    for j in 0..k {
        let u = &plan.coverage[j];
        let v = &split.coverage[j];
        assert!(u.validation.auc_defined() && u.train.auc_defined());
        assert_eq!(
            a[j],
            [
                u.validation.negative as usize,
                u.validation.positive as usize
            ]
        );
        assert_eq!(b[j], [v.test_counts[&0], v.test_counts[&1]]);
        for (c, total) in [target.len() - target.sum(), target.sum()]
            .into_iter()
            .enumerate()
        {
            assert_eq!(v.test_counts[&c] + v.train_counts[&c], total);
            let train = [u.train.negative, u.train.positive][c] as usize;
            assert_eq!(train + a[j][c], total);
        }
    }
    [t, s]
}
pub fn smoke() {
    let group: Vec<_> = (0..80).map(|i| i / 4).collect();
    let y = Labels::from_shape_fn(80, |i| usize::from(group[i] < 5 && i % 4 == 0));
    let impossible = Labels::from_shape_fn(80, |i| usize::from(group[i] < 4 && i % 4 == 0));
    let mut missing = [0; 2];
    for seed in 0u32..64 {
        let a = GroupFolds::from_counts((0usize..20).map(|g| (g, 4)), 5, seed.into()).unwrap();
        let b = group_k_fold(&group, 5, seed).unwrap();
        let mut carriers = [0; 5];
        for g in 0..5 {
            carriers[a.fold(&g).unwrap()] += 1;
        }
        missing[0] += usize::from(carriers.contains(&0));
        missing[1] += usize::from(b.iter().any(|s| s.test.iter().all(|&i| y[i] == 0)));
        let pair = plans(&group, &y, 5, seed);
        assert_eq!(pair, plans(&group, &y, 5, seed));
        assert!(
            GroupFolds::from_binary_counts(counts(&group, &impossible), 5, seed.into()).is_err()
        );
        let rejected = stratified_group_k_fold_with_coverage(&impossible, &group, 5, seed).unwrap();
        assert!(rejected.require_all_classes().is_err());
    }
    println!(
        "size-only splits with missing positives, TabRivet and Scikit-learn in Rust {missing:?} of 64"
    );
    println!("class-aware splits with missing positives [0, 0] of 64");
    println!("both reported insufficient groups for four positive batches in five folds");
}
fn spread() {
    // Equal group sizes allow a perfectly balanced solution. All groups stay intact.
    let group: Vec<usize> = (0..1000).map(|i| i / 2).collect();
    let y = Labels::from_shape_fn(1000, |i| usize::from(i % 2 == 0 && i / 2 < 65));
    let mut extremes = [[usize::MAX, 0]; 2];
    for seed in 0..64 {
        for (m, ids) in plans(&group, &y, 5, seed).iter().enumerate() {
            for [n, p] in check(&group, &y, ids, 5) {
                assert_eq!(n + p, 200);
                extremes[m][0] = extremes[m][0].min(p);
                extremes[m][1] = extremes[m][1].max(p);
            }
        }
    }
    println!("65 positives over five folds, ranges [minimum, maximum] per library {extremes:?}");
}
fn main() {
    if std::env::args().nth(1).as_deref() == Some("--assignments") {
        let g: Vec<_> = (0..80).map(|i| i / 4).collect();
        let y = Labels::from_shape_fn(80, |i| usize::from(g[i] < 5 && i % 4 == 0));
        for seed in 0..64 {
            let pair = plans(&g, &y, 5, seed);
            for (key, plan) in ["tr", "sk"].into_iter().zip(pair) {
                let code: String = plan
                    .iter()
                    .step_by(4)
                    .map(|f| char::from(b'0' + *f as u8))
                    .collect();
                println!("{key} {seed} {code}");
            }
        }
        return;
    }
    smoke();
    spread();
}
