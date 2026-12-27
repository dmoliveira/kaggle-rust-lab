use sklearn_rust::{
    Matrix, array,
    metrics::native::accuracy_score,
    model_selection::{Direction, Split, TunedThresholdClassifierCV},
};
use std::cell::Cell;

fn main() {
    // Each fold contains both classes. One response is recorded per row.
    // Cutoffs 0.5 and 0.7 disagree on just four scores of 0.6.
    let x = array![
        [0.6],
        [0.1],
        [0.6],
        [0.6],
        [0.6],
        [0.1],
        [0.1],
        [0.1],
        [0.9],
        [0.9],
        [0.9],
        [0.9]
    ];
    let y = array![1usize, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1];
    let small: Vec<_> = (0..2).collect();
    let large: Vec<_> = (2..12).collect();
    let splits = vec![
        Split {
            train: large.clone(),
            test: small.clone(),
        },
        Split {
            train: small,
            test: large,
        },
    ];
    for grid in [vec![0.5, 0.7], vec![0.7, 0.5]] {
        let conf =
            TunedThresholdClassifierCV::new(grid.clone(), Direction::Maximize, splits.clone());
        let fits = Cell::new(0);
        let result = conf
            .fit(
                &x,
                &y,
                |_, _| {
                    fits.set(fits.get() + 1);
                    Ok(())
                },
                |_: &(), z: &Matrix| Ok(z.column(0).to_owned()),
                accuracy_score,
            )
            .unwrap();
        assert_eq!(fits.get(), 3);
        let mut best = (0., -1.);
        for (&cut, c) in grid.iter().zip(&result.candidates) {
            let expected = if cut == 0.5 { [1., 0.7] } else { [0.5, 1.] };
            assert_eq!(c.fold_scores, expected);
            let pred = x.column(0).mapv(|v| usize::from(v >= cut));
            let pooled = accuracy_score(&y, &pred).unwrap();
            let weighted = c
                .fold_scores
                .iter()
                .zip(&splits)
                .map(|(&a, s)| a * s.test.len() as f64)
                .sum::<f64>()
                / y.len() as f64;
            assert!((weighted - pooled).abs() < 1e-12);
            if pooled > best.1 {
                best = (cut, pooled)
            }
            println!(
                "cut={cut:.1} folds={:?} mean={:.6} pooled={pooled:.6}",
                c.fold_scores, c.mean_score
            );
        }
        assert_eq!(result.best_threshold(), 0.5);
        assert_eq!(best.0, 0.7);
        println!(
            "equal_folds={:.1} pooled={:.1} fits={}",
            result.best_threshold(),
            best.0,
            fits.get()
        );
    }
}
