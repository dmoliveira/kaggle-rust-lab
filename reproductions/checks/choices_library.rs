//! Optional independent check against scikit-learn-in-rust at
//! 5a63344fbbe14c3e3805ae5540b34a6a24a337f7. See the reproduction guide.
//! All values are invented. No network or datasets are required at runtime.
use sklearn_rust::{
    Labels, Matrix, Vector,
    metrics::{DecisionScoreOrder, PairedAucBootstrap, ranked_decision_costs},
};

fn decision_checks() {
    let fixed = [[3., 2., 1.]; 5];
    let ranker = [
        [3., 1., 2.],
        [1., 3., 2.],
        [1., 2., 3.],
        [2., 2., 1.],
        [1., 3., 2.],
    ];
    // The page resolves equal scores in A, B, C order. The library prefers a
    // higher column index, so store each row as C, B, A in both input matrices.
    let reversed = |a: [[f64; 3]; 5]| Matrix::from_shape_fn((5, 3), |(i, j)| a[i][2 - j]);
    for last in 19..=120 {
        let costs = reversed([
            [10., 11., 17.],
            [6., 5., 12.],
            [8., 9., 3.],
            [4., 4., 8.],
            [20., last as f64, 19.],
        ]);
        for (method, scores) in [fixed, ranker].into_iter().enumerate() {
            let report = ranked_decision_costs(
                &costs,
                &reversed(scores),
                &[1, 2, 3],
                DecisionScoreOrder::HigherFirst,
                None,
            )
            .unwrap();
            assert_eq!(report.cutoffs.len(), 3);
            assert_eq!(report.oracle_costs, [10., 5., 3., 4., 19.]);
            for (idx, result) in report.cutoffs.iter().enumerate() {
                let total = [[48, 27 + last.min(20), 41], [22 + last, 41, 41]][method][idx];
                let hits = [
                    [2, 3 + usize::from(last == 19), 5],
                    [4 + usize::from(last == 19), 5, 5],
                ][method][idx];
                assert_eq!(result.cutoff, idx + 1);
                assert_eq!(result.evaluated_actions, 5 * (idx + 1));
                assert_eq!(result.oracle_cost, 41.);
                assert_eq!(result.realized_cost, total as f64);
                assert_eq!(result.excess_cost, (total - 41) as f64);
                assert_eq!(result.optimal_rows, hits);
                assert_eq!(result.chosen_actions[3], 2); // A wins the tie.
                assert_eq!(result.row_excesses.iter().sum::<f64>(), result.excess_cost);
            }
        }
    }
}

fn fold_checks() {
    let truth = Labels::from_vec([1, 1, 0, 0].repeat(3));
    let labels: Vec<usize> = (0..12).map(|i| i / 4).collect();
    let baseline = Vector::from_vec(vec![4., 3., 2., 1., 8., 7., 6., 5., 12., 11., 10., 9.]);
    for (shift, expected) in [12, 7, 1, -2, -4].into_iter().enumerate() {
        let mut values = vec![4., 3., 2., 1.];
        for fold in 1..=2 {
            values.extend([4., 2., 3., 1.].map(|x| x + (fold * shift) as f64));
        }
        // The order fixes the sign. Positive change favors the candidate.
        let candidate = Vector::from_vec(values);
        let plan = PairedAucBootstrap::new(&truth, &candidate, &baseline, &labels).unwrap();
        let parts = plan.decompose();
        assert_eq!(parts.total.pairs, 36);
        assert_eq!(parts.within.pairs, 12);
        assert_eq!(parts.between.pairs, 24);
        assert_eq!(parts.within.double_credit_change, -4);
        assert_eq!(parts.between.double_credit_change, expected + 4);
        assert_eq!(parts.total.double_credit_change, expected);
        assert_eq!(parts.total.conditional_change, Some(expected as f64 / 72.));
        assert_eq!(parts.within.conditional_change, Some(-1. / 6.));
        assert_eq!(parts.within.pooled_contribution, -4. / 72.);
        let table = plan.prepare_draws().unwrap();
        let mut seen = 0;
        for cell in table.group_pairs() {
            let (i, j) = (cell.positive_group, cell.negative_group);
            assert_eq!((i, j), (seen / 3, seen % 3));
            let direct = |v: &Vector| {
                let mut credit = 0_i128;
                for pos in [4 * i, 4 * i + 1] {
                    for neg in [4 * j + 2, 4 * j + 3] {
                        credit += i128::from(v[pos] > v[neg]) + i128::from(v[pos] >= v[neg]);
                    }
                }
                credit
            };
            assert_eq!(cell.pairs, 4);
            assert_eq!(
                cell.double_credit_change,
                direct(&candidate) - direct(&baseline)
            );
            seen += 1;
        }
        assert_eq!(seen, 9);
    }
}

fn main() {
    decision_checks();
    fold_checks();
    println!("Matched 612 shortlist results, 5 AUC changes and 45 ordered fold pairs.");
}
