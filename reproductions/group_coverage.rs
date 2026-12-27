// All inputs are synthetic. A group is a batch of four measurements.
use tabrivet::{ClassificationScores, data::GroupFolds};

fn report(label: &str, assignment: &[usize]) {
    let mut rows = [0usize; 5];
    let mut positives = [0usize; 5];
    let mut missing_auc = 0;
    for k in 0..5 {
        let mut scores = ClassificationScores::new(2).unwrap();
        for (g, &fold) in assignment.iter().enumerate() {
            if fold != k {
                continue;
            }
            for j in 0..4 {
                // Five positive-bearing groups. One positive row in each.
                let y = usize::from(g < 5 && j == 0);
                positives[k] += y;
                rows[k] += 1;
                scores.push_probabilities_f64(y, &[0.5, 0.5]).unwrap();
            }
        }
        let auc = scores.finish().unwrap().roc_auc;
        if auc.is_none() {
            missing_auc += 1;
        }
        if positives[k] > 0 {
            assert_eq!(auc, Some(0.5));
        }
    }
    assert_eq!(rows, [16; 5]);
    assert_eq!(positives.iter().sum::<usize>(), 5);
    println!("{label}: n={rows:?} positives={positives:?} missing_auc={missing_auc}");
}

fn main() {
    let plan = GroupFolds::from_counts((0usize..20).map(|g| (g, 4)), 5, 42).unwrap();
    let split: Vec<_> = (0..20).map(|g| plan.fold(&g).unwrap()).collect();
    report("from_counts", &split);
    let invalid = (0..64)
        .filter(|&seed| {
            let f = GroupFolds::from_counts((0usize..20).map(|g| (g, 4)), 5, seed).unwrap();
            let mut coverage = [false; 5];
            for g in 0..5 {
                coverage[f.fold(&g).unwrap()] = true;
            }
            coverage.contains(&false)
        })
        .count();
    println!("seeds with a positive-free test fold: {invalid}/64");
    // This feasible assignment uses only the structure of this particular fixture.
    let witness: Vec<_> = (0..20).map(|g| g % 5).collect();
    report("feasible", &witness);
}
