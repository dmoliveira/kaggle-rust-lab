// Twenty synthetic batches of four rows. Five batches contain one positive.
use sklearn_rust::{
    Labels, Vector,
    metrics::roc_auc_score,
    model_selection::{Split, group_k_fold, stratified_k_fold},
};
use std::collections::BTreeSet;

fn audit(name: &str, splits: Vec<Split>, group: &[usize], y: &Labels) {
    let mut seen = vec![0u8; y.len()];
    let mut counts = Vec::new();
    let mut overlap = Vec::new();
    let mut undefined = 0;
    assert_eq!(splits.len(), 5);
    for s in splits {
        let tr: BTreeSet<_> = s.train.iter().map(|&i| group[i]).collect();
        let va: BTreeSet<_> = s.test.iter().map(|&i| group[i]).collect();
        overlap.push(tr.intersection(&va).count());
        for &i in &s.test {
            seen[i] += 1;
        }
        let labels = Labels::from_iter(s.test.iter().map(|&i| y[i]));
        let n = labels.len();
        assert_eq!(n, 16);
        counts.push(labels.sum());
        match roc_auc_score(&labels, &Vector::from_elem(n, 0.5)) {
            Ok(s) if s.is_finite() => assert_eq!(s, 0.5),
            _ => undefined += 1,
        }
    }
    assert!(seen.iter().all(|&n| n == 1));
    println!("{name} positives={counts:?} shared_groups={overlap:?} missing_auc={undefined}");
}

fn main() {
    let group: Vec<_> = (0..80).map(|i| i / 4).collect();
    let y = Labels::from_shape_fn(80, |i| usize::from(group[i] < 5 && i % 4 == 0));
    audit("group42", group_k_fold(&group, 5, 42).unwrap(), &group, &y);
    audit("group0", group_k_fold(&group, 5, 0).unwrap(), &group, &y);
    let invalid = (0..64)
        .filter(|&seed| {
            let f = group_k_fold(&group, 5, seed).unwrap();
            f.iter().any(|s| s.test.iter().all(|&i| y[i] == 0))
        })
        .count();
    println!("seeds with a positive-free test fold: {invalid}/64");
    audit(
        "stratified",
        stratified_k_fold(&y, 5, 42).unwrap(),
        &group,
        &y,
    );
    // Constructive witness for this particular fixture.
    let witness = (0..5)
        .map(|k| {
            let (test, train) = (0..80).partition(|&i| group[i] % 5 == k);
            Split { test, train }
        })
        .collect();
    audit("feasible", witness, &group, &y);
}
