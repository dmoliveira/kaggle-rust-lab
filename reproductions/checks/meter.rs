//! Field note 28. Two groups of imaginary forecasts. The first column marks the batch.
//! Small finite inputs only. The notebook separately checks the curves with rational arithmetic.
type Case = (u8, f64, Option<f64>, f64, f64); // batch, main, auxiliary, observed, weight

const DATA: [Case; 7] = [
    (0, 10., Some(14.), 11., 1.),
    (1, 7., Some(9.), 8.5, 2.),
    (0, 16., Some(12.), 15., 3.),
    (1, 10., Some(12.), 11.5, 2.),
    (0, 7., None, 8., 2.),
    (1, 5., Some(5.), 6., 1.),
    (1, 0., Some(1000.), 1000., 0.),
];

fn fit(rows: &[Case], skip: Option<u8>) -> Option<f64> {
    let (mut num, mut den) = (0., 0.);
    for &(batch, a, aux, y, w) in rows {
        if Some(batch) == skip || w == 0. {
            continue;
        }
        if let Some(b) = aux {
            num += w * (b - a) * (y - a);
            den += w * (b - a).powi(2);
        }
    }
    (den > 0.).then(|| (num / den).clamp(0., 1.))
}

fn loss(rows: &[Case], coef: [f64; 2]) -> f64 {
    rows.iter()
        .map(|&(g, a, aux, y, w)| {
            let p = aux.map_or(a, |b| a + coef[g as usize] * (b - a));
            w * (y - p).powi(2)
        })
        .sum()
}

fn main() {
    let t = fit(&DATA, None).unwrap();
    let held = [0, 1].map(|g| fit(&DATA, Some(g)).unwrap());
    assert_eq!(held, [0.75, 0.25]);
    assert!((t - 0.35).abs() < 1e-12);
    assert_eq!(fit(&DATA[4..], None), None);
    let s = [[0.; 2], [0.5; 2], [t; 2], held].map(|c| loss(&DATA, c));
    for (value, want) in s.into_iter().zip([16., 8., 6.2, 23.]) {
        assert!((value - want).abs() < 1e-12);
    }
    println!("coefficient {t:.2}, held {held:?}, weighted SSE {s:.1?}");
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f64, b: f64) {
        assert!((a - b).abs() < 1e-11, "{a} != {b}");
    }

    #[test]
    fn loss_by_batch_at_every_slider_setting() {
        for k in 0..=100 {
            let t = f64::from(k) / 100.;
            let a = 6. - 32. * t + 64. * t.powi(2);
            let b = 10. - 24. * t + 16. * t.powi(2);
            close(loss(&DATA, [t, 0.]), a + 10.);
            close(loss(&DATA, [0., t]), 6. + b);
            close(loss(&DATA, [t; 2]), a + b);
            assert!(a + b >= 6.2 - 1e-12);
        }
    }

    #[test]
    fn held_outcomes_never_change_the_weight_for_that_batch() {
        for g in [0, 1] {
            let mut edited = DATA;
            for row in &mut edited {
                if row.0 == g {
                    row.3 += 100.;
                }
            }
            assert_eq!(fit(&edited, Some(g)), fit(&DATA, Some(g)));
            assert_ne!(fit(&edited, None), fit(&DATA, None));
        }
        let weights = [0, 1].map(|g| fit(&DATA, Some(g)).unwrap());
        close(loss(&DATA, weights), 23.);
        close(loss(&DATA, [fit(&DATA, None).unwrap(); 2]), 6.2);
    }

    #[test]
    fn missing_is_distinct_from_a_measured_zero() {
        assert_eq!(fit(&DATA[4..], None), None);
        close(loss(&DATA[4..], [0.; 2]), 3.);
        close(loss(&DATA[4..], [1.; 2]), 3.);
        let mut outage = DATA;
        outage[4].2 = Some(0.);
        close(fit(&outage, None).unwrap(), 7. / 89.);
        close(fit(&DATA, None).unwrap(), 0.35);
    }

    #[test]
    fn replication_order_and_scale() {
        let mut replicas = Vec::new();
        for &(g, p, q, y, w) in DATA.iter().rev() {
            for _ in 0..w as usize {
                replicas.push((g, p, q, y, 1.));
            }
        }
        assert_eq!(replicas.len(), 11);
        let scaled = DATA.map(|(g, p, q, y, w)| {
            (
                g,
                9. + 13. * p,
                q.map(|v| 9. + 13. * v),
                9. + 13. * y,
                8. * w,
            )
        });
        for skip in [None, Some(0), Some(1)] {
            assert_eq!(fit(&DATA, skip), fit(&replicas, skip));
            close(fit(&scaled, skip).unwrap(), fit(&DATA, skip).unwrap());
        }
        close(loss(&replicas, [0.75, 0.25]), 23.);
    }

    #[test]
    fn both_clipping_endpoints() {
        assert_eq!(fit(&[(0, 1., Some(2.), 0., 1.)], None), Some(0.));
        assert_eq!(fit(&[(0, 1., Some(2.), 9., 1.)], None), Some(1.));
    }
}
