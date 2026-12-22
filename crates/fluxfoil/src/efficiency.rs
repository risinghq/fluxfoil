//! Full-energy peak efficiency of a detector as a curve through the lines of
//! a certified source.

use serde::Serialize;

use crate::error::{Error, Result};
use crate::linear;
use crate::peak::Peak;
use crate::uncertain::{Uncertain, propagate};

const DEFAULT_DEGREE: usize = 3;
/// Points of a sampled curve.
const SAMPLES: usize = 60;

/// The efficiency measured at one line of the source, in units of 1/activity:
/// photons counted over photons emitted per decay.
#[derive(Clone, Debug)]
pub struct Point {
    pub energy_kev: f64,
    pub peak: Peak,
    pub counts_per_decay: Uncertain,
    /// None when coincidence summing is not calculated.
    pub coincidence: Option<Uncertain>,
}

/// `ln ε = Σ cₖ (ln E)ᵏ - ln A`.
#[derive(Clone, Debug)]
pub struct Curve {
    coefficients: Vec<Uncertain>,
    activity: Uncertain,
    range_kev: [f64; 2],
    pub points: Vec<FittedPoint>,
    /// Squared deviations over their variances, per degree of freedom.
    pub reduced_chi_squared: Option<f64>,
}

#[derive(Clone, Debug, Serialize)]
pub struct FittedPoint {
    pub energy_kev: f64,
    pub peak: Peak,
    pub efficiency: f64,
    /// Relative to the curve.
    pub deviation: f64,
    /// Relative, from counting and the line's intensity.
    pub deviation_sigma: f64,
    /// Share of the counts that coincidence summing leaves in the peak.
    pub coincidence: Option<Uncertain>,
}

/// The curve at one energy, to draw.
#[derive(Clone, Debug, Serialize)]
pub struct CurvePoint {
    pub energy_kev: f64,
    pub efficiency: Uncertain,
}

/// Fits the points with a polynomial of `degree`, or of the default degree if
/// there are enough points for it.
pub fn fit(points: &[Point], activity: Uncertain, degree: Option<usize>) -> Result<Curve> {
    let most = points.len().saturating_sub(1);
    let degree = degree.unwrap_or(DEFAULT_DEGREE.min(most.saturating_sub(1).max(1)));
    if degree > most {
        return Err(Error::new(format!(
            "a curve of degree {degree} needs {} lines and the source gives {}",
            degree + 1,
            points.len()
        )));
    }

    let logs: Vec<Uncertain> = points
        .iter()
        .map(|p| propagate([&p.counts_per_decay], |[c]| c.ln()))
        .collect();
    let variances: Vec<f64> = logs.iter().map(Uncertain::variance).collect();
    let design: Vec<Vec<f64>> = points
        .iter()
        .map(|p| powers(p.energy_kev, degree))
        .collect();
    let estimator = linear::estimator(&design, &variances)
        .ok_or_else(|| Error::new("the lines are too close together for the efficiency curve"))?;
    let mut coefficients: Vec<Uncertain> = estimator
        .iter()
        .map(|row| Uncertain::linear(0.0, row.iter().copied().zip(&logs)))
        .collect();

    let deviations: Vec<f64> = design
        .iter()
        .zip(&logs)
        .map(|(row, log)| log.value - polynomial(&coefficients, row).value)
        .collect();
    let freedom = points.len() - degree - 1;
    let reduced_chi_squared = (freedom > 0).then(|| {
        deviations
            .iter()
            .zip(&variances)
            .map(|(d, v)| d * d / v)
            .sum::<f64>()
            / freedom as f64
    });
    if let Some(excess) = reduced_chi_squared.filter(|chi| *chi > 1.0) {
        widen(&mut coefficients, &estimator, &variances, excess - 1.0);
    }

    let energies = || points.iter().map(|p| p.energy_kev);
    Ok(Curve {
        range_kev: [
            energies().fold(f64::INFINITY, f64::min),
            energies().fold(0.0, f64::max),
        ],
        points: points
            .iter()
            .zip(deviations.iter().zip(&variances))
            .map(|(p, (deviation, variance))| FittedPoint {
                energy_kev: p.energy_kev,
                peak: p.peak.clone(),
                efficiency: p.counts_per_decay.value / activity.value,
                deviation: *deviation,
                deviation_sigma: variance.sqrt(),
                coincidence: p.coincidence.clone(),
            })
            .collect(),
        coefficients,
        activity,
        reduced_chi_squared,
    })
}

/// Adds the scatter that the points' own uncertainties leave unexplained.
fn widen(coefficients: &mut [Uncertain], estimator: &[Vec<f64>], variances: &[f64], excess: f64) {
    for (coefficient, row) in coefficients.iter_mut().zip(estimator) {
        let scatter: Vec<Uncertain> = variances
            .iter()
            .enumerate()
            .map(|(i, v)| {
                Uncertain::new(0.0, (excess * v).sqrt(), format!("efficiency scatter {i}"))
            })
            .collect();
        let extra = Uncertain::linear(0.0, row.iter().copied().zip(&scatter));
        *coefficient = Uncertain::linear(0.0, [(1.0, &*coefficient), (1.0, &extra)]);
    }
}

impl Curve {
    pub fn degree(&self) -> usize {
        self.coefficients.len() - 1
    }

    /// The curve over its range, at energies evenly spaced in the logarithm.
    pub fn sampled(&self) -> Result<Vec<CurvePoint>> {
        let [low, high] = self.range_kev;
        (0..SAMPLES)
            .map(|i| {
                let energy_kev = low * (high / low).powf(i as f64 / (SAMPLES - 1) as f64);
                Ok(CurvePoint {
                    energy_kev,
                    efficiency: self.at(energy_kev)?,
                })
            })
            .collect()
    }

    /// The value at `energy_kev`, or at the nearer end of the range.
    pub fn nearest(&self, energy_kev: f64) -> f64 {
        let [low, high] = self.range_kev;
        let powers = powers(energy_kev.clamp(low, high), self.degree());
        polynomial(&self.coefficients, &powers).value.exp() / self.activity.value
    }

    pub fn at(&self, energy_kev: f64) -> Result<Uncertain> {
        let [low, high] = self.range_kev;
        // A monitor line may sit a hair outside, never where the curve is a guess.
        if !(low - 1.0..=high + 1.0).contains(&energy_kev) {
            return Err(Error::new(format!(
                "the efficiency is calibrated from {low:.0} to {high:.0} keV, not at {energy_kev:.1} keV"
            )));
        }
        let log = polynomial(&self.coefficients, &powers(energy_kev, self.degree()));
        Ok(propagate([&log, &self.activity], |[log, activity]| {
            log.exp() / activity
        }))
    }
}

fn polynomial(coefficients: &[Uncertain], powers: &[f64]) -> Uncertain {
    Uncertain::linear(0.0, powers.iter().copied().zip(coefficients))
}

fn powers(energy_kev: f64, degree: usize) -> Vec<f64> {
    let x = (energy_kev / 500.0).ln();
    (0..=degree).map(|k| x.powi(k as i32)).collect()
}
