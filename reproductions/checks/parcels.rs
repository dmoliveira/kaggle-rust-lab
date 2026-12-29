//! rustc --edition 2024 -D warnings parcels.rs && ./parcels
//! Exact paired route resampling. All deliveries and forecasts are invented.

const WEIGHTS: [u32; 3] = [10, 7, 3];
const ROUTES: [u32; 4] = [4, 9, 20, 31];
// Route, observed late, and three estimates in whole percentage points.
const DATA: [(u32, bool, [u32; 3]); 8] = [
    (20, false, [9, 12, 44]),
    (9, true, [92, 86, 60]),
    (20, true, [82, 79, 54]),
    (31, false, [21, 20, 48]),
    (9, false, [54, 52, 15]),
    (9, true, [47, 45, 97]),
    (4, true, [90, 87, 62]),
    (31, false, [12, 11, 40]),
];

#[derive(Debug, Clone, Copy)]
struct Scores {
    auc: Option<f64>,
    brier: f64,
    log_loss: f64,
}

#[derive(Debug, Default, PartialEq)]
struct Counts {
    wins: [u32; 3],
    ties: [u32; 3],
    missing_auc: u32,
    both_losses_lower: u32,
}

fn score(weights: [u32; 3], copies: [u32; 4]) -> Scores {
    let denominator = 100 * weights.iter().sum::<u32>();
    let forecasts = DATA.map(|(route, late, values)| {
        let n = copies[ROUTES.iter().position(|&id| id == route).unwrap()];
        let numerator = (0..3).map(|k| weights[k] * values[k]).sum::<u32>();
        (n, late, numerator)
    });
    let (mut twice_hits, mut pairs, mut total) = (0u32, 0u32, 0u32);
    let (mut brier, mut log_loss) = (0., 0.);
    for (n, late, a) in forecasts {
        let p = f64::from(a) / f64::from(denominator);
        let correct = if late { p } else { 1. - p };
        total += n;
        brier += f64::from(n) * (1. - correct).powi(2);
        log_loss -= f64::from(n) * correct.ln();
        if !late {
            continue;
        }
        for (m, other_late, b) in forecasts {
            if !other_late {
                // Both scores have the same denominator. Compare integers for ties.
                twice_hits += n * m * (u32::from(a > b) + u32::from(a >= b));
                pairs += n * m;
            }
        }
    }
    assert!(total > 0);
    Scores {
        auc: (pairs > 0).then(|| f64::from(twice_hits) / f64::from(2 * pairs)),
        brier: brier / f64::from(total),
        log_loss: log_loss / f64::from(total),
    }
}

// A base-four number represents a sequence of four route selections.
// A selected route contributes all its parcels on each appearance.
fn copies(mut draw: u32) -> [u32; 4] {
    let mut counts = [0; 4];
    for _ in 0..4 {
        counts[(draw % 4) as usize] += 1;
        draw /= 4;
    }
    counts
}

fn compare(member: usize) -> (Scores, Scores, Counts) {
    let mut reduced = WEIGHTS;
    reduced[member] = 0;
    let mut results = Counts::default();
    for draw in 0..256 {
        let multiplicities = copies(draw);
        let before = score(reduced, multiplicities);
        let after = score(WEIGHTS, multiplicities);
        let db = before.brier - after.brier;
        let dl = before.log_loss - after.log_loss;
        results.both_losses_lower += u32::from(db > 0. && dl > 0.);
        let gains = [
            after.auc.zip(before.auc).map(|(x, y)| x - y),
            Some(db),
            Some(dl),
        ];
        for (k, gain) in gains.into_iter().enumerate() {
            match gain {
                None => results.missing_auc += 1,
                Some(x) if x.abs() < 1e-13 => results.ties[k] += 1,
                Some(x) if x > 0. => results.wins[k] += 1,
                _ => {}
            }
        }
    }
    (score(reduced, [1; 4]), score(WEIGHTS, [1; 4]), results)
}

fn main() {
    println!("Scores are ROC AUC, Brier score, and log loss, in that order.");
    for (k, name) in ["A", "B", "C"].iter().enumerate() {
        let (before, after, counts) = compare(k);
        println!("Add {name}\n{before:.7?} → {after:.7?}\n{counts:?}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_check_all_omissions() {
        for (k, wins, ties, both) in [
            (0, [0, 149, 189], 254, 149),
            (1, [0, 85, 121], 254, 85),
            (2, [175, 175, 95], 79, 95),
        ] {
            let (before, after, result) = compare(k);
            assert_eq!(
                result,
                Counts {
                    wins,
                    ties: [ties, 0, 0],
                    missing_auc: 2,
                    both_losses_lower: both
                }
            );
            assert_eq!(before.auc, Some(if k == 2 { 15. / 16. } else { 1. }));
            assert_eq!(after.auc, Some(1.0));
            assert!((after.brier - 0.080956).abs() < 1e-12);
            assert!((after.log_loss - 0.3096300122507707).abs() < 1e-12);
            if k == 2 {
                assert!((before.brier - 0.08741868512110729).abs() < 1e-12);
                assert!((before.log_loss - 0.30457068259254566).abs() < 1e-12);
            }
        }
    }

    #[test]
    fn all_draws_preserve_their_multiplicities() {
        use std::collections::BTreeSet;
        let mut unique = BTreeSet::new();
        for n in 0..256 {
            let groups = copies(n);
            assert_eq!(groups.iter().sum::<u32>(), 4);
            unique.insert(groups);
            let valid = groups[0] != 4 && groups[3] != 4;
            assert_eq!(score(WEIGHTS, groups).auc.is_some(), valid);
        }
        assert_eq!(unique.len(), 35);
    }
}
