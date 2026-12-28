//! Independent synthetic contracts for the five proposed Scikit-learn in Rust APIs.
use sklearn_rust::{
    Labels, Matrix, Vector, array,
    linear_model::{GroupedRidge, Ridge},
    metrics::{PairedAucBootstrap, roc_auc_score},
    model_selection::{
        Split, group_k_fold,
        support::{SupportPlan, SupportPool},
    },
    neighbors::KNeighborsClassifier,
    semi_supervised::{
        Source::{Pool, Reference},
        SourceRanking,
    },
    survival::{RiskSet, survival_curve},
};

fn near(a: f64, b: f64) {
    assert!((a - b).abs() < 1e-9, "{a} vs {b}");
}

fn covariance() {
    let x = array![[0.], [1.], [2.], [3.]];
    let y = array![0., 1., 5., 6.];
    let model = GroupedRidge {
        alpha: 1.,
        residual_variance: 1.,
        shared_variance: 1.,
    };
    let fit = model.fit(&x, &y, &[0, 0, 1, 1]).unwrap();
    near(fit.coef[0], 1.3);
    near(fit.predict_one(&[0.]).unwrap(), 1.05);
    // Verify normal equations for unbalanced, interleaved groups without forming a dense precision matrix.
    let mut checked = 0;
    for n in [11, 21, 103] {
        let features = Matrix::from_shape_fn((n, 3), |(i, j)| {
            (((i + 7) * (j + 11) + i * i) % 23) as f64 / 7.
        });
        let y = Vector::from_shape_fn(n, |i| ((i * 31 + 17) % 59) as f64 / 9.);
        let g: Vec<_> = (0..n).map(|i| [2, 3, 2, 91, 87, 91, 2][i % 7]).collect();
        for alpha in [0.2, 2., 20.] {
            let ordinary = Ridge::new(alpha).fit(&features, &y).unwrap();
            for shared in [0., 0.25, 3.] {
                let model = GroupedRidge {
                    alpha,
                    residual_variance: 1.,
                    shared_variance: shared,
                };
                let fit = model.fit(&features, &y, &g).unwrap();
                let r = &y - &fit.predict(&features).unwrap();
                let weighted = Vector::from_shape_fn(n, |i| {
                    let rows = (0..n).filter(|&j| g[i] == g[j]);
                    let total = rows.clone().map(|j| r[j]).sum::<f64>();
                    r[i] - shared * total / (1. + shared * rows.count() as f64)
                });
                near(weighted.sum(), 0.);
                for j in 0..3 {
                    near(features.column(j).dot(&weighted), alpha * fit.coef[j]);
                    if shared == 0. {
                        near(fit.coef[j], ordinary.coef[j]);
                    }
                }
                checked += 1;
            }
        }
    }
    assert_eq!(checked, 27);
    println!(
        "Grouped Ridge. Slope 1.30, intercept 1.05. {checked} additional normal-equation checks."
    );
}

fn censoring() {
    let set = RiskSet::new(
        &[2., 3., 9., 4., 5., 9.],
        &[true, true, true, false, false, false],
        &[2., 5., 9.],
    )
    .unwrap();
    let summary: Vec<_> = set
        .intervals()
        .iter()
        .map(|s| (s.usable, s.failures))
        .collect();
    assert_eq!(summary, [(6, 1), (4, 1), (2, 1)]);
    let hazard: Vec<_> = set
        .intervals()
        .iter()
        .map(|s| s.hazard().unwrap())
        .collect();
    for (p, s) in survival_curve(&hazard)
        .unwrap()
        .iter()
        .zip([5. / 6., 5. / 8., 5. / 16.])
    {
        near(p.survival, s);
        near(p.cumulative_failure, 1. - s);
    }
    // Check both sides of each cut against direct enumeration of observable intervals.
    let mut checked = 0;
    let cuts = [2., 5., 9.];
    for end in [
        1., 1.999, 2., 2.001, 4.999, 5., 5.001, 8.999, 9., 9.001, 11.,
    ] {
        for failed in [false, true] {
            let at_risk = RiskSet::new(&[end], &[failed], &cuts).unwrap();
            let got: Vec<_> = at_risk.rows().map(|r| (r.interval, r.failed)).collect();
            let mut expected = Vec::new();
            for (k, &limit) in cuts.iter().enumerate() {
                if failed && end <= limit {
                    expected.push((k, true));
                    break;
                }
                if end < limit {
                    break;
                }
                expected.push((k, false));
            }
            assert_eq!(got, expected);
            checked += 1;
        }
    }
    println!("Risk sets. {summary:?}, final survival 0.3125, {checked} boundary cases.");
}

// Compute probability of concordance directly, including half a point for a tie.
fn brute(y: &Labels, a: &Vector, b: &Vector, counts: &[usize; 3]) -> Option<f64> {
    let (mut num, mut den) = (0., 0.);
    for i in 0..6 {
        for j in 0..6 {
            if y[i] == 1 && y[j] == 0 {
                let pairs = (counts[i / 2] * counts[j / 2]) as f64;
                let credit = |s: &Vector| {
                    if s[i] > s[j] {
                        1.
                    } else if s[i] == s[j] {
                        0.5
                    } else {
                        0.
                    }
                };
                num += pairs * (credit(a) - credit(b));
                den += pairs;
            }
        }
    }
    if den == 0. { None } else { Some(num / den) }
}
fn resample() {
    let group = [10, 10, 20, 20, 30, 30];
    let a = array![1., 1., 2., 1., 3., 0.];
    let b = array![4., 1., 0., 2., -0., 2.];
    let draws: Vec<_> = (0..27)
        .map(|z| {
            let mut counts = [0; 3];
            for i in [z / 9, z / 3 % 3, z % 3] {
                counts[i] += 1;
            }
            counts
        })
        .collect();
    let mut checked = 0;
    for mask in 1usize..63 {
        let y = Labels::from_shape_fn(6, |i| (mask >> i) & 1);
        let cache = PairedAucBootstrap::new(&y, &a, &b, &group).unwrap();
        assert_eq!(cache.groups(), [10, 20, 30]);
        let result = cache.resample(&draws).unwrap();
        let mut actual = [0; 4];
        for draw in &draws {
            let expected = brute(&y, &a, &b, draw);
            let got = cache.difference(draw).unwrap();
            match (expected, got) {
                (Some(u), Some(v)) => {
                    near(u, v);
                    actual[if u > 0. {
                        0
                    } else if u == 0. {
                        1
                    } else {
                        2
                    }] += 1;
                }
                (None, None) => actual[3] += 1,
                _ => panic!("wrong support"),
            }
            checked += 1;
        }
        assert_eq!(
            [result.wins, result.ties, result.losses, result.undefined],
            actual
        );
        if mask == 21 {
            assert_eq!(actual, [23, 3, 1, 0]);
            near(result.observed, 5. / 9.);
        }
    }
    println!(
        "Grouped AUC. All {checked} ordered draws, including single-class draws, agree with pair counting."
    );
}

fn rank() {
    let x = Matrix::from_shape_fn((16, 1), |(i, _)| {
        (1000 * (i / 4) + 20 * (i / 2 % 2) + i % 2) as f64 / 100.
    });
    let y = Labels::from_shape_fn(16, |i| [0, 1, 0, 1, 1, 0, 1, 0][i / 2]);
    let src: Vec<_> = y.iter().map(|&v| [Pool, Reference][v]).collect();
    let items: Vec<_> = (0..16).map(|i| i / 2).collect();
    let model = KNeighborsClassifier::new().with_n_neighbors(1);
    for (by_item, target) in [(false, 1.), (true, 0.)] {
        let splits: Vec<_> = (0..2)
            .map(|k| {
                let (test, train) = (0..16).partition(|&i| {
                    if by_item {
                        items[i] % 2 == k
                    } else {
                        i % 2 == k
                    }
                });
                Split { test, train }
            })
            .collect();
        let readings: Vec<_> = (0..16).collect();
        let ids = if by_item { &items } else { &readings };
        for columns in [[Pool, Reference], [Reference, Pool]] {
            let plan = SourceRanking {
                repetitions: 3,
                columns,
                ..Default::default()
            };
            let s = plan.cross_fit(&x, &src, ids, &splits, &model).unwrap();
            assert_eq!(s.votes, vec![3; 16]);
            let p = Vector::from_iter(s.scores.into_iter().map(Option::unwrap));
            near(roc_auc_score(&y, &p).unwrap(), target);
            if !by_item {
                assert!(plan.cross_fit(&x, &src, &items, &splits, &model).is_err());
            }
        }
    }
    println!("Source ranking. AUC 1 with reading keys, 0 with item keys, both class orders.");
}

fn fixed_questions() {
    let site: Vec<_> = (0..24).map(|j| j / 8).collect();
    let item: Vec<_> = (0..24)
        .map(|j| 6 * site[j] + [0, 0, 1, 2, 3, 3, 4, 5][j % 8])
        .collect();
    let y: Vec<_> = (0..24).map(|j| j % 8 / 4).collect();
    let mut episodes = 0;
    for (n, s) in group_k_fold(&site, 3, 71).unwrap().iter().enumerate() {
        let offset = 6 * site[s.test[0]];
        let plan = SupportPlan::new(
            n,
            s,
            &site,
            &item,
            &y,
            SupportPool::Items(&[offset + 1, offset + 4]),
        )
        .unwrap();
        for mask in 0..4 {
            let show: Vec<_> = (0..2).filter(|j| mask & (1 << j) != 0).collect();
            let q = plan.mask(&show).unwrap();
            assert_eq!(
                q.query.rows.iter().map(|r| r % 8).collect::<Vec<_>>(),
                [0, 1, 3, 4, 5, 7]
            );
            assert_eq!(q.train.rows.len(), 16);
            assert_eq!(q.support.rows.len(), show.len());
            assert_eq!(q.withheld.rows.len(), 2 - show.len());
            episodes += 1;
        }
        assert!(plan.mask(&[0, 0]).is_err());
    }
    println!(
        "Support masks. {episodes} episodes, six identical query positions, zero overlapping items."
    );
}
fn main() {
    covariance();
    censoring();
    resample();
    rank();
    fixed_questions();
}
