//! From an input file and its spectra to the flux.

use serde::Serialize;

use crate::activity::{self, Reading};
use crate::catalogue::{Catalogue, Decay};
use crate::efficiency::{self, Curve, CurvePoint, FittedPoint, Point};
use crate::error::{Error, Result};
use crate::flux::{self, Flux, Probe};
use crate::irradiation::{Calibration, Count, Irradiation, LineChoice, Monitor};
use crate::peak::Peak;
use crate::sample::Sample;
use crate::spectrum::{EnergyScale, Spectrum};
use crate::time::Moment;
use crate::uncertain::{Share, Uncertain, propagate};

/// Lines of a calibration source below this many photons per decay are used
/// only when the input names them.
const CALIBRATION_INTENSITY: f64 = 0.02;
/// Difference between two lines of a monitor that is worth a warning, in
/// standard uncertainties.
const DISCREPANT: f64 = 3.0;
/// Reduced chi-squared above which the efficiency curve is worth a warning.
const POOR_CURVE: f64 = 4.0;

#[derive(Debug, Serialize)]
pub struct Evaluation {
    pub name: String,
    pub flux: FluxReport,
    /// Other solutions that describe the same rates when alpha is fitted.
    pub alternatives: Vec<FluxReport>,
    pub monitors: Vec<MonitorReport>,
    pub efficiency: EfficiencyReport,
    pub warnings: Vec<String>,
}

#[derive(Debug, Serialize)]
pub struct FluxReport {
    /// Conventional 2200 m/s flux, per cm² and second.
    pub thermal: Uncertain,
    /// Epithermal flux per unit lethargy at 1 eV, per cm² and second.
    pub epithermal: Uncertain,
    /// Thermal over epithermal.
    pub ratio: Uncertain,
    pub alpha: Uncertain,
    /// Between the thermal and the epithermal flux.
    pub correlation: f64,
    pub thermal_budget: Vec<Share>,
    pub epithermal_budget: Vec<Share>,
    /// One per monitor, in standard uncertainties. Empty when the solution
    /// passes through every monitor.
    pub residuals: Vec<f64>,
}

#[derive(Debug, Serialize)]
pub struct MonitorReport {
    pub name: String,
    pub target: String,
    pub lines: Vec<LineReport>,
    /// In Bq, when the irradiation ended.
    pub activity: Uncertain,
    pub atoms: Uncertain,
    pub thermal_shielding: Uncertain,
    pub resonance_shielding: Uncertain,
    /// Reactions per atom and second.
    pub rate: Uncertain,
}

#[derive(Debug, Serialize)]
pub struct LineReport {
    pub energy_kev: f64,
    pub peak: Peak,
    pub efficiency: Uncertain,
    /// In Bq, when counting began.
    pub activity: Uncertain,
}

#[derive(Debug, Serialize)]
pub struct EfficiencyReport {
    pub degree: usize,
    pub reduced_chi_squared: Option<f64>,
    pub curve: Vec<CurvePoint>,
    pub points: Vec<FittedPoint>,
}

/// Evaluates `input`. `load` returns the text of a spectrum by the name the
/// input gives it.
pub fn evaluate(input: &Irradiation, load: impl Fn(&str) -> Result<String>) -> Result<Evaluation> {
    let mut warnings = Vec::new();
    let catalogue = Catalogue::with(input)?;
    let scale = EnergyScale::fit(&input.detector.energy_points)
        .map_err(|e| e.within("[detector] energy_points"))?;
    let curve = calibrate(&catalogue, &input.detector.efficiency, &scale, &load)
        .map_err(|e| e.within("[detector.efficiency]"))?;
    if let Some(chi) = curve.reduced_chi_squared.filter(|chi| *chi > POOR_CURVE) {
        warnings.push(format!(
            "the efficiency curve misses its points by {:.1} times their uncertainty; \
             the scatter is in the results",
            chi.sqrt()
        ));
    }

    let mut monitors = Vec::new();
    for monitor in &input.monitors {
        let report = measure(
            &catalogue,
            input,
            monitor,
            &scale,
            &curve,
            &load,
            &mut warnings,
        )
        .map_err(|e| e.within(&monitor.name))?;
        monitors.push(report);
    }
    let probes = monitors
        .iter()
        .map(|m| {
            Ok(Probe {
                target: catalogue.target(&m.target)?,
                rate: m.rate.clone(),
                thermal_shielding: m.thermal_shielding.clone(),
                resonance_shielding: m.resonance_shielding.clone(),
            })
        })
        .collect::<Result<Vec<Probe>>>()?;
    let mut solutions = match input.flux.alpha {
        Some(alpha) => vec![flux::solve(&probes, &alpha.from_source("alpha"))?],
        None => flux::solve_with_alpha(&probes)?,
    }
    .into_iter()
    .map(FluxReport::from);
    let flux = solutions.next().expect("a solver returns a solution");

    Ok(Evaluation {
        name: input.name.clone(),
        flux,
        alternatives: solutions.collect(),
        monitors,
        efficiency: EfficiencyReport {
            degree: curve.degree(),
            reduced_chi_squared: curve.reduced_chi_squared,
            curve: curve.sampled()?,
            points: curve.points,
        },
        warnings,
    })
}

fn calibrate(
    catalogue: &Catalogue,
    calibration: &Calibration,
    scale: &EnergyScale,
    load: &impl Fn(&str) -> Result<String>,
) -> Result<Curve> {
    let source = &calibration.source;
    let decay = catalogue.decay(&source.nuclide)?;
    let started = Moment::new(&calibration.started)?;
    let age = started.since(Moment::new(&source.date)?)?;
    let certified = source
        .activity_bq
        .from_source(format!("{} certificate", source.nuclide));
    let activity = activity::decayed(&certified, &decay.half_life, age);

    let strong: Vec<f64> = decay
        .lines
        .iter()
        .filter(|line| line.intensity.value >= CALIBRATION_INTENSITY)
        .map(|line| line.energy_kev)
        .collect();
    let readings = read(
        calibration.count(),
        scale,
        decay,
        &strong,
        "calibration",
        load,
    )?;
    let points: Vec<Point> = readings
        .into_iter()
        .map(|reading| Point {
            energy_kev: reading.energy_kev,
            peak: reading.peak,
            counts_per_decay: reading.rate,
        })
        .collect();
    efficiency::fit(&points, activity, calibration.degree)
}

fn measure(
    catalogue: &Catalogue,
    input: &Irradiation,
    monitor: &Monitor,
    scale: &EnergyScale,
    curve: &Curve,
    load: &impl Fn(&str) -> Result<String>,
    warnings: &mut Vec<String>,
) -> Result<MonitorReport> {
    let target = catalogue.target(&monitor.target)?;
    let decay = &target.decay;
    let sample = Sample::new(catalogue, monitor, target, input.flux.neutron_temperature_k)?;
    if monitor.shape.is_none() && monitor.shielding.is_none() {
        warnings.push(format!(
            "{}: no `shape`, so self-shielding is left out",
            monitor.name
        ));
    }

    let cooling = Moment::new(&monitor.started)?.since(Moment::new(&input.irradiation.end)?)?;
    if cooling < 0.0 {
        return Err(Error::new("counting began before the irradiation ended"));
    }
    let readings = read(
        monitor.count(),
        scale,
        decay,
        &target.lines_kev,
        &monitor.name,
        load,
    )?;
    let (activities, mean) = activity::combine(&readings, curve)?;
    for (reading, activity) in readings.iter().zip(&activities) {
        let away = Uncertain::linear(0.0, [(1.0, activity), (-1.0, &mean)]);
        if away.value.abs() > DISCREPANT * away.sigma() && readings.len() > 1 {
            warnings.push(format!(
                "{}: the {:.1} keV line gives {:.1} % {} activity than the mean of its lines",
                monitor.name,
                reading.energy_kev,
                100.0 * away.value.abs() / mean.value,
                if away.value > 0.0 { "more" } else { "less" }
            ));
        }
    }

    let activity = activity::decayed(&mean, &decay.half_life, -cooling);
    let rate = activity::reaction_rate(
        &activity,
        &sample.atoms,
        &decay.half_life,
        input.irradiation.seconds,
    );
    let lines = readings
        .into_iter()
        .zip(activities)
        .map(|(reading, activity)| {
            Ok(LineReport {
                energy_kev: reading.energy_kev,
                peak: reading.peak,
                efficiency: curve.at(reading.energy_kev)?,
                activity,
            })
        })
        .collect::<Result<Vec<LineReport>>>()?;
    Ok(MonitorReport {
        name: monitor.name.clone(),
        target: target.name.clone(),
        lines,
        activity,
        atoms: sample.atoms,
        thermal_shielding: sample.thermal_shielding,
        resonance_shielding: sample.resonance_shielding,
        rate,
    })
}

/// Loads a spectrum and reads the lines the input names, or else `usual`.
fn read(
    count: Count,
    scale: &EnergyScale,
    decay: &Decay,
    usual: &[f64],
    label: &str,
    load: &impl Fn(&str) -> Result<String>,
) -> Result<Vec<Reading>> {
    let spectrum = load(count.spectrum)
        .and_then(|text| Spectrum::from_tka(&text))
        .and_then(|file| {
            let live = count.live.unwrap_or(file.live);
            let real = count.real.unwrap_or(file.real);
            file.with_times(live, real)
        })
        .map_err(|e| e.within(count.spectrum))?;
    let usual: Vec<LineChoice> = usual.iter().copied().map(LineChoice::Energy).collect();
    let choices = count.lines.unwrap_or(&usual);
    activity::read(&spectrum, scale, decay, choices, label)
}

impl From<Flux> for FluxReport {
    fn from(flux: Flux) -> Self {
        Self {
            ratio: propagate([&flux.thermal, &flux.epithermal], |[t, e]| t / e),
            correlation: flux.thermal.correlation(&flux.epithermal),
            thermal_budget: flux.thermal.budget(),
            epithermal_budget: flux.epithermal.budget(),
            thermal: flux.thermal,
            epithermal: flux.epithermal,
            alpha: flux.alpha,
            residuals: flux.residuals,
        }
    }
}
