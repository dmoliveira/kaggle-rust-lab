use sklearn_rust::{
    array,
    linear_model::{Ridge, RidgeStats},
};

fn main() {
    let y = array![0., 1.];
    for k in [0, 51, 52] {
        let b = 2_f64.powi(k);
        let x = array![[b], [b + 1.]];
        assert_eq!(x[[1, 0]] - x[[0, 0]], 1.);
        let batch = Ridge::new(0.5).fit(&x, &y).unwrap().coef[0];
        let stats = RidgeStats::from_batch(&x, &y).unwrap();
        let whole = stats.solve(0.5).unwrap().coef[0];
        let mut left = RidgeStats::from_batch(&array![[b]], &array![0.]).unwrap();
        let right = RidgeStats::from_batch(&array![[b + 1.]], &array![1.]).unwrap();
        left.merge(&right).unwrap();
        let merged = left.solve(0.5).unwrap().coef[0];
        let reverse = Ridge::new(0.5)
            .fit(&array![[b + 1.], [b]], &array![1., 0.])
            .unwrap()
            .coef[0];
        assert!((merged - 0.5).abs() < 1e-14);
        assert_eq!(stats.count(), left.count());
        println!(
            "2^{k} batch={batch:.9} stats={whole:.9} merged={merged:.9} reversed={reverse:.9}"
        );
    }
}
