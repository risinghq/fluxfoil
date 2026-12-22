//! Activities from peak areas, and reaction rates from activities.

use std::f64::consts::LN_2;

use crate::catalogue::{Decay, Line};
use crate::efficiency::Curve;
use crate::error::{Error, Result};
use crate::file::Area;
use crate::irradiation::LineChoice;
use crate::peak::{self, Peak, Region, Sides};
use crate::spectrum::{EnergyScale, Spectrum, Times};
use crate::uncertain::{Uncertain, propagate};

/// A peak and the lines of the nuclide that it sums.
#[derive(Debug)]
pub struct Reading {
    pub energy_kev: f64,
    pub peak: Peak,
    /// The activity when counting began, times the efficiency.
    pub rate: Uncertain,
    /// Share of the counts that coincidence summing leaves in the peak.
    pub kept: Uncertain,
}

/// Where the peaks of a count come from.
pub enum Peaks {
    /// A spectrum, with the channels beside a peak that give its continuum.
    Spectrum(Spectrum, EnergyScale, Sides),
    /// Areas that another program found.
    Areas(Vec<Area>),
}

/// The lines to read from a count.
#[derive(Clone, Copy)]
pub enum Lines<'a> {
    /// The input names them, so each must be there.
    Named(&'a [LineChoice]),
    /// The strong lines of the nuclide. A table of areas may lack some.
    Usual(&'a [f64]),
}

/// Reads the chosen lines of a nuclide. A line that a peak before it already
/// holds is not read twice.
pub fn read(
    peaks: &Peaks,
    times: Times,
    decay: &Decay,
    lines: Lines,
    label: &str,
) -> Result<Vec<Reading>> {
    let choices: Vec<LineChoice> = match lines {
        Lines::Named(choices) => choices.to_vec(),
        Lines::Usual(energies) => energies.iter().copied().map(LineChoice::Energy).collect(),
    };
    let mut readings = Vec::new();
    let mut missing = None;
    let mut used = vec![false; decay.lines.len()];
    for choice in choices {
        let main = decay.line(choice.energy_kev())?;
        if used[main] {
            continue;
        }
        let energy_kev = decay.lines[main].energy_kev;
        let place = |e: Error| e.within(format_args!("{energy_kev:.1} keV"));
        let found = match peaks {
            Peaks::Spectrum(spectrum, scale, sides) => {
                let sides = choice.continuum().unwrap_or(*sides);
                sum(spectrum, scale, sides, choice.region(), &decay.lines, main)
            }
            Peaks::Areas(areas) => look_up(areas, choice, &decay.lines, main),
        };
        let (peak, held) = match (found.map_err(place), peaks, lines) {
            (Ok(found), _, _) => found,
            (Err(error), Peaks::Areas(_), Lines::Usual(_)) => {
                missing.get_or_insert(error);
                continue;
            }
            (Err(error), _, _) => return Err(error),
        };
        for &line in &held {
            used[line] = true;
        }
        let photons =
            Uncertain::linear(0.0, held.iter().map(|i| (1.0, &decay.lines[*i].intensity)));
        // The intensities are known far better than the shares, so they only
        // weigh them here.
        let kept = Uncertain::linear(
            0.0,
            held.iter().map(|i| {
                let line = &decay.lines[*i];
                (line.intensity.value / photons.value, &line.kept)
            }),
        );
        let intensity = propagate([&photons, &kept], |[photons, kept]| photons * kept);
        let net = Uncertain::new(
            peak.net,
            peak.net_sigma,
            format!("{label} {energy_kev:.1} keV counts"),
        );
        let net = match choice.correction() {
            None => net,
            Some(correction) => {
                let source = format!("{label} {energy_kev:.1} keV correction");
                propagate([&net, &correction.from_source(source)], |[net, c]| net * c)
            }
        };
        readings.push(Reading {
            energy_kev,
            rate: at_start(&net, &intensity, times, &decay.half_life),
            kept,
            peak,
        });
    }
    match missing {
        Some(error) if readings.is_empty() => Err(error),
        _ => Ok(readings),
    }
}

/// Sums the peak of line `main`, with the indices of the lines it holds.
fn sum(
    spectrum: &Spectrum,
    scale: &EnergyScale,
    sides: Sides,
    region: Option<Region>,
    lines: &[Line],
    main: usize,
) -> Result<(Peak, Vec<usize>)> {
    if let Some(region) = region {
        let channels = region.first as f64 - 0.5..=region.last as f64 + 0.5;
        let held = (0..lines.len())
            .filter(|&i| i == main || channels.contains(&scale.channel(lines[i].energy_kev)))
            .collect();
        return Ok((peak::measure(spectrum, region, sides)?, held));
    }
    let (order, energies) = main_first(lines, main);
    let (peak, held) = peak::find(spectrum, scale, &energies, sides)?;
    Ok((peak, held.into_iter().map(|h| order[h]).collect()))
}

/// Takes the area of line `main` from a table, with the lines it holds.
fn look_up(
    areas: &[Area],
    choice: LineChoice,
    lines: &[Line],
    main: usize,
) -> Result<(Peak, Vec<usize>)> {
    if choice.region().is_some() || choice.continuum().is_some() {
        return Err(Error::new(
            "the file has peak areas and no channels, so `region` and `continuum` have no use",
        ));
    }
    let (order, energies) = main_first(lines, main);
    let (peak, held) = peak::pick(areas, &energies)?;
    Ok((peak, held.into_iter().map(|h| order[h]).collect()))
}

/// The indices of the lines and their energies, with `main` in front.
fn main_first(lines: &[Line], main: usize) -> (Vec<usize>, Vec<f64>) {
    let mut order: Vec<usize> = (0..lines.len()).collect();
    order.swap(0, main);
    let energies = order.iter().map(|i| lines[*i].energy_kev).collect();
    (order, energies)
}

/// Corrects for the dead time and for the decay while counting.
fn at_start(
    net: &Uncertain,
    intensity: &Uncertain,
    Times { live, real }: Times,
    half_life: &Uncertain,
) -> Uncertain {
    propagate(
        [net, intensity, half_life],
        |[net, intensity, half_life]| {
            let decayed = LN_2 / half_life * real;
            net / (intensity * live) * decayed / -(-decayed).exp_m1()
        },
    )
}

/// The activity from each reading and their weighted mean.
///
/// The weights leave out the correlation between the lines, because weights
/// that use it can put the mean outside the values. The uncertainty of the
/// mean does count it.
pub fn combine(readings: &[Reading], efficiency: &Curve) -> Result<(Vec<Uncertain>, Uncertain)> {
    let activities = readings
        .iter()
        .map(|reading| {
            let efficiency = efficiency.at(reading.energy_kev)?;
            Ok(propagate([&reading.rate, &efficiency], |[rate, e]| {
                rate / e
            }))
        })
        .collect::<Result<Vec<Uncertain>>>()?;
    let weights: Vec<f64> = activities.iter().map(|a| a.variance().recip()).collect();
    let total: f64 = weights.iter().sum();
    let mean = Uncertain::linear(0.0, weights.iter().map(|w| w / total).zip(&activities));
    Ok((activities, mean))
}

/// An activity after `seconds`, or before when they are negative.
pub fn decayed(activity: &Uncertain, half_life: &Uncertain, seconds: f64) -> Uncertain {
    propagate([activity, half_life], |[activity, half_life]| {
        activity * (-LN_2 / half_life * seconds).exp()
    })
}

/// Reactions per atom and second that leave `activity` after `seconds` of
/// constant irradiation.
pub fn reaction_rate(
    activity: &Uncertain,
    atoms: &Uncertain,
    half_life: &Uncertain,
    seconds: f64,
) -> Uncertain {
    propagate(
        [activity, atoms, half_life],
        |[activity, atoms, half_life]| activity / (atoms * -(-LN_2 / half_life * seconds).exp_m1()),
    )
}
