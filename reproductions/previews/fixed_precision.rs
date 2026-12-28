//! Compare the new grouped API to the published 12-row experiment.
//! Run with python3 scripts/verify_extensions.py --example fixed_precision.
#[allow(dead_code)]
mod precision_draws;
use precision_draws::{Ranking, validate};
use sklearn_rust::{Labels, Vector, metrics::PairedAveragePrecisionBootstrap};

fn draw(seed: usize) -> [usize; 4] {
    let mut v = [0; 4];
    for index in 0..4 {
        v[(seed >> (2 * index)) & 3] += 1;
    }
    v
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let y = [1, 0, 0, 1, 0, 0, 1, 0, 0, 0, 0, 0];
    let g = [0, 0, 0, 1, 1, 1, 2, 2, 2, 3, 3, 3];
    let a = [
        0.90, 0.80, 0.70, 0.60, 0.50, 0.45, 0.30, 0.20, 0.10, 0.95, 0.85, 0.65,
    ];
    let b = [
        0.90, 0.30, 0.10, 0.80, 0.80, 0.20, 0.70, 0.10, 0.10, 0.50, 0.40, 0.25,
    ];
    let x = Ranking::new(&y, &a, &g, 4);
    let z = Ranking::new(&y, &b, &g, 4);
    let labels = Labels::from(y.to_vec());
    let (av, bv) = (Vector::from(a.to_vec()), Vector::from(b.to_vec()));
    let paired = PairedAveragePrecisionBootstrap::new(&labels, &bv, &av, &g)?;
    let reverse = PairedAveragePrecisionBootstrap::new(&labels, &av, &bv, &g)?;
    assert_eq!(paired.groups(), [0, 1, 2, 3]);
    let mut deltas = vec![];
    for counts in (0..256).map(draw) {
        let (p, q) = (x.ap(&counts), z.ap(&counts));
        validate(&y, &a, &g, &counts, p);
        validate(&y, &b, &g, &counts, q);
        match (
            p,
            q,
            paired.difference(&counts)?,
            reverse.difference(&counts)?,
        ) {
            (Some(s), Some(t), Some(d), Some(e)) => {
                assert!((d - (t - s)).abs() < 1e-12 && (d + e).abs() < 1e-12);
                deltas.push(t - s);
            }
            (None, None, None, None) => assert_eq!(counts, [0, 0, 0, 4]),
            _ => panic!("support disagrees"),
        }
    }
    let out = paired.resample((0..256).map(draw))?;
    assert_eq!(
        (out.wins, out.ties, out.losses, out.undefined),
        (230, 6, 19, 1)
    );
    assert_eq!((out.valid, out.attempted), (255, 256));
    assert!((out.observed.unwrap() - (29. / 36. - 38. / 105.)).abs() < 1e-12);
    deltas.sort_by(f64::total_cmp);
    for p in [0., 0.025, 0.50, 0.975, 1.] {
        let f = p * (deltas.len() - 1) as f64;
        let (l, h) = (deltas[f.floor() as usize], deltas[f.ceil() as usize]);
        assert!((out.quantile(p)?.unwrap() - l - (h - l) * f.fract()).abs() < 1e-12);
    }
    println!("256 paired draws agree in both directions. B won 230, tied 6, lost 19. Undefined 1.");
    Ok(())
}
