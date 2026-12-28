//! Matched tests with a small, partially labeled local reference.
//! All examples are invented. The split and vote policies are reference implementations.
use sklearn_rust::model_selection::group_k_fold;
use std::collections::BTreeSet;
use tabrivet::ranking::neighbors;

fn set(v: impl IntoIterator<Item = usize>) -> BTreeSet<usize> {
    v.into_iter().collect()
}

// A query is fixed before masking the available reference. Repeated readings of
// one item stay on one side. Hidden support rows never move into the test set.
fn episodes() {
    let site: Vec<usize> = (0..24).map(|i| i / 8).collect();
    let item = |i: usize| 6 * site[i] + [0, 0, 1, 2, 3, 3, 4, 5][i % 8];
    let label = |i: usize| i % 8 / 4;
    let outer = group_k_fold(&site, 3, 71).unwrap();
    let mut tables = BTreeSet::new();
    let mut total = 0;
    for split in outer {
        let mut test = split.test;
        test.sort_unstable();
        let domain = site[test[0]];
        assert!(tables.insert(domain));
        assert_eq!((split.train.len(), test.len()), (16, 8));
        assert!(split.train.iter().all(|&i| site[i] != domain));
        assert!(test.iter().all(|&i| site[i] == domain));
        let unsafe_support = set([item(test[0]), item(test[4])]);
        let rest = set([item(test[1]), item(test[5])]);
        assert_eq!(unsafe_support.intersection(&rest).count(), 2);

        let query = test
            .iter()
            .copied()
            .filter(|&i| item(i) % 3 != 1)
            .collect::<Vec<_>>();
        let pool = test
            .iter()
            .copied()
            .filter(|&i| item(i) % 3 == 1)
            .collect::<Vec<_>>();
        assert_eq!(
            query.iter().map(|i| i % 8).collect::<Vec<_>>(),
            [0, 1, 3, 4, 5, 7]
        );
        assert_eq!(pool.iter().map(|i| i % 8).collect::<Vec<_>>(), [2, 6]);
        let query_items = set(query.iter().copied().map(item));
        assert_eq!(query_items.len(), 4);
        assert!(query_items.is_disjoint(&set(split.train.iter().copied().map(item))));
        for mask in 0_u8..4 {
            let (observed, hidden): (Vec<usize>, Vec<usize>) = pool
                .iter()
                .copied()
                .partition(|&i| mask & (1 << label(i)) != 0);
            assert_eq!(observed.len(), mask.count_ones() as usize);
            assert!(query_items.is_disjoint(&set(observed.iter().copied().map(item))));
            assert!(query_items.is_disjoint(&set(hidden.iter().copied().map(item))));
            assert_eq!(
                set(observed.iter().chain(&hidden).chain(&query).copied()),
                set(test.clone())
            );
            assert_eq!(query.iter().filter(|&&i| label(i) == 0).count(), 3);
            total += 1;
        }
    }
    assert_eq!((tables.len(), total), (3, 12));
    println!("3 outer domains, 12 episodes, 6 fixed query readings in each. Item overlaps 2 -> 0.");
}

// Current documented blend on all classes compared with an opt-in alternative
// that moves only the mass of the represented classes. A represented class can
// have zero votes. Coverage is determined by the entire reference, not top k.
fn mix(p: [f64; 3], labels: &[usize], hits: &[usize], w: f64, preserve: bool) -> [f64; 3] {
    assert!((0.0..=1.0).contains(&w));
    assert!(p.iter().all(|x| x.is_finite() && *x >= 0.0));
    assert!((p.iter().sum::<f64>() - 1.).abs() < 1e-12);
    assert!(labels.iter().all(|&y| y < 3));
    if hits.is_empty() || w == 0. {
        return p;
    }
    let available = set(labels.iter().copied());
    let total = if preserve {
        available.iter().map(|&i| p[i]).sum::<f64>()
    } else {
        1.
    };
    let mut out = p;
    for (i, x) in out.iter_mut().enumerate() {
        if !preserve || available.contains(&i) {
            let votes = hits.iter().filter(|&&row| labels[row] == i).count();
            *x = (1. - w) * p[i] + w * total * (votes as f64 / hits.len() as f64);
        }
    }
    assert!((out.iter().sum::<f64>() - 1.).abs() < 1e-12);
    out
}

fn near(a: [f64; 3], b: [f64; 3]) {
    assert!(a.iter().zip(b).all(|(x, y)| (x - y).abs() < 1e-12));
}

fn votes() {
    let ref_rows = [[1., 0.], [4., 3.], [3., 4.], [-1., 0.]];
    let hits: Vec<_> = neighbors(&[1., 0.], ref_rows, 3)
        .unwrap()
        .iter()
        .map(|x| x.0 as usize)
        .collect();
    assert_eq!(hits, [0, 1, 2]);
    let p = [0.2, 0.3, 0.5];
    let y = [0, 0, 1, 1];
    let standard = mix(p, &y, &hits, 0.6, false);
    let conditional = mix(p, &y, &hits, 0.6, true);
    near(standard, [0.48, 0.32, 0.2]);
    near(conditional, [0.28, 0.22, 0.5]);
    // Class two in the catalog, outside top three. Blend all classes again.
    near(mix(p, &[0, 0, 1, 2], &hits, 0.6, true), standard);
    assert_eq!(mix(p, &y, &[], 0.6, true), p);
    assert_eq!(mix(p, &y, &hits, 0., true), p);
    near(mix(p, &y, &hits, 1., true), [1. / 3., 1. / 6., 0.5]);
    near(mix(p, &[0, 0, 0, 0], &hits, 0.6, true), p);
    near(mix([0., 0., 1.], &y, &hits, 0.6, true), [0., 0., 1.]);
    near(mix(p, &[0, 1, 0, 1], &[2, 0, 1], 0.6, true), conditional);
    println!(
        "Unrepresented class, ordinary vote {:.2}, conditional vote {:.2}.",
        standard[2], conditional[2]
    );
}

fn main() {
    episodes();
    votes();
}
