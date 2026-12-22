//! Activities from peak areas, and reaction rates from activities.

use std::f64::consts::LN_2;

use crate::catalogue::{Decay, Line};
use crate::efficiency::Curve;
use crate::error::{Error, Result};
use crate::irradiation::LineChoice;
use crate::peak::{self, Peak, Region};
use crate::spectrum::{EnergyScale, Spectrum};
use crate::uncertain::{Uncertain, propagate};

/// A peak and the lines of the nuclide that it sums.
#[derive(Debug)]
pub struct Reading {
    pub energy_kev: f64,
    pub peak: Peak,
    /// The activity when counting began, times the efficiency.
    pub rate: Uncertain,
}

/// Reads the chosen lines of a nuclide. A line that a peak before it already
/// holds is not read twice.
pub fn read(
    spectrum: &Spectrum,
    scale: &EnergyScale,
    decay: &Decay,
    choices: &[LineChoice],
    label: &str,
) -> Result<Vec<Reading>> {
    let mut readings = Vec::new();
    let mut used = vec![false; decay.lines.len()];
    for choice in choices {
        let main = decay.line(choice.energy_kev())?;
        if used[main] {
            continue;
        }
        let energy_kev = decay.lines[main].energy_kev;
        let place = |e: Error| e.within(format_args!("{energy_kev:.1} keV"));
        let (peak, held) = match choice.region() {
            None => {
                let mut order: Vec<usize> = (0..decay.lines.len()).collect();
                order.swap(0, main);
                let energies: Vec<f64> = order.iter().map(|i| decay.lines[*i].energy_kev).collect();
                let (peak, held) = peak::find(spectrum, scale, &energies).map_err(place)?;
                (peak, held.into_iter().map(|h| order[h]).collect())
            }
            Some(region) => (
                peak::measure(spectrum, region).map_err(place)?,
                inside(region, scale, &decay.lines, main),
            ),
        };
        for &line in &held {
            used[line] = true;
        }
        let intensity =
            Uncertain::linear(0.0, held.iter().map(|i| (1.0, &decay.lines[*i].intensity)));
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
            rate: at_start(&net, &intensity, spectrum, &decay.half_life),
            peak,
        });
    }
    Ok(readings)
}

fn inside(region: Region, scale: &EnergyScale, lines: &[Line], main: usize) -> Vec<usize> {
    let channels = region.first as f64 - 0.5..=region.last as f64 + 0.5;
    (0..lines.len())
        .filter(|&i| i == main || channels.contains(&scale.channel(lines[i].energy_kev)))
        .collect()
}

/// Corrects for the dead time and for the decay while counting.
fn at_start(
    net: &Uncertain,
    intensity: &Uncertain,
    spectrum: &Spectrum,
    half_life: &Uncertain,
) -> Uncertain {
    let Spectrum { live, real, .. } = *spectrum;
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
