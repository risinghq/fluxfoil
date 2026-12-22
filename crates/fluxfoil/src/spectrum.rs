//! Gamma spectra, their counting times and the energy scale of their channels.

use crate::error::{Error, Result};
use crate::linear;

/// Counts per channel.
#[derive(Clone, Debug)]
pub struct Spectrum {
    counts: Vec<f64>,
}

impl Spectrum {
    /// `counts[0]` belongs to channel 1.
    pub fn new(counts: Vec<f64>) -> Self {
        Self { counts }
    }

    pub fn channels(&self) -> usize {
        self.counts.len()
    }

    /// The counts of channels `first..=last`, numbered from 1.
    pub fn slice(&self, first: usize, last: usize) -> &[f64] {
        &self.counts[first - 1..last]
    }
}

/// How long a count lasted, in seconds.
#[derive(Clone, Copy, Debug)]
pub struct Times {
    pub live: f64,
    pub real: f64,
}

impl Times {
    pub fn new(live: f64, real: f64) -> Result<Self> {
        if !(live > 0.0 && real.is_finite()) {
            return Err(Error::new(format!("live time {live} s is not above zero")));
        }
        if real < live {
            return Err(Error::new(format!(
                "real time {real} s is shorter than live time {live} s"
            )));
        }
        Ok(Self { live, real })
    }
}

/// Which channel an energy falls in.
#[derive(Clone, Debug)]
pub struct EnergyScale(Form);

/// Coefficients from the constant up.
#[derive(Clone, Debug)]
enum Form {
    /// Channel as a polynomial in energy, through points read off a spectrum.
    ByEnergy(Vec<f64>),
    /// Energy as a polynomial in channel, as a spectrum file has it.
    ByChannel(Vec<f64>),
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
        let scale = Self(Form::ByEnergy(linear::apply(&estimator, &channels)));
        if points.iter().any(|p| scale.channels_per_kev(p[0]) <= 0.0) {
            return Err(Error::new("the channels do not rise with the energy"));
        }
        Ok(scale)
    }

    /// The energy in keV as a polynomial in the channel, for a spectrum of
    /// `channels` channels.
    pub fn calibrated(coefficients: Vec<f64>, channels: usize) -> Result<Self> {
        let rises = (1..=channels).all(|c| slope(&coefficients, c as f64) > 0.0);
        if !rises || !coefficients.iter().all(|c| c.is_finite()) {
            return Err(Error::new("the energies do not rise with the channel"));
        }
        Ok(Self(Form::ByChannel(coefficients)))
    }

    pub fn channel(&self, energy_kev: f64) -> f64 {
        match &self.0 {
            Form::ByEnergy(coefficients) => polynomial(coefficients, energy_kev),
            Form::ByChannel(coefficients) => {
                // Newton's method. A scale is almost a straight line.
                let mut channel = (energy_kev - coefficients[0]) / coefficients[1];
                for _ in 0..8 {
                    let away = polynomial(coefficients, channel) - energy_kev;
                    channel -= away / slope(coefficients, channel);
                }
                channel
            }
        }
    }

    pub fn channels_per_kev(&self, energy_kev: f64) -> f64 {
        self.channel(energy_kev + 0.5) - self.channel(energy_kev - 0.5)
    }
}

fn polynomial(coefficients: &[f64], x: f64) -> f64 {
    coefficients.iter().rev().fold(0.0, |sum, c| sum * x + c)
}

fn slope(coefficients: &[f64], x: f64) -> f64 {
    let terms = coefficients.iter().enumerate().skip(1).rev();
    terms.fold(0.0, |sum, (k, c)| sum * x + k as f64 * c)
}
