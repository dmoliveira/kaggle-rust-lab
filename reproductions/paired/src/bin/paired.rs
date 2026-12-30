//! Two independent, invented fixtures. Neither uses a competition download.
use sklearn_rust::{
    Array2, Labels, Vector, array,
    linear_model::{LogisticPreconditioner as Mode, LogisticRegression},
    preprocessing::{CountEncoder, DropCategory, OneHotEncoder, TargetEncoder, TargetType},
};

type Checked = Result<(), Box<dyn std::error::Error>>;

fn visits() -> Checked {
    // The same part can appear on two lines during a single visit.
    let parts = array![["A"], ["A"], ["B"], ["A"], ["C"]];
    let visit = array![0, 0, 1, 2, 2];
    let new = array![["A"], ["B"], ["C"], ["D"]];
    let counts = CountEncoder::default();
    for west in 0..=9 {
        let units = array![2., 1., 1., f64::from(west), 0.];
        let (map, held) = counts.fit_transform_with_folds_weighted(&parts, &visit, &units)?;
        for i in 0..parts.nrows() {
            let outside: f64 = (0..parts.nrows())
                .filter(|&j| visit[i] != visit[j] && parts[[i, 0]] == parts[[j, 0]])
                .map(|j| units[j])
                .sum();
            assert_eq!(held[[i, 0]], outside);
        }
        let lookup = map.transform(&new)?;
        assert_eq!(lookup.column(0), array![3. + f64::from(west), 1., 0., 0.]);
        // A checked zero has a category. A never-observed part has none.
        assert_eq!(map.categories()[0], ["A", "B", "C"]);
    }

    // Compare the old support workaround and the new unit-count API.
    let (map, held) = counts.fit_transform_with_folds(&parts, &visit)?;
    let (reference, prior) = TargetEncoder {
        target_type: TargetType::Continuous,
        smooth: Some(0.),
        ..Default::default()
    }
    .fit_transform_with_folds_and_support(
        &parts,
        &Vector::zeros(5),
        &visit,
        &Vector::ones(5),
    )?;
    assert_eq!(prior.support, held);
    assert_eq!(
        reference.transform_with_support(&new)?.support,
        map.transform(&new)?
    );
    assert_eq!(held.column(0), array![1., 1., 0., 2., 0.]);
    println!("Visit counts matched for ten quantities and both unit-count methods.");
    Ok(())
}

/// Uneven category frequencies, with deterministic labels and no external files.
fn fixture() -> (Array2<usize>, Labels) {
    let mut state = 20261230_u64;
    let mut next = || {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
        (state >> 32) as usize
    };
    let n = 8192;
    let mut x = Array2::<usize>::zeros((n, 12));
    let mut y = Labels::zeros(n);
    for i in 0..n {
        for j in 0..12 {
            let base = [2, 3, 5, 11, 23, 53][j % 6];
            x[[i, j]] = if next() % 4 == 0 {
                1 + next() % base
            } else {
                0
            };
        }
        let rate = 15 + 22 * usize::from(x[[i, 0]] == 0) + 35 * usize::from(x[[i, 1]] == 0);
        y[i] = usize::from(next() % 100 < rate);
    }
    (x, y)
}

fn solve() -> Checked {
    let (raw, labels) = fixture();
    let encoder = OneHotEncoder::fit_with_options(&raw, DropCategory::None, true)?;
    let design = encoder.transform_sparse(&raw)?;
    assert_eq!(design.nnz(), raw.len());
    let penalty = 24.;
    let mut objectives = Vec::new();
    println!(
        "Synthetic fit on {} rows with {} encoded columns",
        raw.nrows(),
        design.shape().1
    );
    for mode in [Mode::Identity, Mode::CenteredDiagonal] {
        let fit = LogisticRegression::new()
            .with_alpha(penalty)
            .with_max_iter(500)
            .with_tol(1e-6)
            .fit_with_preconditioner(&design, &labels, None, 0., None, mode)?;
        assert_eq!(fit.preconditioner, mode);
        let model = fit.model;
        assert!(model.converged && model.gradient_norm <= 1e-6);
        let weights = model.weight_matrix();
        let bias = model.intercept_vec()[0];
        let mut loss = 0.5 * penalty * weights.iter().map(|v| v * v).sum::<f64>();
        let mut grad: Vec<f64> = weights.iter().map(|v| penalty * v).collect();
        let mut intercept_grad = 0.;
        // Rebuild logits from the category levels, independent of the sparse product.
        let levels: Vec<Vec<usize>> = raw
            .columns()
            .into_iter()
            .map(|col| {
                let mut sorted = col.to_vec();
                sorted.sort_unstable();
                sorted.dedup();
                sorted
            })
            .collect();
        for (row, &label) in raw.rows().into_iter().zip(labels.iter()) {
            let mut indices = [0; 12];
            let mut start = 0;
            let mut z = bias;
            for (j, key) in row.iter().enumerate() {
                indices[j] = start + levels[j].binary_search(key).unwrap();
                z += weights[[0, indices[j]]];
                start += levels[j].len();
            }
            let truth = label as f64;
            loss += z.max(0.) - z * truth + (-z.abs()).exp().ln_1p();
            let residual = 1. / (1. + (-z).exp()) - truth;
            for j in indices {
                grad[j] += residual;
            }
            intercept_grad += residual;
        }
        let objective = loss / raw.nrows() as f64;
        let gradient = grad
            .iter()
            .fold(intercept_grad.abs(), |a, b| a.max(b.abs()))
            / raw.nrows() as f64;
        assert!((objective - model.loss).abs() < 1e-10);
        assert!((gradient - model.gradient_norm).abs() < 1e-10);
        objectives.push(objective);
        println!(
            "{mode:?}  {} iterations  {} evaluations  objective {objective:.10}  gradient {gradient:.3e}",
            model.n_iter(),
            fit.evaluations
        );
    }
    // Agreement is the check. A particular iteration count or speedup is not required.
    assert!((objectives[0] - objectives[1]).abs() < 1e-6);
    Ok(())
}

fn main() -> Checked {
    visits()?;
    solve()
}
