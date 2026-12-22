//! From an input file and its counts to the flux.

use serde::Serialize;

use crate::activity::{self, Lines, Peaks, Reading};
use crate::catalogue::{Capture, Catalogue, Decay, Reaction, Threshold};
use crate::coincidence;
use crate::efficiency::{self, Curve, CurvePoint, FittedPoint, Point};
use crate::error::{Error, Result};
use crate::fast::{self, FastSpectrum};
use crate::file::{Content, CountFile};
use crate::flux::{self, Flux, Probe};
use crate::irradiation::{Calibration, Count, Detector, Irradiation, Monitor};
use crate::peak::Peak;
use crate::sample::{Sample, Shielding};
use crate::spectrum::{EnergyScale, Times};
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
/// The same for the fast spectrum.
const POOR_SPECTRUM: f64 = 4.0;
/// Times the efficiency curve is fitted again with new coincidence losses.
const CURVE_PASSES: usize = 20;
/// Relative change of the curve that ends those passes.
const CURVE_SETTLED: f64 = 1e-6;
const BARN: f64 = 1e-24;

#[derive(Debug, Serialize)]
pub struct Evaluation {
    pub name: String,
    pub flux: FluxReport,
    /// Other solutions that describe the same rates when alpha is fitted.
    pub alternatives: Vec<FluxReport>,
    /// Of the threshold monitors whose cross section is known by energy.
    pub fast: Option<FastSpectrum>,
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
    /// One per monitor, in standard uncertainties. A threshold monitor has
    /// none, and no monitor has one when the solution passes through them all.
    pub residuals: Vec<Option<f64>>,
}

#[derive(Debug, Serialize)]
pub struct MonitorReport {
    pub name: String,
    pub target: String,
    pub lines: Vec<LineReport>,
    /// In Bq, when the irradiation ended.
    pub activity: Uncertain,
    pub atoms: Uncertain,
    /// Reactions per atom and second.
    pub rate: Uncertain,
    /// Of a capture monitor.
    pub shielding: Option<Shielding>,
    /// Of a capture monitor under cadmium.
    pub cadmium: Option<Uncertain>,
    /// Of a threshold monitor.
    pub fast: Option<FastFlux>,
}

/// The flux of fission neutrons that would give a threshold monitor its rate.
#[derive(Clone, Debug, Serialize)]
pub struct FastFlux {
    /// Per cm² and second.
    pub flux: Uncertain,
    /// Half of the reactions happen above this energy. Absent when the input
    /// does not say.
    pub median_mev: Option<f64>,
}

#[derive(Debug, Serialize)]
pub struct LineReport {
    pub energy_kev: f64,
    pub peak: Peak,
    pub efficiency: Uncertain,
    /// Share of the counts that coincidence summing leaves in the peak. Absent
    /// when it is not calculated.
    pub coincidence: Option<Uncertain>,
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

/// Evaluates `input`. `load` returns the content of a file by the name the
/// input gives it.
pub fn evaluate(input: &Irradiation, load: impl Fn(&str) -> Result<Vec<u8>>) -> Result<Evaluation> {
    let mut warnings = Vec::new();
    let catalogue = Catalogue::with(input)?;
    let curve = calibrate(&catalogue, &input.detector, &load)
        .map_err(|e| e.within("[detector.efficiency]"))?;
    if let Some(chi) = curve.reduced_chi_squared.filter(|chi| *chi > POOR_CURVE) {
        warnings.push(format!(
            "the efficiency curve misses its points by {:.1} times their uncertainty; \
             the scatter is in the results",
            chi.sqrt()
        ));
    }
    if let Some(crystal) = &input.detector.crystal {
        let sampled = curve.sampled()?;
        let impossible = |p: &&CurvePoint| p.efficiency.value > crystal.total(p.energy_kev);
        if let Some(point) = sampled.iter().find(impossible) {
            warnings.push(format!(
                "at {:.0} keV the peaks hold more counts than [detector.crystal] can detect in \
                 all; check its sizes and distance",
                point.energy_kev
            ));
        }
    }

    let mut monitors = Vec::new();
    for monitor in &input.monitors {
        let report = measure(&catalogue, input, monitor, &curve, &load, &mut warnings)
            .map_err(|e| e.within(&monitor.name))?;
        monitors.push(report);
    }
    let mut solutions = solve(&catalogue, input, &monitors)?.into_iter();
    let flux = solutions.next().expect("a solver returns a solution");
    let fast = fast_spectrum(&catalogue, &monitors)?;
    if let Some(chi) = fast.as_ref().and_then(|fast| fast.reduced_chi_squared)
        && chi > POOR_SPECTRUM
    {
        warnings.push(format!(
            "the threshold monitors disagree by {:.1} times what their uncertainties and a \
             plausible spectrum allow",
            chi.sqrt()
        ));
    }

    Ok(Evaluation {
        name: input.name.clone(),
        flux,
        alternatives: solutions.collect(),
        fast,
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

/// A count with everything its file and the input say about it.
struct Opened {
    started: Moment,
    times: Times,
    peaks: Peaks,
}

/// Opens the file of a count. What the input states comes before what the file
/// states.
fn open(
    count: Count,
    detector: &Detector,
    load: &impl Fn(&str) -> Result<Vec<u8>>,
) -> Result<Opened> {
    let place = |e: Error| e.within(count.spectrum);
    let file = load(count.spectrum)
        .and_then(|bytes| CountFile::read(&bytes))
        .map_err(place)?;
    let absent = |what: &str, key: &str| {
        place(Error::new(format!(
            "the file does not say {what}; give `{key}`"
        )))
    };
    let started = count
        .started
        .or(file.started.as_ref())
        .ok_or_else(|| absent("when counting began", "started"))?;
    let live = count
        .live
        .or(file.live)
        .ok_or_else(|| absent("its live time", "live"))?;
    let real = count
        .real
        .or(file.real)
        .ok_or_else(|| absent("its real time", "real"))?;
    let peaks = match file.content {
        Content::Areas(areas) => Peaks::Areas(areas),
        Content::Spectrum(spectrum) => {
            let scale = match &detector.energy_points {
                Some(points) => {
                    EnergyScale::fit(points).map_err(|e| e.within("[detector] energy_points"))?
                }
                None => file
                    .scale
                    .ok_or_else(|| absent("the energy of its channels", "energy_points"))?,
            };
            Peaks::Spectrum(spectrum, scale, detector.continuum_channels)
        }
    };
    Ok(Opened {
        started: Moment::new(started)?,
        times: Times::new(live, real).map_err(place)?,
        peaks,
    })
}

impl Opened {
    /// Reads the lines the input names, or else the `usual` ones.
    fn read(
        &self,
        count: Count,
        decay: &Decay,
        usual: &[f64],
        label: &str,
    ) -> Result<Vec<Reading>> {
        let lines = count.lines.map_or(Lines::Usual(usual), Lines::Named);
        activity::read(&self.peaks, self.times, decay, lines, label)
    }
}

fn calibrate(
    catalogue: &Catalogue,
    detector: &Detector,
    load: &impl Fn(&str) -> Result<Vec<u8>>,
) -> Result<Curve> {
    let calibration: &Calibration = &detector.efficiency;
    let source = &calibration.source;
    let decay = catalogue.decay(&source.nuclide)?;
    let opened = open(calibration.count(), detector, load)?;
    let age = opened.started.since(Moment::new(&source.date)?)?;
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
    let fit = |decay: &Decay| {
        let points: Vec<Point> = opened
            .read(calibration.count(), decay, &strong, "calibration")?
            .into_iter()
            .map(|reading| Point {
                energy_kev: reading.energy_kev,
                peak: reading.peak,
                counts_per_decay: reading.rate,
                coincidence: detector.crystal.as_ref().map(|_| reading.kept),
            })
            .collect();
        efficiency::fit(&points, activity.clone(), calibration.degree)
    };
    let mut curve = fit(decay)?;
    let Some(crystal) = &detector.crystal else {
        return Ok(curve);
    };
    // The losses depend on the curve that they correct.
    for _ in 0..CURVE_PASSES {
        let peak = |kev: f64| curve.nearest(kev);
        let next = fit(&coincidence::applied(
            catalogue,
            crystal,
            &source.nuclide,
            decay,
            peak,
        ))?;
        let change = |point: &FittedPoint| {
            (next.nearest(point.energy_kev) / curve.nearest(point.energy_kev) - 1.0).abs()
        };
        let settled = curve.points.iter().map(change).fold(0.0, f64::max) < CURVE_SETTLED;
        curve = next;
        if settled {
            return Ok(curve);
        }
    }
    Err(Error::new(
        "the coincidence losses of the source do not settle; check the distance in [detector.crystal]",
    ))
}

fn measure(
    catalogue: &Catalogue,
    input: &Irradiation,
    monitor: &Monitor,
    curve: &Curve,
    load: &impl Fn(&str) -> Result<Vec<u8>>,
    warnings: &mut Vec<String>,
) -> Result<MonitorReport> {
    let target = catalogue.target(&monitor.target)?;
    let decay = match &input.detector.crystal {
        None => &target.decay,
        Some(crystal) => {
            if catalogue.levels(&target.product).is_none() {
                warnings.push(format!(
                    "{}: the catalogue has no decay scheme of {}, so coincidence summing is left out",
                    monitor.name, target.product
                ));
            }
            let peak = |kev: f64| curve.nearest(kev);
            &coincidence::applied(catalogue, crystal, &target.product, &target.decay, peak)
        }
    };
    let sample = Sample::new(catalogue, monitor, target)?;
    let shielding = match &target.reaction {
        Reaction::Capture(capture) => {
            Some(sample.shielding(capture, input.flux.neutron_temperature_k)?)
        }
        Reaction::Threshold(_) => {
            refuse_slow_neutron_keys(monitor)?;
            None
        }
    };
    if shielding.is_some() && monitor.shape.is_none() && monitor.shielding.is_none() {
        warnings.push(format!(
            "{}: no `shape`, so self-shielding is left out",
            monitor.name
        ));
    }

    let opened = open(monitor.count(), &input.detector, load)?;
    let cooling = opened.started.since(Moment::new(&input.irradiation.end)?)?;
    if cooling < 0.0 {
        return Err(Error::new("counting began before the irradiation ended"));
    }
    let readings = opened.read(monitor.count(), decay, &target.lines_kev, &monitor.name)?;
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
    let atoms = sample.atoms();
    let rate = activity::reaction_rate(
        &activity,
        &atoms,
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
                coincidence: input.detector.crystal.as_ref().map(|_| reading.kept),
                activity,
            })
        })
        .collect::<Result<Vec<LineReport>>>()?;
    let fast = match &target.reaction {
        Reaction::Capture(_) => None,
        Reaction::Threshold(threshold) => Some(FastFlux::new(&rate, threshold)),
    };
    Ok(MonitorReport {
        name: monitor.name.clone(),
        target: target.name.clone(),
        lines,
        activity,
        atoms,
        rate,
        shielding,
        cadmium: monitor
            .cadmium
            .map(|factor| factor.from_source(format!("{} cadmium factor", monitor.name))),
        fast,
    })
}

/// Fast neutrons pass a cover and the monitor itself almost unchanged.
fn refuse_slow_neutron_keys(monitor: &Monitor) -> Result<()> {
    let given = [
        (monitor.cadmium.is_some(), "cadmium"),
        (monitor.shielding.is_some(), "shielding"),
        (monitor.shape.is_some(), "shape"),
    ];
    match given.iter().find(|(present, _)| *present) {
        None => Ok(()),
        Some((_, key)) => Err(Error::new(format!(
            "`{key}` has no use for {}, which only fast neutrons cause",
            monitor.target
        ))),
    }
}

impl FastFlux {
    fn new(rate: &Uncertain, threshold: &Threshold) -> Self {
        Self {
            flux: propagate([rate, &threshold.average], |[rate, average]| {
                rate / (BARN * average)
            }),
            median_mev: threshold.median_mev,
        }
    }
}

/// The spectrum that the threshold monitors agree on, if there are any.
fn fast_spectrum(
    catalogue: &Catalogue,
    monitors: &[MonitorReport],
) -> Result<Option<FastSpectrum>> {
    let mut readings = Vec::new();
    for monitor in monitors {
        let reaction = &catalogue.target(&monitor.target)?.reaction;
        if let (Reaction::Threshold(threshold), Some(fast)) = (reaction, &monitor.fast)
            && let Some(shares) = &threshold.shares
        {
            readings.push(fast::Reading {
                fission_flux: &fast.flux,
                shares,
            });
        }
    }
    (!readings.is_empty())
        .then(|| fast::adjust(&readings))
        .transpose()
}

/// The best solution for the capture monitors and those that fit as well.
fn solve(
    catalogue: &Catalogue,
    input: &Irradiation,
    monitors: &[MonitorReport],
) -> Result<Vec<FluxReport>> {
    let mut probes = Vec::new();
    let mut places = Vec::new();
    for (place, monitor) in monitors.iter().enumerate() {
        let reaction = &catalogue.target(&monitor.target)?.reaction;
        if let (Reaction::Capture(capture), Some(shielding)) = (reaction, &monitor.shielding) {
            probes.push(probe(monitor, capture, shielding));
            places.push(place);
        }
    }
    let solutions = match input.flux.alpha {
        Some(alpha) => vec![flux::solve(&probes, &alpha.from_source("alpha"))?],
        None => flux::solve_with_alpha(&probes)?,
    };
    let report = |flux: Flux| {
        let mut residuals = vec![None; monitors.len()];
        for (place, residual) in places.iter().zip(&flux.residuals) {
            residuals[*place] = Some(*residual);
        }
        FluxReport::new(flux, residuals)
    };
    Ok(solutions.into_iter().map(report).collect())
}

fn probe<'a>(monitor: &MonitorReport, capture: &'a Capture, shielding: &Shielding) -> Probe<'a> {
    Probe {
        capture,
        rate: monitor.rate.clone(),
        shielding: shielding.clone(),
        cadmium: monitor.cadmium.clone(),
    }
}

impl FluxReport {
    fn new(flux: Flux, residuals: Vec<Option<f64>>) -> Self {
        Self {
            ratio: propagate([&flux.thermal, &flux.epithermal], |[t, e]| t / e),
            correlation: flux.thermal.correlation(&flux.epithermal),
            thermal_budget: flux.thermal.budget(),
            epithermal_budget: flux.epithermal.budget(),
            thermal: flux.thermal,
            epithermal: flux.epithermal,
            alpha: flux.alpha,
            residuals,
        }
    }
}
