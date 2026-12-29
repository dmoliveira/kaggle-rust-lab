//! Run with rustc --edition 2024 depots.rs. Only the standard library is used.
use std::collections::{BTreeMap, BTreeSet};

const DEPOTS: [&str; 3] = ["East", "North", "West"];
const JOBS: [(&str, &str); 4] = [
    ("R1", "East"),
    ("R2", "New"),
    ("R3", "North"),
    ("R4", "East"),
];

#[derive(Clone, Copy)]
struct Reading<'a> {
    id: &'a str,
    model: usize,
    minutes: f64,
}

#[derive(Debug, PartialEq)]
struct Estimate {
    minutes: f64,
    votes: usize,
}

// Each model skipped its named depot, including for preprocessing and validation.
// The manifest has one key per request. Several requests can have the same depot.
fn reduce(
    manifest: &[(&str, &str)],
    reports: &[Reading<'_>],
) -> Result<Vec<Estimate>, &'static str> {
    let keys: BTreeSet<_> = manifest.iter().map(|&(id, _)| id).collect();
    if keys.len() != manifest.len()
        || manifest
            .iter()
            .any(|(id, depot)| id.trim().is_empty() || depot.trim().is_empty())
    {
        return Err("invalid request");
    }
    let mut table = BTreeMap::new();
    for &Reading { id, model, minutes } in reports {
        if !keys.contains(id) || model >= DEPOTS.len() || !minutes.is_finite() {
            return Err("invalid prediction");
        }
        if table.insert((id, model), minutes).is_some() {
            return Err("duplicate prediction");
        }
    }
    // Iterate in request order and use a fixed summation order for each row.
    manifest
        .iter()
        .map(|&(id, depot)| {
            let owner = DEPOTS.iter().position(|&d| d == depot);
            let mut sum = 0.0;
            let mut votes = 0;
            for model in 0..DEPOTS.len() {
                if owner.is_none_or(|j| j == model) {
                    sum += *table.get(&(id, model)).ok_or("missing eligible vote")?;
                    votes += 1;
                }
            }
            if !sum.is_finite() {
                return Err("overflow in sum");
            }
            Ok(Estimate {
                minutes: sum / votes as f64,
                votes,
            })
        })
        .collect()
}

fn readings(shift: f64) -> Vec<Reading<'static>> {
    // Columns correspond to models 1, 2 and 3 in the article.
    let minutes = [
        [12., 3. + shift, 3. + shift],
        [6., 9., 12.],
        [5. + shift, 14., 5. + shift],
        [15., 6. + shift, 6. + shift],
    ];
    let mut v = Vec::new();
    for i in [3, 1, 0, 2] {
        for model in [2, 0, 1] {
            v.push(Reading {
                id: JOBS[i].0,
                model,
                minutes: minutes[i][model],
            });
        }
    }
    v
}

fn support(part: char, exclude: Option<usize>) -> (f64, f64) {
    // Each tuple gives part, hours and training weight. The first four are fold 0.
    let jobs = [
        ('A', 1., 0.25),
        ('A', 5., 0.75),
        ('B', 2., 1.),
        ('B', 6., 1.),
        ('A', 3., 1.),
        ('A', 5., 1.),
        ('C', 3., 0.5),
        ('C', 5., 0.5),
        ('D', 900., 0.),
    ];
    let (mut total, mut weighted, mut mass, mut hours) = (0., 0., 0., 0.);
    for (i, (key, t, w)) in jobs.into_iter().enumerate() {
        if Some(usize::from(i >= 4)) == exclude {
            continue;
        }
        total += w;
        weighted += t * w;
        if key == part {
            mass += w;
            hours += t * w;
        }
    }
    let prior = weighted / total;
    ((hours + 2. * prior) / (mass + 2.), mass)
}

fn main() {
    let v = reduce(&JOBS, &readings(0.)).unwrap();
    for ((id, depot), estimate) in JOBS.iter().zip(v) {
        println!(
            "{id} {depot}    {} votes    {} min",
            estimate.votes, estimate.minutes
        );
    }
    for part in ['A', 'B', 'C', 'D', 'E'] {
        let (hours, mass) = support(part, None);
        println!("Part {part}    {hours} h    weight {mass}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shuffled_order_and_skipped_forecasts() {
        let mut n = 0;
        for k in 0..=18 {
            let mut v = readings(k as f64);
            for _ in 0..2 {
                let results = reduce(&JOBS, &v).unwrap();
                for (i, row) in results.iter().enumerate() {
                    assert_eq!(row.minutes, [12., 9., 14., 15.][i]);
                    assert_eq!(row.votes, [1, 3, 1, 1][i]);
                    let sum: f64 = v
                        .iter()
                        .filter(|r| r.id == JOBS[i].0)
                        .map(|r| r.minutes)
                        .sum();
                    let extra = if i == 1 { 0. } else { 2. * k as f64 };
                    assert_eq!(sum, [18., 27., 24., 27.][i] + extra);
                    n += 1;
                }
                v.reverse();
            }
        }
        assert_eq!(n, 152);
    }

    #[test]
    fn every_required_vote_must_arrive_once() {
        let v = readings(0.);
        for index in 0..v.len() {
            let mut cut = v.clone();
            let item = cut.remove(index);
            let required = match item.id {
                "R1" | "R4" => item.model == 0,
                "R2" => true,
                "R3" => item.model == 1,
                _ => unreachable!(),
            };
            assert_eq!(reduce(&JOBS, &cut).is_err(), required);
        }
        let mut twice = v.clone();
        twice.push(v[0]);
        assert_eq!(reduce(&JOBS, &twice), Err("duplicate prediction"));
    }

    #[test]
    fn reject_bad_manifests_or_forecasts() {
        let mut v = readings(0.);
        assert!(reduce(&[("R1", "East"), ("R1", "East")], &[]).is_err());
        assert!(reduce(&[("R1", " ")], &[]).is_err());
        for bad in [
            Reading {
                id: "??",
                model: 0,
                minutes: 1.,
            },
            Reading {
                id: "R1",
                model: 3,
                minutes: 1.,
            },
            Reading {
                id: "R1",
                model: 0,
                minutes: f64::NAN,
            },
        ] {
            v.push(bad);
            assert_eq!(reduce(&JOBS, &v), Err("invalid prediction"));
            v.pop();
        }
    }

    #[test]
    fn same_mean_different_evidence() {
        for (part, mass) in ['A', 'B', 'C', 'D', 'E']
            .into_iter()
            .zip([3., 2., 1., 0., 0.])
        {
            assert_eq!(support(part, None), (4., mass));
        }
        for (i, part) in "AABBAACCD".chars().enumerate() {
            let m = [2., 2., 0., 0., 1., 1., 0., 0., 0.][i];
            assert_eq!(support(part, Some(usize::from(i >= 4))), (4., m));
        }
    }
}
