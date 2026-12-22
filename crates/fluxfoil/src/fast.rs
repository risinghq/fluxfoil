//! The spectrum of the fast neutrons that threshold monitors agree on.
//!
//! docs/theory.md, "Fast flux", has the adjustment and its prior.

use std::collections::BTreeMap;
use std::sync::LazyLock;

use serde::{Deserialize, Serialize};

use crate::error::{Error, Result};
use crate::linear;
use crate::uncertain::{Share, Uncertain, propagate};

/// The reported flux is that of the neutrons above this energy.
const ABOVE_MEV: f64 = 1.0;
/// Standard deviation of ln(flux / fission spectrum) above `ABOVE_MEV`. It
/// grows below, by as much again for each decade of energy.
const SPREAD: f64 = 0.5;
/// Distance in ln(energy) over which that deviation stays correlated.
const REACH: f64 = 0.7;
const PASSES: usize = 100;
const SETTLED: f64 = 1e-9;
/// Parts of a group over which an own cross section is averaged.
const STEPS: usize = 50;

static GROUPS: LazyLock<Groups> = LazyLock::new(|| {
    toml::from_str(include_str!("../data/fast.toml")).expect("the embedded tables are valid")
});

#[derive(Deserialize)]
struct Groups {
    edges_mev: Vec<f64>,
    /// Fraction of the fission neutrons in each group.
    fission: Vec<f64>,
    /// For each reaction, how its rate in the fission spectrum divides.
    shares: BTreeMap<String, Vec<f64>>,
}

/// The rate of a threshold monitor over its mean cross section, with how the
/// rate divides over the groups in the fission spectrum.
pub struct Reading<'a> {
    pub fission_flux: &'a Uncertain,
    pub shares: &'a [f64],
}

#[derive(Debug, Serialize)]
pub struct FastSpectrum {
    /// Of the neutrons above `above_mev`, per cm² and second.
    pub flux: Uncertain,
    pub above_mev: f64,
    pub budget: Vec<Share>,
    pub groups: Vec<Group>,
    /// Absent with one monitor.
    pub reduced_chi_squared: Option<f64>,
}

#[derive(Debug, Serialize)]
pub struct Group {
    pub low_mev: f64,
    pub high_mev: f64,
    pub flux: Uncertain,
    /// What a fission spectrum with the same flux above `above_mev` has here.
    pub fission: f64,
}

/// The shares of a listed reaction.
pub fn listed(reaction: &str) -> Option<Vec<f64>> {
    GROUPS.shares.get(reaction).cloned()
}

/// The shares of a reaction whose cross section is given at some energies in
/// MeV, and the energy above which half of the reactions happen.
pub fn shares(points: &[[f64; 2]]) -> Result<(Vec<f64>, f64)> {
    let mut steps = Vec::new();
    for (edges, fission) in GROUPS.edges_mev.windows(2).zip(&GROUPS.fission) {
        let width = (edges[1] - edges[0]) / STEPS as f64;
        let energies = (0..STEPS).map(|i| edges[0] + (i as f64 + 0.5) * width);
        let weights: Vec<(f64, f64)> = energies.map(|e| (e, watt(e))).collect();
        let sum: f64 = weights.iter().map(|(_, w)| w).sum();
        steps.extend(
            weights
                .iter()
                .map(|(e, w)| (*e, fission * w / sum * between(points, *e))),
        );
    }
    let total: f64 = steps.iter().map(|(_, rate)| rate).sum();
    if total <= 0.0 {
        return Err(Error::new(
            "the cross section is zero between 0.1 and 20 MeV",
        ));
    }
    let shares = steps
        .chunks(STEPS)
        .map(|group| group.iter().map(|(_, rate)| rate / total).sum())
        .collect();
    let mut sum = 0.0;
    let half = steps.iter().find(|(_, rate)| {
        sum += rate;
        sum >= total / 2.0
    });
    Ok((shares, half.expect("the sum reaches its half").0))
}

/// The shape of the fission spectrum of U-235 inside a group.
fn watt(mev: f64) -> f64 {
    (-mev / 0.988).exp() * (2.249 * mev).sqrt().sinh()
}

/// Straight lines between the points, and zero outside them.
fn between(points: &[[f64; 2]], mev: f64) -> f64 {
    points
        .windows(2)
        .find(|pair| (pair[0][0]..=pair[1][0]).contains(&mev))
        .map_or(0.0, |pair| {
            let [[e0, s0], [e1, s1]] = [pair[0], pair[1]];
            s0 + (s1 - s0) * (mev - e0) / (e1 - e0)
        })
}

/// The spectrum closest to that of fission that explains the readings.
pub fn adjust(readings: &[Reading]) -> Result<FastSpectrum> {
    let edges = &GROUPS.edges_mev;
    let fission = &GROUPS.fission;
    let prior = prior(edges);
    let logs: Vec<Uncertain> = readings
        .iter()
        .map(|reading| propagate([reading.fission_flux], |[flux]| flux.ln()))
        .collect();

    let mut shape = vec![0.0; fission.len()];
    let mut settled = None;
    for _ in 0..PASSES {
        let fit = Fit::new(readings, &logs, &prior, &shape)?;
        let change = fit
            .shape
            .iter()
            .zip(&shape)
            .map(|(new, old)| (new - old).abs())
            .fold(0.0, f64::max);
        shape.clone_from(&fit.shape);
        if change < SETTLED {
            settled = Some(fit);
            break;
        }
    }
    let fit = settled.ok_or_else(|| {
        Error::new("no fast spectrum explains the rates of the threshold monitors together")
    })?;

    let level = fit.level.exp();
    let spectrum: Vec<f64> = fission
        .iter()
        .zip(&fit.shape)
        .map(|(share, s)| level * share * s.exp())
        .collect();
    let counted: Vec<bool> = edges.iter().map(|edge| *edge >= ABOVE_MEV).collect();
    let above = |values: &[f64]| -> f64 {
        let picked = values.iter().zip(&counted).filter(|(_, above)| **above);
        picked.map(|(value, _)| value).sum()
    };
    let flux = above(&spectrum);
    let weights: Vec<f64> = spectrum
        .iter()
        .zip(&counted)
        .map(|(value, above)| if *above { value / flux } else { 0.0 })
        .collect();
    let result = fit.flux(flux, &weights, &logs, &prior);
    let groups = (0..fission.len())
        .map(|g| {
            let mut alone = vec![0.0; fission.len()];
            alone[g] = 1.0;
            Group {
                low_mev: edges[g],
                high_mev: edges[g + 1],
                flux: fit.flux(spectrum[g], &alone, &logs, &prior),
                fission: flux * fission[g] / above(fission),
            }
        })
        .collect();
    Ok(FastSpectrum {
        budget: result.budget(),
        flux: result,
        above_mev: ABOVE_MEV,
        groups,
        reduced_chi_squared: fit.reduced_chi_squared,
    })
}

/// Covariance of ln(flux / fission spectrum) between the groups.
fn prior(edges: &[f64]) -> Vec<Vec<f64>> {
    let centres: Vec<f64> = edges
        .windows(2)
        .map(|pair| (pair[0] * pair[1]).sqrt().ln())
        .collect();
    let spread = |u: f64| SPREAD * (1.0 + (ABOVE_MEV.ln() - u).max(0.0) / 10_f64.ln());
    let row = |a: &f64| {
        let near = |b: &f64| (-((a - b) / REACH).powi(2) / 2.0).exp();
        centres
            .iter()
            .map(|b| near(b) * spread(*a) * spread(*b))
            .collect()
    };
    centres.iter().map(row).collect()
}

/// One linear step: `ln flux = level + ln fission + shape`.
struct Fit {
    level: f64,
    shape: Vec<f64>,
    reduced_chi_squared: Option<f64>,
    /// How the rate of each monitor divides over the groups now.
    shares: Vec<Vec<f64>>,
    /// Slopes of the level to the logarithm of each rate.
    to_level: Vec<f64>,
    /// The same for the shape, a row for each group.
    to_shape: Vec<Vec<f64>>,
}

impl Fit {
    fn new(
        readings: &[Reading],
        logs: &[Uncertain],
        prior: &[Vec<f64>],
        shape: &[f64],
    ) -> Result<Self> {
        let count = readings.len();
        let mut shares = Vec::new();
        let mut observed = Vec::new();
        for (reading, log) in readings.iter().zip(logs) {
            let parts: Vec<f64> = reading
                .shares
                .iter()
                .zip(shape)
                .map(|(w, s)| w * s.exp())
                .collect();
            let sum: f64 = parts.iter().sum();
            let parts: Vec<f64> = parts.iter().map(|part| part / sum).collect();
            observed.push(log.value - sum.ln() + dot(&parts, shape));
            shares.push(parts);
        }
        // Covariance of each group with each prediction, a row for each group.
        let shared: Vec<Vec<f64>> = prior
            .iter()
            .map(|row| shares.iter().map(|parts| dot(row, parts)).collect())
            .collect();
        let covariance: Vec<Vec<f64>> = (0..count)
            .map(|i| {
                (0..count)
                    .map(|k| {
                        let predicted: f64 = shares[i]
                            .iter()
                            .zip(&shared)
                            .map(|(w, row)| w * row[k])
                            .sum();
                        predicted + logs[i].covariance(&logs[k])
                    })
                    .collect()
            })
            .collect();
        let weights = linear::inverse(&covariance)
            .ok_or_else(|| Error::new("two threshold monitors give the same information"))?;

        let sums: Vec<f64> = weights.iter().map(|row| row.iter().sum()).collect();
        let total: f64 = sums.iter().sum();
        let to_level: Vec<f64> = sums.iter().map(|sum| sum / total).collect();
        let level = dot(&to_level, &observed);
        let to_shape: Vec<Vec<f64>> = shared
            .iter()
            .map(|row| {
                let gain: Vec<f64> = (0..count)
                    .map(|k| row.iter().zip(&weights).map(|(c, w)| c * w[k]).sum())
                    .collect();
                let sum: f64 = gain.iter().sum();
                gain.iter()
                    .zip(&to_level)
                    .map(|(g, l)| g - sum * l)
                    .collect()
            })
            .collect();
        let left: Vec<f64> = observed.iter().map(|y| y - level).collect();
        let chi: f64 = weights
            .iter()
            .zip(&left)
            .map(|(row, l)| l * dot(row, &left))
            .sum();
        Ok(Self {
            level,
            shape: to_shape.iter().map(|row| dot(row, &observed)).collect(),
            reduced_chi_squared: (count > 1).then(|| chi / (count - 1) as f64),
            shares,
            to_level,
            to_shape,
        })
    }

    /// `value`, the flux of some groups, with its uncertainty. `weights` is
    /// the share of each group in it.
    fn flux(
        &self,
        value: f64,
        weights: &[f64],
        logs: &[Uncertain],
        prior: &[Vec<f64>],
    ) -> Uncertain {
        let slopes: Vec<f64> = (0..logs.len())
            .map(|k| {
                let shape: f64 = weights
                    .iter()
                    .zip(&self.to_shape)
                    .map(|(w, row)| w * row[k])
                    .sum();
                self.to_level[k] + shape
            })
            .collect();
        // What the monitors say of the shape, less what the flux needs.
        let unknown: Vec<f64> = (0..weights.len())
            .map(|g| {
                let known: f64 = slopes
                    .iter()
                    .zip(&self.shares)
                    .map(|(s, row)| s * row[g])
                    .sum();
                known - weights[g]
            })
            .collect();
        let variance: f64 = prior
            .iter()
            .zip(&unknown)
            .map(|(row, u)| u * dot(row, &unknown))
            .sum();
        let shape = Uncertain::new(0.0, variance.max(0.0).sqrt(), "shape of the fast spectrum");
        let mut log =
            Uncertain::linear(0.0, slopes.iter().copied().zip(logs).chain([(1.0, &shape)]));
        log.value = value.ln();
        propagate([&log], |[log]| log.exp())
    }
}

fn dot(a: &[f64], b: &[f64]) -> f64 {
    a.iter().zip(b).map(|(a, b)| a * b).sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Flux over the fission spectrum in the TRIGA reactor in Ljubljana, by group,
    /// from the reference spectra of IRDFF-II.
    const REACTOR: [f64; 18] = [
        6.07, 3.68, 2.47, 1.96, 1.51, 1.19, 1.06, 0.99, 0.93, 0.86, 0.84, 0.90, 0.94, 0.86, 0.96,
        1.00, 0.82, 1.20,
    ];

    fn spectrum(ratios: &[f64], names: &[&str]) -> (FastSpectrum, f64) {
        let level = 1e12;
        let fluxes: Vec<(Uncertain, Vec<f64>)> = names
            .iter()
            .map(|name| {
                let shares = listed(name).unwrap();
                let flux = level * dot(&shares, ratios);
                (Uncertain::new(flux, 0.03 * flux, *name), shares)
            })
            .collect();
        let readings: Vec<Reading> = fluxes
            .iter()
            .map(|(flux, shares)| Reading {
                fission_flux: flux,
                shares,
            })
            .collect();
        let above = GROUPS
            .edges_mev
            .iter()
            .position(|e| *e >= ABOVE_MEV)
            .unwrap();
        let truth = level * dot(&GROUPS.fission[above..], &ratios[above..]);
        (adjust(&readings).unwrap(), truth)
    }

    #[test]
    fn rates_in_a_fission_spectrum_give_that_spectrum() {
        let (found, truth) = spectrum(&[1.0; 18], &["Ni-58(n,p)", "Al-27(n,a)"]);
        assert!((found.flux.value / truth - 1.0).abs() < 1e-9);
        for group in &found.groups {
            assert!((group.flux.value / group.fission - 1.0).abs() < 1e-9);
        }
    }

    #[test]
    fn monitors_with_other_thresholds_find_the_spectrum_of_a_reactor() {
        let (found, truth) = spectrum(&REACTOR, &["In-115(n,n')", "Ni-58(n,p)", "Al-27(n,a)"]);
        assert!(
            (found.flux.value / truth - 1.0).abs() < 0.02,
            "{}",
            found.flux.value / truth
        );
        assert!(found.flux.sigma() < 0.06 * found.flux.value);

        // Nickel alone sees nothing of the neutrons near 1 MeV and says so.
        let (alone, truth) = spectrum(&REACTOR, &["Ni-58(n,p)"]);
        let off = (alone.flux.value - truth).abs();
        assert!(off > 0.05 * truth && off < 1.5 * alone.flux.sigma());
        assert!(alone.reduced_chi_squared.is_none());
    }

    #[test]
    fn a_cross_section_in_points_divides_like_the_listed_one() {
        // Ni-58(n,p) of IRDFF-II, in millibarn.
        let points = [
            [0.7, 0.07],
            [1.0, 1.14],
            [1.2, 4.19],
            [1.5, 11.37],
            [2.0, 42.95],
            [2.5, 106.34],
            [3.0, 191.32],
            [3.5, 279.09],
            [4.0, 359.99],
            [5.0, 494.39],
            [6.0, 586.85],
            [7.0, 633.65],
            [8.0, 645.91],
            [9.0, 641.52],
            [10.0, 631.33],
            [12.0, 561.09],
            [14.0, 364.0],
            [16.0, 196.88],
            [20.0, 96.8],
        ];
        let (own, median) = shares(&points).unwrap();
        for (own, listed) in own.iter().zip(listed("Ni-58(n,p)").unwrap()) {
            assert!((own - listed).abs() < 0.01, "{own} for {listed}");
        }
        assert!((median - 4.05).abs() < 0.05, "{median}");
    }
}
