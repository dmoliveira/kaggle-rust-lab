//! Four invented weather station kits, with three represented in the log.
//! This small oracle scans the other kits directly. No model or dependency is required.
type Line = (usize, usize, u32); // kit, part, quantity

fn log(west: u32) -> [Line; 5] {
    [(0, 0, 2), (0, 0, 1), (2, 1, 1), (3, 0, west), (3, 2, 0)]
}

fn units(lines: &[Line], part: usize, excluded: Option<usize>) -> u32 {
    lines
        .iter()
        .filter(|&&(kit, item, _)| Some(kit) != excluded && item == part)
        .map(|&(_, _, n)| n)
        .sum()
}

fn outside(lines: &[Line]) -> Vec<u32> {
    lines
        .iter()
        .map(|&(kit, part, _)| units(lines, part, Some(kit)))
        .collect()
}

fn summarize(values: &[u32]) -> (usize, u32, f64, u32) {
    if values.is_empty() {
        return (0, 0, 0., 0);
    }
    (
        values.len(),
        *values.iter().min().unwrap(),
        f64::from(values.iter().sum::<u32>()) / values.len() as f64,
        *values.iter().max().unwrap(),
    )
}

#[test]
fn other_lines_can_reveal_the_same_kit() {
    for west in 0..=9 {
        let lines = log(west);
        let row_only = lines.map(|(_, part, n)| units(&lines, part, None) - n);
        assert_eq!(row_only, [west + 1, west + 2, 0, 3, 0]);
        assert_eq!(outside(&lines), [west, west, 0, 3, 0]);
        assert_eq!(
            [0, 1, 2, 3].map(|part| units(&lines, part, None)),
            [3 + west, 1, 0, 0]
        );
    }
}

#[test]
fn a_kit_cannot_change_its_own_feature() {
    for west in 0..=9 {
        let lines = log(west);
        let baseline = outside(&lines);
        for (edit, &(kit, part, _)) in lines.iter().enumerate() {
            let mut copy = lines;
            copy[edit].2 += 7;
            let changed = outside(&copy);
            for (i, &(k, p, _)) in lines.iter().enumerate() {
                let shift = if k != kit && p == part { 7 } else { 0 };
                assert_eq!(changed[i], baseline[i] + shift);
            }
        }
    }
}

#[test]
fn empty_log_is_different_from_one_observed_zero() {
    let lines = log(3);
    let counts = outside(&lines);
    let offsets = [0, 2, 2, 3, 5];
    let summaries: Vec<_> = offsets
        .windows(2)
        .enumerate()
        .map(|(kit, range)| {
            let span = range[0]..range[1];
            assert!(lines[span.clone()].iter().all(|r| r.0 == kit));
            summarize(&counts[span])
        })
        .collect();
    assert_eq!(
        summaries,
        [(2, 3, 3., 3), (0, 0, 0., 0), (1, 0, 0., 0), (2, 0, 1.5, 3)]
    );
}
