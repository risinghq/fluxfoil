//! Thermal and epithermal flux from the capture rates of two or more monitors.
//! docs/theory.md, "Flux", states the model and its conventions.

use crate::catalogue::Capture;
use crate::error::{Error, Result};
use crate::linear;
use crate::sample::Shielding;
use crate::uncertain::{Uncertain, propagate};

/// Lower limit of the epithermal range, in eV.
const CADMIUM_EV: f64 = 0.55;
/// `2 √(0.0253 / 0.55)`, the 1/v part of a resonance integral over σ0.
const INVERSE_V: f64 = 0.429;
const BARN: f64 = 1e-24;

const ALPHA_RANGE: [f64; 2] = [-0.45, 1.0];
const ALPHA_STEPS: usize = 290;
/// Rounds of weighting the monitors by the uncertainty of the last solution.
const ROUNDS: usize = 5;
/// Rise in chi-squared up to which a second solution is reported, three
/// standard uncertainties of one parameter.
const COMPARABLE: f64 = 9.0;

/// What the flux calculation needs from one monitor.
pub struct Probe<'a> {
    pub capture: &'a Capture,
    /// Reactions per target atom and second.
    pub rate: Uncertain,
    pub shielding: Shielding,
    /// The share of the epithermal reactions that a cadmium cover lets
    /// through. A bare monitor has none.
    pub cadmium: Option<Uncertain>,
}

#[derive(Clone, Debug)]
pub struct Flux {
    /// Conventional 2200 m/s flux, per cm² and second.
    pub thermal: Uncertain,
    /// Epithermal flux per unit lethargy at 1 eV, per cm² and second.
    pub epithermal: Uncertain,
    pub alpha: Uncertain,
    /// Measured minus fitted rate of each monitor over its uncertainty.
    /// Empty when the solution passes through every monitor.
    pub residuals: Vec<f64>,
}

/// Solves for both fluxes with the shape parameter given.
pub fn solve(probes: &[Probe], alpha: &Uncertain) -> Result<Flux> {
    if probes.len() < 2 {
        return Err(Error::new(
            "the thermal and the epithermal flux need two or more capture monitors",
        ));
    }
    let mut variance: Vec<f64> = probes.iter().map(|p| p.rate.variance()).collect();
    let mut state = State::default();
    for _ in 0..ROUNDS {
        state = fluxes(probes, alpha.value, &variance).ok_or_else(undetermined)?;
        variance = variances(probes, &state, alpha);
    }
    let residuals = residuals(probes, &state, alpha);
    let design: Vec<Vec<f64>> = probes.iter().map(|p| p.row(alpha.value)).collect();
    finish(state, alpha.clone(), &design, &variance, residuals)
}

/// Solves for both fluxes and the shape parameter. More than one solution can
/// describe the same rates: the best comes first and the comparable ones follow.
pub fn solve_with_alpha(probes: &[Probe]) -> Result<Vec<Flux>> {
    if probes.len() < 3 {
        return Err(Error::new(
            "fitting alpha needs three or more capture monitors; give `alpha` a value under [flux]",
        ));
    }
    let start: Vec<f64> = probes.iter().map(|p| p.rate.variance()).collect();
    let misfit = |alpha: f64, variance: &[f64]| {
        fluxes(probes, alpha, variance)
            .map_or(f64::INFINITY, |state| misfit(probes, &state, variance))
    };

    let [low, high] = ALPHA_RANGE;
    let step = (high - low) / ALPHA_STEPS as f64;
    let scan: Vec<f64> = (0..=ALPHA_STEPS)
        .map(|i| misfit(low + step * i as f64, &start))
        .collect();
    let mut solutions = Vec::new();
    for i in 1..ALPHA_STEPS {
        if !(scan[i] < scan[i - 1] && scan[i] <= scan[i + 1]) {
            continue;
        }
        let centre = low + step * i as f64;
        let mut variance = start.clone();
        let mut best = centre;
        for _ in 0..ROUNDS {
            best = minimum(centre - step, centre + step, |a| misfit(a, &variance));
            if let Some(state) = fluxes(probes, best, &variance) {
                variance = variances(probes, &state, &Uncertain::exact(best));
            }
        }
        let Some(state) = fluxes(probes, best, &variance) else {
            continue;
        };
        if state.thermal <= 0.0 || state.epithermal <= 0.0 {
            continue;
        }
        let design: Vec<Vec<f64>> = probes.iter().map(|p| p.row_with_slope(&state)).collect();
        let alpha = Uncertain::exact(best);
        let residuals = residuals(probes, &state, &alpha);
        if let Ok(flux) = finish(state, alpha, &design, &variance, residuals) {
            solutions.push((misfit(best, &variance), flux));
        }
    }
    if solutions.is_empty() {
        return Err(undetermined());
    }
    solutions.sort_by(|a, b| a.0.total_cmp(&b.0));
    let limit = solutions[0].0 + COMPARABLE;
    solutions.retain(|(misfit, _)| *misfit <= limit);
    Ok(solutions.into_iter().map(|(_, flux)| flux).collect())
}

fn undetermined() -> Error {
    Error::new("the monitors do not determine a positive thermal and epithermal flux")
}

#[derive(Clone, Copy, Debug, Default)]
struct State {
    thermal: f64,
    epithermal: f64,
    alpha: f64,
}

impl Probe<'_> {
    /// Rate per unit thermal flux and per unit epithermal flux.
    fn row(&self, alpha: f64) -> Vec<f64> {
        let c = self.capture;
        let [thermal, epithermal] = response(
            self.shielding.thermal.value,
            self.shielding.resonance.value,
            c.westcott,
            c.thermal.value,
            c.integral.value,
            c.effective_energy_ev.value,
            alpha,
        );
        match &self.cadmium {
            None => vec![thermal, epithermal],
            Some(passed) => vec![0.0, passed.value * epithermal],
        }
    }

    fn row_with_slope(&self, state: &State) -> Vec<f64> {
        const STEP: f64 = 1e-5;
        let mut row = self.row(state.alpha);
        let rise = self.row(state.alpha + STEP)[1] - self.row(state.alpha - STEP)[1];
        row.push(state.epithermal * rise / (2.0 * STEP));
        row
    }

    /// Measured minus expected rate, with every uncertainty that enters it.
    fn residual(&self, state: &State, alpha: &Uncertain) -> Uncertain {
        let c = self.capture;
        let bare = Uncertain::exact(1.0);
        let thermal_flux = match self.cadmium {
            None => state.thermal,
            Some(_) => 0.0,
        };
        propagate(
            [
                &self.rate,
                &self.shielding.thermal,
                &self.shielding.resonance,
                self.cadmium.as_ref().unwrap_or(&bare),
                &c.thermal,
                &c.integral,
                &c.effective_energy_ev,
                alpha,
            ],
            |[
                rate,
                thermal_g,
                resonance_g,
                passed,
                thermal,
                integral,
                energy,
                alpha,
            ]| {
                let [a, b] = response(
                    thermal_g,
                    resonance_g,
                    c.westcott,
                    thermal,
                    integral,
                    energy,
                    alpha,
                );
                rate - a * thermal_flux - passed * b * state.epithermal
            },
        )
    }
}

fn response(
    thermal_shielding: f64,
    resonance_shielding: f64,
    westcott: f64,
    thermal: f64,
    integral: f64,
    energy: f64,
    alpha: f64,
) -> [f64; 2] {
    let tail = INVERSE_V * thermal;
    let resonances = resonance_shielding * (integral - tail) / energy.powf(alpha);
    let inverse_v = tail / ((2.0 * alpha + 1.0) * CADMIUM_EV.powf(alpha));
    [
        BARN * thermal_shielding * westcott * thermal,
        BARN * (resonances + inverse_v),
    ]
}

fn fluxes(probes: &[Probe], alpha: f64, variance: &[f64]) -> Option<State> {
    let design: Vec<Vec<f64>> = probes.iter().map(|p| p.row(alpha)).collect();
    let rates: Vec<f64> = probes.iter().map(|p| p.rate.value).collect();
    let solution = linear::apply(&linear::estimator(&design, variance)?, &rates);
    Some(State {
        thermal: solution[0],
        epithermal: solution[1],
        alpha,
    })
}

fn residuals(probes: &[Probe], state: &State, alpha: &Uncertain) -> Vec<Uncertain> {
    probes.iter().map(|p| p.residual(state, alpha)).collect()
}

fn variances(probes: &[Probe], state: &State, alpha: &Uncertain) -> Vec<f64> {
    residuals(probes, state, alpha)
        .iter()
        .map(Uncertain::variance)
        .collect()
}

fn misfit(probes: &[Probe], state: &State, variance: &[f64]) -> f64 {
    probes
        .iter()
        .zip(variance)
        .map(|(p, v)| {
            let row = p.row(state.alpha);
            (p.rate.value - row[0] * state.thermal - row[1] * state.epithermal).powi(2) / v
        })
        .sum()
}

/// Turns the uncertain residuals into the uncertainty of the solution.
fn finish(
    state: State,
    alpha: Uncertain,
    design: &[Vec<f64>],
    variance: &[f64],
    residuals: Vec<Uncertain>,
) -> Result<Flux> {
    if state.thermal <= 0.0 || state.epithermal <= 0.0 {
        return Err(undetermined());
    }
    let estimator = linear::estimator(design, variance).ok_or_else(undetermined)?;
    // At the solution the residuals' values no longer move the unknowns, so
    // only their uncertainties are carried over.
    let moved = |k: usize, value: f64| {
        let mut unknown = Uncertain::linear(0.0, estimator[k].iter().copied().zip(&residuals));
        unknown.value = value;
        unknown
    };
    let thermal = moved(0, state.thermal);
    let epithermal = moved(1, state.epithermal);
    let alpha = if estimator.len() == 3 {
        moved(2, state.alpha)
    } else {
        alpha
    };
    let unknowns: Vec<Uncertain> = (0..estimator.len()).map(|k| moved(k, 0.0)).collect();
    let left = design.iter().zip(&residuals).map(|(row, residual)| {
        let fitted = row.iter().map(|j| -j).zip(&unknowns);
        let left = Uncertain::linear(0.0, fitted.chain([(1.0, residual)]));
        left.value / left.sigma()
    });
    let residuals = if design.len() > estimator.len() {
        left.collect()
    } else {
        Vec::new()
    };
    Ok(Flux {
        residuals,
        thermal,
        epithermal,
        alpha,
    })
}

/// Golden-section search for the minimum of `f` between `low` and `high`.
fn minimum(mut low: f64, mut high: f64, f: impl Fn(f64) -> f64) -> f64 {
    const GOLDEN: f64 = 0.618_033_988_749_895;
    let mut left = high - GOLDEN * (high - low);
    let mut right = low + GOLDEN * (high - low);
    let (mut at_left, mut at_right) = (f(left), f(right));
    while high - low > 1e-10 {
        if at_left < at_right {
            (high, right, at_right) = (right, left, at_left);
            left = high - GOLDEN * (high - low);
            at_left = f(left);
        } else {
            (low, left, at_left) = (left, right, at_right);
            right = low + GOLDEN * (high - low);
            at_right = f(right);
        }
    }
    (low + high) / 2.0
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalogue::{Catalogue, Reaction};

    /// Thermal over epithermal flux in the Thetis reactor, where alpha is
    /// 0.0757. docs/theory.md, "Cadmium covers", has the source.
    const FLUX_RATIO: [f64; 2] = [159.9, 5.2];

    #[test]
    fn cadmium_ratios_match_the_measured_ones() {
        let state = State {
            thermal: FLUX_RATIO[0],
            epithermal: 1.0,
            alpha: 0.0757,
        };
        let catalogue = Catalogue::built_in();
        for (target, passed, measured) in [
            ("Au-197", 0.991, 12.71),
            ("Mn-55", 1.0, 203.2),
            ("Co-59", 1.0, 114.7),
            ("Mo-98", 1.0, 5.433),
            ("Zr-94", 1.0, 57.16),
            ("Zr-96", 1.0, 2.006),
        ] {
            let Reaction::Capture(capture) = &catalogue.target(target).unwrap().reaction else {
                panic!("{target} captures neutrons");
            };
            let rate = |cadmium: Option<f64>| {
                let probe = Probe {
                    capture,
                    rate: Uncertain::exact(1.0),
                    shielding: Shielding {
                        thermal: Uncertain::exact(1.0),
                        resonance: Uncertain::exact(1.0),
                    },
                    cadmium: cadmium.map(Uncertain::exact),
                };
                let row = probe.row(state.alpha);
                row[0] * state.thermal + row[1] * state.epithermal
            };
            let ratio = rate(None) / rate(Some(passed));
            let integral = capture.integral.sigma() / capture.integral.value;
            let limit = 2.0 * integral.hypot(FLUX_RATIO[1] / FLUX_RATIO[0]);
            assert!(
                (ratio / measured - 1.0).abs() < limit,
                "{target}: {ratio} for {measured}"
            );
        }
    }
}
