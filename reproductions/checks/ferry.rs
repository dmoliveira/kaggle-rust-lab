//! The four invented crossings from "One forecast, two votes".
//! No input files, dependencies or trained models. Use integer arithmetic
//! for the decision, including the exact 50% tie at penalty 0.08.

#[derive(Debug, Clone, Copy, PartialEq)]
enum Feed {
    Neither,
    Timetable,
    Weather,
}

const CASES: [Feed; 3] = [Feed::Neither, Feed::Timetable, Feed::Weather];

#[derive(Debug)]
struct Crossing {
    // Total timetable share is time / total.
    time: i64,
    total: i64,
}

impl Crossing {
    fn new(copy: Feed, hundredths: i64) -> Option<Self> {
        if !(0..=64).contains(&hundredths) {
            return None;
        }
        let k = hundredths;
        // With lambda = k/100 and a timetable copy, minimizing the
        // four-trip loss plus penalty gives (16 + 2k) / (32 + 3k).
        // Swap the sources to obtain the case with two weather columns.
        let (time, total) = match copy {
            Feed::Neither => (1, 2),
            Feed::Timetable => (16 + 2 * k, 32 + 3 * k),
            Feed::Weather => (16 + k, 32 + 3 * k),
        };
        Some(Self { time, total })
    }

    // Tonight's two forecasts are 8/10 and 1/10.
    fn chance(&self) -> (i64, i64) {
        (8 * self.time + (self.total - self.time), 10 * self.total)
    }

    fn hold(&self) -> bool {
        let (n, d) = self.chance();
        2 * n >= d
    }

    fn brier(&self) -> f64 {
        let weight = self.time as f64 / self.total as f64;
        let trips: [(f64, f64, f64); 4] = [
            (0.1, 0.5, 0.),
            (0.5, 0.1, 0.),
            (0.9, 0.5, 1.),
            (0.5, 0.9, 1.),
        ];
        trips
            .iter()
            .map(|(a, b, y)| (weight * a + (1. - weight) * b - y).powi(2))
            .sum::<f64>()
            / 4.
    }
}

fn main() {
    println!("penalty,copy,timetable_share,late_probability,training_brier,bus");
    for k in 0..=64 {
        for feed in CASES {
            let trip = Crossing::new(feed, k).unwrap();
            let (n, d) = trip.chance();
            println!(
                "{:.2},{:?},{:.12},{:.12},{:.12},{}",
                k as f64 / 100.,
                feed,
                trip.time as f64 / trip.total as f64,
                n as f64 / d as f64,
                trip.brier(),
                if trip.hold() { "hold" } else { "depart" }
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_examples() {
        for (case, percent, brier) in [
            (Feed::Neither, 45, 0.09),
            (Feed::Timetable, 52, 0.0916),
            (Feed::Weather, 38, 0.0916),
        ] {
            let trip = Crossing::new(case, 16).unwrap();
            let (n, d) = trip.chance();
            assert_eq!(100 * n, percent * d);
            assert!((trip.brier() - brier).abs() < 1e-12);
        }
    }

    #[test]
    fn exact_boundary_and_valid_range() {
        let (n, d) = Crossing::new(Feed::Timetable, 8).unwrap().chance();
        assert_eq!(n * 2, d);
        for case in CASES {
            assert!(Crossing::new(case, -1).is_none());
            assert!(Crossing::new(case, 65).is_none());
            for k in 0..=64 {
                let trip = Crossing::new(case, k).unwrap();
                assert_eq!(trip.hold(), case == Feed::Timetable && k >= 8);
            }
        }
    }

    #[test]
    fn opposite_changes_cancel() {
        for k in 0..=64 {
            let a = Crossing::new(Feed::Timetable, k).unwrap();
            let b = Crossing::new(Feed::Weather, k).unwrap();
            let ((u, d), (v, e)) = (a.chance(), b.chance());
            assert_eq!(10 * (u * e + d * v), 9 * d * e);
            assert!((a.brier() - b.brier()).abs() < 1e-12);
        }
    }
}
