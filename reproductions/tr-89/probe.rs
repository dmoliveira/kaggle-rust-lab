//! Compare two ways of retaining a signed weighted sum until cancellation.
use std::io::{self, Read, Write};

include!("wide.rs");
include!("window.rs");

#[derive(Default)]
struct Meter {
    window: FirstMoment,
    full: SignedMass,
    mass: u128,
}
impl Meter {
    fn add(&mut self, x: f64, w: f64) {
        assert!(x.is_finite() && (w == 0.0 || (1e-6..=1e6).contains(&w)));
        if w == 0. {
            return;
        }
        let (m, e) = SignedMass::unpack(w);
        self.mass += u128::from(m) << (e + 72);
        self.full.add_product(x, w);
        self.window.add_product(x, w);
    }
}

// Evaluate the cross-group RMS using floating point. Scale by a power
// of two before squaring so that max(abs(mean)) lies in [1,2). A tiny
// result gets extra exponent range before the final conversion.
fn rms(groups: &[Meter], total: u128, read: impl Fn(&Meter, usize) -> f64) -> f64 {
    let used = || groups.iter().filter(|g| g.mass > 0);
    let mut peak = 0.0f64;
    let mut floor = f64::INFINITY;
    for g in used() {
        let value = read(g, 0);
        peak = peak.max(value);
        floor = floor.min(value);
    }
    // Each mean is correctly rounded. A nonnegative weighted RMS lies
    // between the extreme absolute means, even before rounding.
    if floor == peak {
        return peak;
    }
    let lift = if peak < 2f64.powi(-450) { 512 } else { 0 };
    let factor = 2f64.powi(lift as i32);
    let scale = f64::from_bits((peak * factor).to_bits() & (0x7ff_u64 << 52));
    let mut squares = 0.0f64;
    for g in used() {
        let x = read(g, lift) / scale;
        squares = (x * x).mul_add(g.mass as f64, squares);
    }
    (((squares / total as f64).sqrt() * scale) / factor).clamp(floor, peak)
}

fn calculate(rows: &[(usize, f64, f64)]) -> (f64, f64, usize) {
    assert!((1..=1024).contains(&rows.len()));
    let mut groups: [Meter; 4] = std::array::from_fn(|_| Meter::default());
    for &(id, x, w) in rows {
        groups[id].add(x, w);
    }
    let total = groups.iter().map(|t| t.mass).sum::<u128>();
    assert!(total > 0);
    let full = rms(&groups, total, |g, k| g.full.mean_abs(g.mass, k));
    let window = rms(&groups, total, |g, k| g.window.mean_abs(g.mass, k));
    let promoted = groups
        .iter()
        .filter(|g| matches!(g.window, FirstMoment::Wide(_)))
        .count();
    (full, window, promoted)
}

fn main() -> io::Result<()> {
    let mut raw = Vec::new();
    io::stdin()
        .take(32 * 1024 * 1024 + 1)
        .read_to_end(&mut raw)?;
    assert!(raw.len() <= 32 * 1024 * 1024 && raw.len() % 8 == 0);
    let mut input = raw
        .chunks_exact(8)
        .map(|b| f64::from_le_bytes(b.try_into().unwrap()));
    let mut writer = io::BufWriter::new(io::stdout().lock());
    while let Some(n) = input.next() {
        assert!((1.0..=1024.0).contains(&n) && n.fract() == 0.);
        let rows = (0..n as usize)
            .map(|_| {
                let group = input.next().expect("group");
                assert!((0.0..=3.0).contains(&group) && group.fract() == 0.);
                (
                    group as usize,
                    input.next().expect("residual"),
                    input.next().expect("weight"),
                )
            })
            .collect::<Vec<_>>();
        let (full, window, promoted) = calculate(&rows);
        for val in [full, window, promoted as f64] {
            writer.write_all(&val.to_le_bytes())?;
        }
    }
    writer.flush()
}
#[test]
fn every_order_keeps_the_unit() {
    let h = 2.0f64.powi(60);
    let values = [h, 1., -h];
    for order in [
        [0, 1, 2],
        [0, 2, 1],
        [1, 0, 2],
        [1, 2, 0],
        [2, 0, 1],
        [2, 1, 0],
    ] {
        let rows = order.map(|j| (0, values[j], 1.));
        assert_eq!(calculate(&rows), (1. / 3., 1. / 3., 0));
    }
}
#[test]
fn promotion_carries_a_negative_partial_sum() {
    let h = 2.0f64.powi(860);
    let x = 2.0f64.powi(-860);
    let rows = [(0, -h, 1.), (0, x, 1.), (0, h, 1.), (1, 4., 0.)];
    assert_eq!(calculate(&rows), (x / 3., x / 3., 1));
}
#[test]
fn no_spurious_mass_from_zero_weights() {
    let rows = [(0, 0., 1.), (0, 2., 3.), (1, -2., 2.), (2, 1e300, 0.)];
    let (a, b, k) = calculate(&rows);
    assert_eq!(k, 0);
    assert!((a - (17.0_f64 / 6.0).sqrt()).abs() < 1e-14);
    assert_eq!(a, b);
}
#[test]
fn tiny_weighted_products_survive_division() {
    let v = f64::from_bits(1);
    assert_eq!(calculate(&[(0, v, 1e-6)]), (v, v, 0));
}

#[test]
fn ties_choose_the_even_subnormal() {
    let v = f64::from_bits(1);
    let w = 1e-6f64;
    assert_eq!(calculate(&[(0, v, w), (0, 0., w)]), (0., 0., 0));
    assert_eq!(calculate(&[(0, v, w.next_up()), (0, 0., w)]), (v, v, 0));
    assert_eq!(
        calculate(&[(0, 3. * v, w), (0, 0., w)]),
        (2. * v, 2. * v, 0)
    );
}

#[test]
fn two_tiny_groups_round_after_weighting() {
    let u = f64::from_bits(1);
    assert_eq!(
        calculate(&[(0, u, 1.), (1, 2. * u, 1.)]),
        (2. * u, 2. * u, 0)
    );
}

#[test]
fn bound_after_weighting() {
    let m = f64::MAX;
    let (a, b, _) = calculate(&[(0, m, 1e6), (1, m, 1e-6)]);
    assert!(a.is_finite() && a >= m * (1. - 1e-15));
    assert_eq!(a, b);
}

#[test]
fn common_absolute_mean_preserves_a_tie() {
    let u = f64::from_bits(1);
    let rows = [
        (0, 8. * u, 0.25),
        (0, -23. * u, 0.25),
        (1, u, 0.5),
        (1, 14. * u, 0.5),
    ];
    assert_eq!(calculate(&rows), (8. * u, 8. * u, 0));
}
