//! Exercise the merged versions of the two independent examples in Field note 10.
use sklearn_rust::{
    array,
    preprocessing::{GroupTimeDecay, ReadingTime, group_time_decay},
};
use tabrivet::{GroupedRegressionScores, Metrics, WeightedScores};

fn close(actual: f64, expected: f64) {
    assert!(
        (actual - expected).abs() <= 2e-12,
        "expected {expected}, got {actual}"
    );
}

fn components() {
    let actual = [4., 8., 40., 80., 9.];
    let groups = [0, 0, 1, 1, 2];
    let patterns = [
        [6., 10., 38., 78., 999.],
        [6., 6., 42., 78., 999.],
        [6., 10., 42., 78., 999.],
    ];
    let mut cases = 0;
    for mass in 0..=8 {
        let b = mass as f64;
        for (pattern, pred) in patterns.iter().enumerate() {
            for order in [[0, 1, 2, 3, 4], [2, 4, 1, 3, 0]] {
                let mut score = GroupedRegressionScores::new(3).unwrap();
                let mut plain = WeightedScores::regression();
                for i in order {
                    let weight = [1., b, 0.][groups[i]];
                    score.push(groups[i], actual[i], pred[i], weight).unwrap();
                    plain.push(actual[i], pred[i], weight).unwrap();
                }
                let result = score.finish().unwrap();
                assert_eq!(result.overall, plain.finish().unwrap());
                assert_eq!(result.contributing_groups, 1 + usize::from(mass > 0));
                assert_eq!(result.zero_mass_groups, 1 + usize::from(mass == 0));
                let Metrics::Regression { rmse, mae, .. } = result.overall.metrics else {
                    unreachable!()
                };
                let share: f64 = [1., 0., 1. / (1. + b)][pattern];
                close(rmse, 2.);
                close(mae, 2.);
                close(result.bias_rms, 2. * share.sqrt());
                close(result.within_group_rms, 2. * (1. - share).sqrt());
                cases += 1;
            }
        }
    }
    assert_eq!(cases, 54);
    let mut large = GroupedRegressionScores::new(1).unwrap();
    let offset = (1_u64 << 52) as f64;
    large.push(7, 0., offset, 1.).unwrap();
    large.push(7, 0., offset + 1., 1.).unwrap();
    close(large.finish().unwrap().within_group_rms, 0.5);
    println!("Grouped error: {cases} checks, including zero mass. Large-offset spread 0.5.");
}

fn smoothing() {
    let groups = [1, 1, 2, 2, 3, 3];
    let times = [0, 1, 4, 2, 2, 3];
    for value in [0., 8., 32., 100.] {
        let readings = array![[100.], [80.], [value], [0.], [20.], [12.]];
        let batch = group_time_decay(&groups, &times, &readings, 1., ReadingTime::Current).unwrap();
        let previous =
            group_time_decay(&groups, &times, &readings, 1., ReadingTime::Previous).unwrap();
        let mut stream = GroupTimeDecay::new(1., ReadingTime::Current).unwrap();
        let expected = [100., 90., 0.75 * value, 0., 20., 16.];
        let lagged = [None, Some(100.), Some(0.), None, None, Some(20.)];
        for i in [0, 1, 3, 4, 5, 2] {
            let v = stream
                .update(groups[i], times[i], &[readings[[i, 0]]])
                .unwrap();
            close(batch[[i, 0]], expected[i]);
            close(v[0], expected[i]);
            match lagged[i] {
                None => assert!(previous[[i, 0]].is_nan()),
                Some(x) => close(previous[[i, 0]], x),
            }
        }
        assert!(stream.update(2, 4, &[123.]).is_err());
        assert!(stream.update(2, 3, &[123.]).is_err());
        assert!(stream.update(2, 5, &[f64::NAN]).is_err());
        close(stream.update(2, 5, &[0.]).unwrap()[0], 0.375 * value);
    }
    println!("Time decay: 4 future readings, 3 independent clocks, batch and stream agree.");
}

fn main() {
    components();
    smoothing();
}
