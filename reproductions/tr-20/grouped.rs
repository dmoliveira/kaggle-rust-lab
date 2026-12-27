//! Opt-in diagnostics for held-out regression errors. Keys are never model inputs.
//! One summary per distinct key. Arbitrary interleaving and batch boundaries are OK.
use anyhow::{Result, ensure};
use std::collections::BTreeMap;
use tabrivet::{WeightedReport, WeightedScores};

#[derive(Default, Clone, Copy)]
struct Sum {
    high: f64,
    low: f64,
}

impl Sum {
    fn add(&mut self, x: f64) {
        let sum = self.high + x;
        self.low += if self.high.abs() >= x.abs() {
            (self.high - sum) + x
        } else {
            (x - sum) + self.high
        };
        self.high = sum;
    }

    fn value(self) -> f64 {
        self.high + self.low
    }
}

// Sum of weighted squares in units of the largest absolute contribution.
// Keep two independent scales. Within-key variation can be tiny next to bias.
#[derive(Default)]
struct Norm {
    unit: f64,
    squares: Sum,
}

impl Norm {
    fn add(&mut self, x: f64, weight: f64) {
        if x == 0. || weight == 0. {
            return;
        }
        let magnitude = x.abs();
        if magnitude > self.unit {
            let factor = (self.unit / magnitude).powi(2);
            self.squares.high *= factor;
            self.squares.low *= factor;
            self.unit = magnitude;
        }
        self.squares.add(weight * (magnitude / self.unit).powi(2));
    }

    fn rms(&self, total: f64) -> f64 {
        self.unit * (self.squares.value() / total).sqrt()
    }
}

#[derive(Default, Clone, Copy)]
struct Group {
    mass: Sum,
    origin: f64,
    shift: f64,
}

impl Group {
    fn next(mut self, error: f64, weight: f64) -> Result<(Self, f64, f64)> {
        if weight == 0. {
            return Ok((self, 0., 0.));
        }
        ensure!(error.is_finite(), "residual overflow");
        let past = self.mass.value();
        self.mass.add(weight);
        if past == 0. {
            self.origin = error;
            return Ok((self, 0., 0.));
        }
        let current = self.mass.value();
        let local = error - self.origin;
        let delta = local - self.shift;
        ensure!(delta.is_finite(), "within-group error range overflow");
        // Weighted pairwise centered-moment update. Use the smaller fraction
        // when the new row carries almost all the mass.
        self.shift = if weight <= past {
            self.shift + delta * (weight / current)
        } else {
            self.origin = error;
            -delta * (past / current)
        };
        ensure!(
            self.shift.is_finite() && (self.origin + self.shift).is_finite(),
            "group error mean overflow"
        );
        Ok((self, delta, weight * (past / current)))
    }
}

#[derive(Debug, PartialEq)]
pub struct Diagnostic {
    pub scores: WeightedReport,
    pub active_groups: usize,
    pub zero_mass_groups: usize,
    pub bias_rms: f64,
    pub within_rms: f64,
}

pub struct GroupedRegression {
    scores: WeightedScores,
    groups: BTreeMap<u64, Group>,
    within: Norm,
}

impl Default for GroupedRegression {
    fn default() -> Self {
        Self {
            scores: WeightedScores::regression(),
            groups: BTreeMap::new(),
            within: Norm::default(),
        }
    }
}

impl GroupedRegression {
    /// Reject invalid rows without inserting a key or consuming a row.
    /// A zero-weight row still needs a valid actual value and prediction.
    pub fn push(&mut self, key: u64, actual: f64, predicted: f64, weight: f64) -> Result<()> {
        ensure!(
            weight == 0. || (1e-6..=1e6).contains(&weight),
            "invalid row weight"
        );
        let prior = self.groups.get(&key).copied().unwrap_or_default();
        let (next, delta, factor) = prior.next(predicted - actual, weight)?;
        // Everything up to here is local. Once the ordinary report accepts
        // the row, the remaining two updates are infallible.
        self.scores.push(actual, predicted, weight)?;
        self.groups.insert(key, next);
        self.within.add(delta, factor);
        Ok(())
    }

    pub fn finish(self) -> Result<Diagnostic> {
        let scores = self.scores.finish()?;
        let mut between = Norm::default();
        let mut active = 0;
        for group in self.groups.values() {
            let mass = group.mass.value();
            if mass > 0. {
                active += 1;
                between.add(group.origin + group.shift, mass);
            }
        }
        let bias_rms = between.rms(scores.weight_sum);
        let within_rms = self.within.rms(scores.weight_sum);
        ensure!(
            bias_rms.is_finite() && within_rms.is_finite(),
            "non-finite diagnostic"
        );
        Ok(Diagnostic {
            scores,
            active_groups: active,
            zero_mass_groups: self.groups.len() - active,
            bias_rms,
            within_rms,
        })
    }
}
