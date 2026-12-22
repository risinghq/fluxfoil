//! Net counts of a full-energy peak by region summation.
//!
//! docs/theory.md, "Peak area", has the continuum and its variance.

use serde::{Deserialize, Serialize};

use crate::error::{Error, Result};
use crate::file::Area;
use crate::spectrum::{EnergyScale, Spectrum};

/// How far from its expected energy a peak may sit.
const SEARCH_KEV: f64 = 2.0;
/// Half the width of a peak's region, in units of its FWHM.
const HALF_WIDTH: f64 = 1.5;
/// Net counts below this many standard uncertainties are not a peak.
const SIGNIFICANT: f64 = 3.0;

/// The channels of a peak, both ends included.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(from = "[usize; 2]", into = "[usize; 2]")]
pub struct Region {
    pub first: usize,
    pub last: usize,
}

impl From<[usize; 2]> for Region {
    fn from([first, last]: [usize; 2]) -> Self {
        Self { first, last }
    }
}

impl From<Region> for [usize; 2] {
    fn from(region: Region) -> Self {
        [region.first, region.last]
    }
}

/// How many channels on each side of a region give its continuum: `4`, or
/// `[4, 8]` for the left and the right.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(from = "SidesForm")]
pub struct Sides {
    pub left: usize,
    pub right: usize,
}

#[derive(Deserialize)]
#[serde(
    untagged,
    expecting = "expected a number of channels, or one for the left and one for the right"
)]
enum SidesForm {
    Both(usize),
    Each([usize; 2]),
}

impl From<SidesForm> for Sides {
    fn from(form: SidesForm) -> Self {
        let [left, right] = match form {
            SidesForm::Both(side) => [side, side],
            SidesForm::Each(sides) => sides,
        };
        Self { left, right }
    }
}

impl Default for Sides {
    fn default() -> Self {
        Self { left: 4, right: 4 }
    }
}

#[derive(Clone, Debug, Serialize)]
pub struct Peak {
    pub net: f64,
    pub net_sigma: f64,
    /// Absent when a file gives the area.
    pub summed: Option<Summed>,
}

/// How the counts of a spectrum gave a net area.
#[derive(Clone, Debug, Serialize)]
pub struct Summed {
    pub region: Region,
    pub centroid: f64,
    pub continuum: f64,
    pub trace: Trace,
}

/// The counts of a peak and of as many channels again on each side, to draw.
#[derive(Clone, Debug, Serialize)]
pub struct Trace {
    /// The channel of the first count.
    pub first: usize,
    pub counts: Vec<f64>,
    /// Counts of the continuum in each channel of the region.
    pub continuum: Vec<f64>,
}

impl Peak {
    fn new(net: f64, net_sigma: f64, summed: Option<Summed>) -> Result<Self> {
        if net < SIGNIFICANT * net_sigma || net <= 0.0 {
            return Err(Error::new(format!(
                "{net:.0} ± {net_sigma:.0} net counts are not a peak"
            )));
        }
        Ok(Self {
            net,
            net_sigma,
            summed,
        })
    }
}

/// Finds the peak at `energies[0]` and sums it with every other line of the
/// nuclide in `energies` that its region or continuum would touch. The second
/// value lists the indices of the lines the region holds.
pub fn find(
    spectrum: &Spectrum,
    scale: &EnergyScale,
    energies: &[f64],
    sides: Sides,
) -> Result<(Peak, Vec<usize>)> {
    let main = energies[0];
    let (top, fwhm) = summit(spectrum, scale, main)?;
    let half = HALF_WIDTH * fwhm;

    let shift = top - scale.channel(main);
    let mut held = vec![(0, top)];
    let mut waiting: Vec<(usize, f64)> = energies
        .iter()
        .enumerate()
        .skip(1)
        .map(|(i, e)| (i, scale.channel(*e) + shift))
        .collect();
    let touches = |held: f64, other: f64| {
        let side = if other < held {
            sides.left
        } else {
            sides.right
        };
        (other - held).abs() < 2.0 * half + side as f64
    };
    while let Some(near) = waiting
        .iter()
        .position(|(_, c)| held.iter().any(|(_, h)| touches(*h, *c)))
    {
        held.push(waiting.swap_remove(near));
    }

    let low = held.iter().map(|h| h.1).fold(f64::INFINITY, f64::min);
    let high = held.iter().map(|h| h.1).fold(0.0, f64::max);
    let region = Region {
        first: (low - half).round().max(1.0) as usize,
        last: (high + half).round() as usize,
    };
    let peak = measure(spectrum, region, sides)?;
    Ok((peak, held.into_iter().map(|h| h.0).collect()))
}

/// The position of the highest point near `energy` and its FWHM, in channels.
fn summit(spectrum: &Spectrum, scale: &EnergyScale, energy: f64) -> Result<(f64, f64)> {
    let expected = scale.channel(energy);
    let search = (SEARCH_KEV * scale.channels_per_kev(energy)).max(2.0);
    let first = (expected - search).round();
    let last = (expected + search).round();
    // Room to walk down both flanks of the peak.
    let margin = 4.0 * search;
    if first - margin < 1.0 || last + margin > spectrum.channels() as f64 {
        return Err(Error::new(format!(
            "channel {expected:.0} is too close to the end of the spectrum"
        )));
    }

    let at = |channel: usize| spectrum.slice(channel, channel)[0];
    let smooth = |c: usize| (at(c - 1) + 2.0 * at(c) + at(c + 1)) / 4.0;
    let (first, last, margin) = (first as usize, last as usize, margin as usize);
    let top = (first..=last)
        .max_by(|a, b| smooth(*a).total_cmp(&smooth(*b)))
        .unwrap_or(first);
    let floor = (top - margin..=top + margin)
        .map(smooth)
        .fold(f64::INFINITY, f64::min);
    let half = (at(top) + floor) / 2.0;

    let left = (top - margin..top).rev().find(|c| at(*c) < half);
    let right = (top + 1..=top + margin).find(|c| at(*c) < half);
    let (Some(left), Some(right)) = (left, right) else {
        return Err(Error::new(format!(
            "no peak stands out near channel {expected:.0}"
        )));
    };
    let crossing = |outside: usize, inside: usize| {
        let step = (half - at(outside)) / (at(inside) - at(outside));
        outside as f64 + step * (inside as f64 - outside as f64)
    };
    let (left, right) = (crossing(left, left + 1), crossing(right, right - 1));
    Ok(((left + right) / 2.0, right - left))
}

/// Sums `region` above a continuum that steps down under the peak.
pub fn measure(spectrum: &Spectrum, region: Region, sides: Sides) -> Result<Peak> {
    let Region { first, last } = region;
    if first <= sides.left || first > last || last + sides.right > spectrum.channels() {
        return Err(Error::new(format!(
            "region {first} to {last} does not fit the spectrum with {} channels before it and {} \
             after it",
            sides.left, sides.right
        )));
    }
    let counts = spectrum.slice(first, last);
    let gross: f64 = counts.iter().sum();
    let width = counts.len() as f64;
    let before = spectrum.slice(first - sides.left, first - 1);
    let after = spectrum.slice(last + 1, last + sides.right);
    // The mean of a side and the variance of that mean.
    let level = |side: &[f64]| {
        let (sum, channels) = (side.iter().sum::<f64>(), side.len() as f64);
        (sum / channels, sum / (channels * channels))
    };
    let ((left, left_variance), (right, right_variance)) = (level(before), level(after));

    let mut below = 0.0;
    let mut net_moment = 0.0;
    let mut levels = Vec::with_capacity(counts.len());
    for (i, count) in counts.iter().enumerate() {
        below += count;
        let step = if gross > 0.0 { below / gross } else { 0.5 };
        let level = left + (right - left) * step;
        levels.push(level);
        net_moment += (count - level) * i as f64;
    }
    let continuum: f64 = levels.iter().sum();
    let net = gross - continuum;
    let net_sigma = (gross + (width / 2.0).powi(2) * (left_variance + right_variance)).sqrt();

    let margin = counts.len().max(sides.left).max(sides.right);
    let start = first.saturating_sub(margin).max(1);
    let end = (last + margin).min(spectrum.channels());
    let summed = Summed {
        region,
        centroid: first as f64 + net_moment / net,
        continuum,
        trace: Trace {
            first: start,
            counts: spectrum.slice(start, end).to_vec(),
            continuum: levels,
        },
    };
    Peak::new(net, net_sigma, Some(summed))
        .map_err(|e| e.within(format_args!("channels {first} to {last}")))
}

/// Takes the area nearest to `energies[0]`. The second value lists the indices
/// of the lines that no other area of the file separates from it.
pub fn pick(areas: &[Area], energies: &[f64]) -> Result<(Peak, Vec<usize>)> {
    let nearest = |energy: f64| {
        areas
            .iter()
            .enumerate()
            .map(|(i, area)| (i, (area.energy_kev - energy).abs()))
            .filter(|(_, away)| *away <= SEARCH_KEV)
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(i, _)| i)
    };
    let found = nearest(energies[0])
        .ok_or_else(|| Error::new(format!("the file lists no peak within {SEARCH_KEV} keV")))?;
    let peak = Peak::new(areas[found].net, areas[found].net_sigma, None)?;
    let held = (0..energies.len())
        .filter(|&i| nearest(energies[i]) == Some(found))
        .collect();
    Ok((peak, held))
}
