//! Gamma spectra and the energy scale of their channels.

use crate::error::{Error, Result};
use crate::linear;

/// Counts per channel with the counting times in seconds.
#[derive(Clone, Debug)]
pub struct Spectrum {
    pub live: f64,
    pub real: f64,
    counts: Vec<f64>,
}

impl Spectrum {
    /// `counts[0]` belongs to channel 1.
    pub fn new(live: f64, real: f64, counts: Vec<f64>) -> Result<Self> {
        if !(live > 0.0 && real.is_finite()) {
            return Err(Error::new(format!("live time {live} s is not above zero")));
        }
        if real < live {
            return Err(Error::new(format!(
                "real time {real} s is shorter than live time {live} s"
            )));
        }
        Ok(Self { live, real, counts })
    }

    /// Reads a TKA file: one number per line, the live and the real time in
    /// place of the first two channels.
    pub fn from_tka(text: &str) -> Result<Self> {
        let mut numbers = Vec::new();
        for (index, line) in text.lines().enumerate() {
            let line = line.trim();
            if line.is_empty() {
                continue;
            }
            match line.parse::<f64>() {
                Ok(number) if number >= 0.0 && number.is_finite() => numbers.push(number),
                _ => {
                    return Err(Error::new(format!(
                        "line {} is `{line}`, not a count",
                        index + 1
                    )));
                }
            }
        }
        let [live, real, ..] = numbers[..] else {
            return Err(Error::new("the file has no counting times"));
        };
        numbers[..2].fill(0.0);
        Self::new(live, real, numbers)
    }

    pub fn with_times(self, live: f64, real: f64) -> Result<Self> {
        Self::new(live, real, self.counts)
    }

    pub fn channels(&self) -> usize {
        self.counts.len()
    }

    /// The counts of channels `first..=last`, numbered from 1.
    pub fn slice(&self, first: usize, last: usize) -> &[f64] {
        &self.counts[first - 1..last]
    }
}

/// Channel as a polynomial in energy, through points read off a spectrum.
#[derive(Clone, Debug)]
pub struct EnergyScale {
    coefficients: Vec<f64>,
}

impl EnergyScale {
    /// `points` are `[energy in keV, channel]`. Two give a line, more a
    /// least-squares parabola.
    pub fn fit(points: &[[f64; 2]]) -> Result<Self> {
        let terms = points.len().min(3);
        let design: Vec<Vec<f64>> = points
            .iter()
            .map(|[energy, _]| (0..terms).map(|k| energy.powi(k as i32)).collect())
            .collect();
        let channels: Vec<f64> = points.iter().map(|p| p[1]).collect();
        let estimator = (terms >= 2)
            .then(|| linear::estimator(&design, &vec![1.0; points.len()]))
            .flatten()
            .ok_or_else(|| Error::new("the energy scale needs two or more different points"))?;
        let scale = Self {
            coefficients: linear::apply(&estimator, &channels),
        };
        if points.iter().any(|p| scale.channels_per_kev(p[0]) <= 0.0) {
            return Err(Error::new("the channels do not rise with the energy"));
        }
        Ok(scale)
    }

    pub fn channel(&self, energy_kev: f64) -> f64 {
        self.coefficients
            .iter()
            .rev()
            .fold(0.0, |sum, c| sum * energy_kev + c)
    }

    pub fn channels_per_kev(&self, energy_kev: f64) -> f64 {
        self.channel(energy_kev + 0.5) - self.channel(energy_kev - 0.5)
    }
}
