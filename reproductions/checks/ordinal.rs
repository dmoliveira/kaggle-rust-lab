//! Reference calculation for ordinal probabilities on an uneven scale.
//! Compile this file directly with rustc --edition 2024 --test.
#![cfg(test)]

fn widths(values: &[f64], tails: &[f64]) -> Option<Vec<f64>> {
    if values.len() != tails.len() + 1
        || tails.is_empty()
        || !tails.iter().all(|p| (0.0..=1.0).contains(p))
    {
        return None;
    }
    let w: Vec<_> = values.windows(2).map(|v| v[1] - v[0]).collect();
    (w.iter().all(|&a| a.is_finite() && a > 0.) && (values.last()? - values[0]).is_finite())
        .then_some(w)
}

// Weighted projection of P(Y > v_i) onto a nonincreasing sequence.
fn project(values: &[f64], input: &[f64]) -> Option<Vec<f64>> {
    let w = widths(values, input)?;
    let mut pools = Vec::<(f64, f64, usize)>::new();
    for (&p, weight) in input.iter().zip(w) {
        pools.push((p * weight, weight, 1));
        while pools.len() >= 2 {
            let n = pools.len();
            let (l, a, m) = pools[n - 2];
            let (r, b, k) = pools[n - 1];
            if l / a >= r / b {
                break;
            }
            pools.truncate(n - 2);
            pools.push((l + r, a + b, m + k));
        }
    }
    Some(
        pools
            .into_iter()
            .flat_map(|(total, w, count)| std::iter::repeat_n(total / w, count))
            .collect(),
    )
}

fn masses(t: &[f64]) -> Vec<f64> {
    let mut edges = vec![1.];
    edges.extend(t);
    edges.push(0.);
    edges.windows(2).map(|p| p[0] - p[1]).collect()
}

fn mean(v: &[f64], p: &[f64]) -> f64 {
    v[0] + widths(v, p)
        .unwrap()
        .iter()
        .zip(p)
        .map(|(w, x)| w * x)
        .sum::<f64>()
}

fn distance(a: &[f64], b: &[f64], w: &[f64]) -> f64 {
    a.iter()
        .zip(b)
        .zip(w)
        .map(|((u, v), weight)| weight * (u - v).powi(2))
        .sum()
}

// Independent small-case oracle. Every optimal constant block has its weighted mean.
fn brute(p: &[f64], w: &[f64]) -> f64 {
    let mut best = f64::INFINITY;
    for cuts in 0..(1usize << (p.len() - 1)) {
        let mut start = 0;
        let mut proposed = vec![0.; p.len()];
        for end in 1..=p.len() {
            if end < p.len() && cuts & (1 << (end - 1)) == 0 {
                continue;
            }
            let avg =
                (start..end).map(|j| p[j] * w[j]).sum::<f64>() / w[start..end].iter().sum::<f64>();
            proposed[start..end].fill(avg);
            start = end;
        }
        if proposed.windows(2).all(|p| p[0] >= p[1]) {
            best = best.min(distance(p, &proposed, w));
        }
    }
    best
}

#[test]
fn one_negative_class_and_an_unchanged_mean() {
    let v = [0., 1., 3., 7.];
    let p = [0.9, 0.2, 0.8];
    let q = project(&v, &p).unwrap();
    assert!((masses(&p)[2] + 0.6).abs() < 1e-14);
    assert!(distance(&q, &[0.9, 0.6, 0.6], &[1., 1., 1.]) < 1e-26);
    assert!(distance(&masses(&q), &[0.1, 0.3, 0., 0.6], &[1.; 4]) < 1e-26);
    assert!((mean(&v, &q) - 4.5).abs() < 1e-14);
    assert!((mean(&v, &p) - 4.5).abs() < 1e-14);
    let unweighted = project(&[0., 1., 2., 3.], &p).unwrap();
    assert!((mean(&v, &unweighted) - 3.9).abs() < 1e-14);
    println!(
        "Negative mass {:.1} becomes {:.1}. Means {:.1} raw, {:.1} weighted, {:.1} equal weights.",
        masses(&p)[2],
        masses(&q)[2],
        mean(&v, &p),
        mean(&v, &q),
        mean(&v, &unweighted)
    );
}

#[test]
fn compare_every_pooling_on_three_scales() {
    let mut changed = 0;
    let mut forecasts = 0;
    let mut comparisons = 0;
    for v in [
        [0., 1., 2., 3., 4.],
        [-3., -2., 0., 4., 12.],
        [10., 14., 15., 31., 33.],
    ] {
        for code in 0..625usize {
            let p: Vec<_> = (0..4)
                .map(|i| ((code / 5usize.pow(i)) % 5) as f64 / 4.)
                .collect();
            let q = project(&v, &p).unwrap();
            let w = widths(&v, &p).unwrap();
            let probs = masses(&q);
            assert!(probs.iter().all(|x| *x >= 0.));
            assert!((probs.iter().sum::<f64>() - 1.).abs() < 1e-14);
            assert!((mean(&v, &q) - mean(&v, &p)).abs() < 1e-12);
            assert!(distance(&q, &project(&v, &q).unwrap(), &w) < 1e-24);
            assert!((distance(&p, &q, &w) - brute(&p, &w)).abs() < 1e-12);
            let crossed = p.windows(2).any(|a| a[0] < a[1]);
            assert_eq!(crossed, q != p);
            changed += usize::from(crossed);
            forecasts += 1;
            for label in 0..v.len() {
                let target: Vec<_> = (0..p.len()).map(|i| f64::from(i < label)).collect();
                assert!(distance(&q, &target, &w) <= distance(&p, &target, &w) + 1e-12);
                comparisons += 1;
            }
        }
    }
    assert_eq!((forecasts, changed, comparisons), (1875, 1665, 9375));
    println!(
        "{changed} of {forecasts} inputs repaired. {comparisons} weighted squared-loss comparisons."
    );
}

#[test]
fn reject_invalid_shapes_levels_and_probabilities() {
    let v = [0., 1., 3., 7.];
    let p = [0.9, 0.2, 0.8];
    for bad in [
        [0., 1., 1., 7.],
        [1., 0., 3., 7.],
        [0., 1., f64::NAN, 7.],
        [0., 1., 3., f64::INFINITY],
    ] {
        assert!(project(&bad, &p).is_none());
    }
    for bad in [f64::NAN, f64::INFINITY, -0.001, 1.001] {
        assert!(project(&v, &[0.8, bad, 0.2]).is_none());
    }
    assert!(project(&v, &p[..2]).is_none());
    assert!(project(&v[..1], &[]).is_none());
    assert_eq!(project(&v[..2], &[0.75]).unwrap(), [0.75]);
}
