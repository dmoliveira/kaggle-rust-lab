use std::collections::{BTreeMap, BTreeSet};
use tabrivet::data::GroupFolds;

// Each pair of labs shares two instruments. The next pair uses different instruments.
// A held-out record should have neither its lab nor its instrument in training.
fn plan(keys: &[usize], seed: u64) -> Vec<usize> {
    let mut counts = BTreeMap::new();
    for &k in keys {
        *counts.entry(k).or_insert(0u64) += 1;
    }
    let p = GroupFolds::from_counts(counts, 4, seed).unwrap();
    assert!(p.sizes().iter().all(|s| s.rows == 4));
    keys.iter().map(|k| p.fold(k).unwrap()).collect()
}
fn exposure(f: &[usize], a: &[usize], b: &[usize]) -> (usize, usize) {
    let broken = |ids: &[usize]| {
        let mut places: BTreeMap<usize, BTreeSet<usize>> = BTreeMap::new();
        for (&id, &k) in ids.iter().zip(f) {
            places.entry(id).or_default().insert(k);
        }
        places.values().filter(|s| s.len() > 1).count()
    };
    (broken(a), broken(b))
}
fn main() {
    let lab: Vec<_> = (0..16).map(|i| i / 2).collect();
    let tool: Vec<_> = (0..16).map(|i| 2 * (i / 4) + i % 2).collect();
    let pair: Vec<_> = lab.iter().zip(&tool).map(|(a, b)| 8 * a + b).collect();
    // Known connected-component IDs for this small layout.
    let component: Vec<_> = lab.iter().map(|a| a / 2).collect();
    for (name, ids) in [
        ("lab", &lab),
        ("instrument", &tool),
        ("pair", &pair),
        ("component", &component),
    ] {
        let run = |seed| exposure(&plan(ids, seed), &lab, &tool);
        let leaked = (0..64).filter(|&s| run(s) != (0, 0)).count();
        println!(
            "{name}: split_ids_at_42={:?} exposed_plans={leaked}/64 rows_per_fold=4",
            run(42)
        );
        if name == "component" {
            assert_eq!(leaked, 0)
        } else {
            assert!(leaked > 0)
        }
    }
    let mut reversed = component.clone();
    reversed.reverse();
    let mut assignments = plan(&reversed, 42);
    assignments.reverse();
    assert_eq!(assignments, plan(&component, 42));
}
