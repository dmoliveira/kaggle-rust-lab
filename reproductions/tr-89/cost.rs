//! Accumulator only. All variants receive the same weighted residual terms.
include!("wide.rs");
include!("window.rs");

use std::{hint::black_box, mem::size_of, time::Instant};
trait Moment: Default {
    fn insert(&mut self, x: f64, w: f64);
    fn magnitude(&self, mass: u128) -> f64;
    fn spills(&self) -> usize {
        0
    }
}
impl Moment for FirstMoment {
    fn insert(&mut self, x: f64, w: f64) {
        self.add_product(x, w)
    }
    fn magnitude(&self, m: u128) -> f64 {
        self.mean_abs(m, 0)
    }
    fn spills(&self) -> usize {
        usize::from(matches!(self, Self::Wide(_)))
    }
}
impl Moment for SignedMass {
    fn insert(&mut self, x: f64, w: f64) {
        self.add_product(x, w)
    }
    fn magnitude(&self, m: u128) -> f64 {
        self.mean_abs(m, 0)
    }
}
#[derive(Default)]
// A simple scaled, compensated sum for cost context. This is a local
// comparison loop, not a timing of an upstream library.
struct Pair {
    scale: f64,
    sum: f64,
    round: f64,
}
impl Moment for Pair {
    fn insert(&mut self, x: f64, w: f64) {
        if x.abs() > self.scale {
            let q = self.scale / x.abs();
            self.sum *= q;
            self.round *= q;
            self.scale = x.abs()
        }
        if self.scale > 0. {
            let inc = w * (x / self.scale) - self.round;
            let value = self.sum + inc;
            self.round = (value - self.sum) - inc;
            self.sum = value;
        }
    }
    fn magnitude(&self, m: u128) -> f64 {
        (self.sum / ((m as f64) * 2f64.powi(-72))).abs().min(1.) * self.scale
    }
}
fn workload(kind: usize, n: usize) -> Vec<(f64, f64)> {
    let mut state = 44u64;
    let mut v = Vec::with_capacity(n);
    for i in 0..n {
        state = state.wrapping_mul(6364136223846793005u64).wrapping_add(1);
        let y = (state >> 11) as f64 / 2.0f64.powi(53);
        let magnitude = [0.001, 1.0, 10., 70., 32000.][(state as usize >> 4) % 5];
        let w = [1., 1e6, 1e-6, 0.1, 1.7][(state as usize >> 9) % 5];
        v.push(match kind {
            0 => ((y - 0.5) * 10., 1.),
            1 => ((y - 0.5) * magnitude, w),
            2 => (
                (y - 0.5) * 2.0f64.powi(((state >> 24) % 1600) as i32 - 800),
                w,
            ),
            3 => (
                (y - 0.5) * if i % 1237 == 0 { 2.0f64.powi(-990) } else { 1. },
                1.,
            ),
            _ => unreachable!(),
        });
    }
    v
}
fn run<T: Moment>(g: usize, rows: &[(f64, f64)]) -> (usize, usize, u128, f64) {
    let mut sums: Vec<_> = (0..g).map(|_| T::default()).collect();
    let mut masses = vec![0_u128; g];
    assert!(g.is_power_of_two() && g * 1024 >= rows.len());
    let start = Instant::now();
    for (i, &(x, w)) in black_box(rows).iter().enumerate() {
        let j = i & (g - 1);
        sums[j].insert(x, w);
        let (integer, exponent) = SignedMass::unpack(w);
        masses[j] += u128::from(integer) << (exponent + 72);
    }
    let mut total = 0.;
    for (s, &m) in sums.iter().zip(&masses) {
        total += s.magnitude(m);
    }
    let ns = start.elapsed().as_nanos();
    let spills = sums.iter().map(|s| s.spills()).sum::<usize>();
    let bytes = g * size_of::<T>() + spills * size_of::<SignedMass>();
    (spills, bytes, ns, black_box(total))
}
fn main() {
    println!("groups,workload,repeat,method,widened,bytes,elapsed_ns,checksum");
    for g in [1024usize, 4096, 65536] {
        for k in 0..4 {
            let v = workload(k, 262144);
            for rep in 0..7 {
                for j in 0..3 {
                    let lane = (rep + j) % 3;
                    let (s, b, t, r) = match lane {
                        0 => run::<Pair>(g, &v),
                        1 => run::<FirstMoment>(g, &v),
                        _ => run::<SignedMass>(g, &v),
                    };
                    assert!(r.is_finite());
                    let method = ["compensated", "window", "full"][lane];
                    println!("{g},{k},{rep},{method},{s},{b},{t},{r:.17e}");
                }
            }
        }
    }
}
