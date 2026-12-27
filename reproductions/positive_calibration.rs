// Four synthetic forecasts for whether a shipment arrives late.
use tabrivet::ClassificationScores;
fn assess(rows: &[(usize, f64)], verbose: bool) -> (f64, f64) {
    let mut acc = ClassificationScores::new(2).unwrap();
    let mut bins = [(0_u64, 0_u64, 0.0); 10];
    let mut brier = 0.0;
    for &(y, p) in rows {
        acc.push_probabilities_f64(y, &[1.0 - p, p]).unwrap();
        let i = ((10.0 * p) as usize).min(9);
        bins[i].0 += 1;
        bins[i].1 += y as u64;
        bins[i].2 += p;
        brier += (p - y as f64).powi(2);
    }
    let r = acc.finish().unwrap();
    let bands: Vec<_> = r.confidence_bins.iter().filter(|b| b.rows > 0).collect();
    assert_eq!(bands.len(), 1);
    assert_eq!(
        (bands[0].rows, bands[0].mean_confidence, bands[0].accuracy),
        (4, 0.75, 0.75)
    );
    assert_eq!(r.brier_score, brier / rows.len() as f64);
    let mut error = 0.0;
    for (n, events, total) in bins {
        if n == 0 {
            continue;
        }
        let mean = total / n as f64;
        let rate = events as f64 / n as f64;
        error += (total - events as f64).abs();
        if verbose {
            println!("count={n} mean_p1={mean:.2} event_rate={rate:.2}");
        }
    }
    (r.expected_calibration_error, error / rows.len() as f64)
}
fn main() {
    let mut data = [(1, 0.25), (0, 0.25), (1, 0.75), (1, 0.75)];
    let scores = assess(&data, true);
    assert_eq!(scores, (0.0, 0.25));
    data.reverse();
    assert_eq!(assess(&data, false), scores);
    let complement = data.map(|(y, p)| (1 - y, 1.0 - p));
    assert_eq!(assess(&complement, false), scores);
    println!(
        "winning_confidence_ece={:.2} positive_probability_ece={:.2}",
        scores.0, scores.1
    );
}
