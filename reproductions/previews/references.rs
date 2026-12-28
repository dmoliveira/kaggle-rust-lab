//! Two small, invented examples of reference fitting. Run with --example references.
use sklearn_rust::{
    Matrix,
    covariance::{CovarianceLogTransform, CovarianceLogWorkspace},
    preprocessing::{GroupKernelCenterer, KernelCenterer},
};
use std::f64::consts::SQRT_2;

fn rows(data: &[f64]) -> Matrix {
    Matrix::from_shape_vec((data.len() / 2, 2), data.to_vec()).unwrap()
}

fn near(actual: &Matrix, expected: &Matrix) {
    assert_eq!(actual.dim(), expected.dim());
    for (&a, &b) in actual.iter().zip(expected.iter()) {
        assert!((a - b).abs() < 2e-12, "{a} versus {b}");
    }
}

fn cycles() {
    let calibration = [rows(&[2.5, 1., 1., 1.5]), rows(&[1.5, 1., 1., 2.5])];
    let reference = rows(&[2., 1., 1., 2.]);
    let square = reference.dot(&reference);
    let query = rows(&[4., 0., 0., 1.]);
    let op = CovarianceLogTransform::new();
    let fit = op.fit(&calibration).unwrap();
    near(fit.reference(), &reference);
    let a = 3_f64.ln();
    let expected = Matrix::from_shape_vec(
        (3, 3),
        vec![
            0.,
            0.,
            0.,
            a / 2.,
            a / SQRT_2,
            a / 2.,
            0.799532800060,
            -0.892283472188,
            -0.511850727608,
        ],
    )
    .unwrap();
    let queries = [reference.clone(), square, query.clone()];
    let mut scratch = CovarianceLogWorkspace::new();
    let out = fit
        .transform_with_workspace(&queries, &mut scratch)
        .unwrap();
    near(&out, &expected);
    assert!((out.row(1).dot(&out.row(1)) - a * a).abs() < 2e-12);
    // An explicit calibration and a change in units leave the coordinates unchanged.
    for scale in [1e-12_f64, 1., 1e12] {
        let copy = op.fit_reference(&(&reference * scale)).unwrap();
        let scaled: Vec<_> = queries.iter().map(|c| c * scale).collect();
        near(
            &copy
                .transform_with_workspace(&scaled, &mut scratch)
                .unwrap(),
            &out,
        );
    }
    let alone = fit.transform(std::slice::from_ref(&query)).unwrap();
    let with_neighbor = fit.transform(&[&reference * 1000., query]).unwrap();
    assert_eq!(alone.row(0), with_neighbor.row(1));
    assert_eq!(fit.transform(&[]).unwrap().dim(), (0, 3));
    let singular = rows(&[1., 1., 1., 1.]);
    assert!(
        fit.transform_with_workspace(&[singular], &mut scratch)
            .is_err()
    );
    near(
        &fit.transform_with_workspace(&queries, &mut scratch)
            .unwrap(),
        &out,
    );
    near(fit.reference(), &reference);
    println!(
        "Reference squared  {:.6}  {:.6}  {:.6}",
        out[[1, 0]],
        out[[1, 1]],
        out[[1, 2]]
    );
    println!(
        "Separate query     {:.6}  {:.6}  {:.6}",
        out[[2, 0]],
        out[[2, 1]],
        out[[2, 2]]
    );
}

fn benches() {
    let x = rows(&[1., 2., 3., 2., 0., 3., 4., 5., 7., 3.]);
    let q = rows(&[5., 8., 3., 3., 3., -1.]);
    let ids = [8, 8, 4, 4, 9];
    let gram = x.dot(&x.t());
    let cross = q.dot(&x.t());
    let y = rows(&[1., 0., 3., 2., 4., 1., 0., 3., 2., 5.]);
    let fit = GroupKernelCenterer::fit(&gram, &ids).unwrap();
    assert_eq!((fit.training_len(), fit.group_count()), (5, 3));
    let centered = fit.transform_training(&gram).unwrap();
    let out = fit.transform_query(&cross).unwrap();
    let targets = fit.transform_targets(&y).unwrap();
    let xc = rows(&[-1., 0., 1., 0., -2., -1., 2., 1., 0., 0.]);
    let qc = rows(&[2., 5., 0., 0., 0., -4.]);
    near(&centered, &xc.dot(&xc.t()));
    near(&out, &qc.dot(&xc.t()));
    near(
        &targets,
        &rows(&[-1., -1., 1., 1., 2., -1., -2., 1., 0., 0.]),
    );
    let global = KernelCenterer::fit(&gram)
        .unwrap()
        .transform(&cross)
        .unwrap();
    let expected_global = [-9., -5., -6., 12., 8.];
    for (a, b) in global.row(0).iter().zip(expected_global) {
        assert!((a - b).abs() < 2e-12);
    }
    for (a, b) in out.row(0).iter().zip([-2., 2., -9., 9., 0.]) {
        assert!((a - b).abs() < 2e-12);
    }
    let single = rows(&[5., 8.]).dot(&x.t());
    assert_eq!(out.row(0), fit.transform_query(&single).unwrap().row(0));
    // A singleton has no training contrast. It still contributes to the training mean.
    let mut shifted = x.clone();
    shifted[[4, 0]] += 5.;
    let k = shifted.dot(&shifted.t());
    let offset = GroupKernelCenterer::fit(&k, &ids).unwrap();
    near(&centered, &offset.transform_training(&k).unwrap());
    let shifted_out = offset.transform_query(&q.dot(&shifted.t())).unwrap();
    for (a, b) in shifted_out.row(0).iter().zip([-1., 1., -7., 7., 0.]) {
        assert!((a - b).abs() < 2e-12);
    }
    assert!(fit.transform_query(&Matrix::zeros((1, 4))).is_err());
    assert!(GroupKernelCenterer::fit(&gram, &ids[..4]).is_err());
    println!("Global              {:?}", global.row(0).to_vec());
    println!("Within groups       {:?}", out.row(0).to_vec());
    println!("Singleton moved     {:?}", shifted_out.row(0).to_vec());
}

fn nonlinear() {
    // Unequal group sizes, nonconsecutive rows and a nonlinear kernel.
    let x = rows(&[1., 0., 2., 2., 1., 2., -1., 0., 3., 0., -1., 1.]);
    let q = rows(&[1., -1., 0., 2.]);
    let ids = [4, 8, 4, 6, 4, 8];
    let gram = x.dot(&x.t()).mapv(|t| (1. + t).powi(2));
    let cross = q.dot(&x.t()).mapv(|t| (1. + t).powi(2));
    let h = Matrix::from_shape_fn((6, 6), |(i, j)| {
        let size = ids.iter().filter(|&&g| g == ids[i]).count() as f64;
        f64::from(i == j) - f64::from(ids[i] == ids[j]) / size
    });
    let mean = Matrix::from_shape_fn((2, 6), |(_, j)| gram.column(j).sum() / 6.);
    let fit = GroupKernelCenterer::fit(&gram, &ids).unwrap();
    near(
        &fit.transform_training(&gram).unwrap(),
        &h.dot(&gram).dot(&h),
    );
    near(
        &fit.transform_query(&cross).unwrap(),
        &(&cross - &mean).dot(&h),
    );
    near(&fit.transform_targets(&x).unwrap(), &h.dot(&x));
    println!("Nonlinear kernel checked against an explicit projection");
}

fn main() {
    cycles();
    benches();
    nonlinear();
}
