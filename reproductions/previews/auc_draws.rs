//! A bounded, exact alternative to rescanning two sorted score vectors on every draw.
//! Only the public PairedAucBootstrap validates external data here. The small
//! cache below is an experiment on fixed, finite inputs, not a library API.
use sklearn_rust::{Labels, Vector, array, metrics::PairedAucBootstrap};
use std::time::Instant;

// In these deliberately small cases, all doubled pair counts fit i128.
struct Pairs {
    delta: Vec<i128>,
    yes: Vec<i128>,
    no: Vec<i128>,
}

impl Pairs {
    fn new(y: &Labels, a: &Vector, b: &Vector, groups: &[usize]) -> Self {
        assert_eq!(
            (y.len(), y.len(), y.len()),
            (a.len(), b.len(), groups.len())
        );
        assert!(a.iter().chain(b).all(|x| x.is_finite()));
        let mut keys = groups.to_vec();
        keys.sort_unstable();
        keys.dedup();
        let k = keys.len();
        assert!((1..=32).contains(&k) && y.len() <= 1_000_000);
        let code: Vec<_> = groups
            .iter()
            .map(|g| keys.binary_search(g).unwrap())
            .collect();
        let mut plan = Self {
            delta: vec![0; k * k],
            yes: vec![0; k],
            no: vec![0; k],
        };
        for (i, &g) in code.iter().enumerate() {
            match y[i] {
                9 => plan.yes[g] += 1,
                4 => plan.no[g] += 1,
                _ => panic!("example uses labels 4 and 9"),
            }
        }
        // A positive in group g is worth two points against every lower
        // negative in h and one point against a tied negative in h.
        for (scores, sign) in [(a, 1_i128), (b, -1_i128)] {
            let mut order: Vec<_> = (0..y.len()).collect();
            order.sort_unstable_by(|&i, &j| scores[i].partial_cmp(&scores[j]).unwrap());
            let mut below = vec![0_i128; k];
            let mut tied = vec![0_i128; k];
            let mut start = 0;
            while start < order.len() {
                let mut end = start;
                tied.fill(0);
                while end < order.len() && scores[order[end]] == scores[order[start]] {
                    let i = order[end];
                    if y[i] == 4 {
                        tied[code[i]] += 1;
                    }
                    end += 1;
                }
                for &i in &order[start..end] {
                    if y[i] == 9 {
                        for h in 0..k {
                            plan.delta[k * code[i] + h] += sign * (2 * below[h] + tied[h]);
                        }
                    }
                }
                for h in 0..k {
                    below[h] += tied[h];
                }
                start = end;
            }
        }
        plan
    }
    fn difference(&self, c: &[usize]) -> Option<f64> {
        let k = self.yes.len();
        assert_eq!(c.len(), k);
        assert!(c.iter().all(|&n| n <= k));
        assert_eq!(c.iter().sum::<usize>(), k);
        let (mut pos, mut neg, mut num) = (0_i128, 0_i128, 0_i128);
        for (g, &w) in c.iter().enumerate() {
            if w == 0 {
                continue;
            }
            pos += w as i128 * self.yes[g];
            neg += w as i128 * self.no[g];
            for (h, &v) in c.iter().enumerate() {
                num += self.delta[g * k + h] * w as i128 * v as i128;
            }
        }
        if pos == 0 || neg == 0 {
            None
        } else {
            Some(num as f64 / (2 * pos * neg) as f64)
        }
    }
}

fn exhaustive() {
    let y = array![9, 4, 9, 9, 4, 4, 9, 9, 4];
    let a = array![1., -0., 0., 1., -2., 2., 2., -1., 1.];
    let b = array![0., 1., 0., 2., 2., 1., 1., 1., 2.];
    let groups = [41, 5, 41, 72, 31, 31, 5, 72, 72];
    let mut invalid = 0;
    for (first, second) in [(&a, &b), (&b, &a), (&a, &a)] {
        let reference = PairedAucBootstrap::new(&y, first, second, &groups).unwrap();
        let matrix = Pairs::new(&y, first, second, &groups);
        for mut index in 0..256 {
            let mut c = [0; 4];
            let mut rows = Vec::new();
            for _ in 0..4 {
                let code = index % 4;
                index /= 4;
                c[code] += 1;
                rows.extend((0..groups.len()).filter(|&i| groups[i] == reference.groups()[code]));
            }
            // Independent oracle with literal duplicates and direct comparisons.
            let (mut n, mut gap) = (0_i64, 0_i64);
            for &i in &rows {
                for &j in &rows {
                    if y[i] == 9 && y[j] == 4 {
                        let wins = |x: &Vector| {
                            if x[i] > x[j] {
                                2
                            } else if x[i] == x[j] {
                                1
                            } else {
                                0
                            }
                        };
                        gap += wins(first) - wins(second);
                        n += 2;
                    }
                }
            }
            let truth = (n != 0).then(|| gap as f64 / n as f64);
            invalid += usize::from(truth.is_none());
            assert_eq!(matrix.difference(&c), truth);
            assert_eq!(reference.difference(&c).unwrap(), truth);
        }
    }
    assert_eq!(invalid, 6);
    println!("768 ordered draws verified, including {invalid} undefined draws");
}

fn time_it<T>(f: impl FnOnce() -> T) -> (T, f64) {
    let start = Instant::now();
    let x = std::hint::black_box(f());
    (x, start.elapsed().as_secs_f64() * 1000.)
}

fn benchmark(n: usize, k: usize, draws: usize) {
    let mut rng = 41_u64;
    let mut next = || {
        rng = rng.wrapping_mul(6364136223846793005).wrapping_add(1);
        (rng >> 32) as usize
    };
    let y = Labels::from_iter((0..n).map(|_| if next() % 7 < 2 { 9 } else { 4 }));
    let a = Vector::from_iter((0..n).map(|_| (next() % 23) as f64));
    let b = Vector::from_iter((0..n).map(|_| (next() % 50_003) as f64));
    let groups: Vec<_> = (0..n).map(|i| i % k).collect();
    let counts: Vec<_> = (0..draws)
        .map(|_| {
            let mut c = vec![0; k];
            for _ in 0..k {
                c[next() % k] += 1;
            }
            c
        })
        .collect();
    let mut observations = [Vec::new(), Vec::new()];
    for round in 0..7 {
        let mut check = None;
        for mode in [round % 2, 1 - round % 2] {
            let (v, t) = time_it(|| {
                if mode == 0 {
                    let p = PairedAucBootstrap::new(&y, &a, &b, &groups).unwrap();
                    counts
                        .iter()
                        .map(|c| p.difference(c).unwrap())
                        .collect::<Vec<_>>()
                } else {
                    let p = Pairs::new(&y, &a, &b, &groups);
                    counts.iter().map(|c| p.difference(c)).collect::<Vec<_>>()
                }
            });
            if let Some(w) = check {
                assert_eq!(w, v);
            }
            check = Some(v);
            observations[mode].push(t);
        }
    }
    println!("rows {n}, groups {k}, draws {draws} per run, total ms including setup");
    for (mut values, name) in observations.into_iter().zip(["scan", "pairs"]) {
        println!("{name} {values:.3?}");
        values.sort_by(f64::total_cmp);
        println!("{name} median {:.3} ms", values[3]);
    }
}
fn main() {
    exhaustive();
    benchmark(1_000, 32, 1);
    benchmark(50_000, 16, 500);
}
