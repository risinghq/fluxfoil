//! Computes the spectra that a known flux would give an input file.

use std::collections::HashMap;
use std::f64::consts::{LN_2, PI};

use fluxfoil::catalogue::{Capture, Catalogue, Decay, Reaction};
use fluxfoil::irradiation::Monitor;
use fluxfoil::{Error, Irradiation, Result};
use toml::value::Datetime;

pub const THERMAL: f64 = 5.0e11;
pub const EPITHERMAL: f64 = 1.0e10;
pub const ALPHA: f64 = 0.08;
/// Of fission neutrons.
pub const FAST: f64 = 2.0e11;

const LIVE: f64 = 20_000.0;
const REAL: f64 = 20_400.0;
const AVOGADRO: f64 = 6.022_140_76e23;

/// The text of each spectrum by name. `noise` changes the counts of a channel.
pub fn simulate(
    input: &Irradiation,
    mut noise: impl FnMut(f64) -> f64,
) -> Result<HashMap<String, String>> {
    let catalogue = Catalogue::with(input)?;
    let mut files = HashMap::new();
    let calibration = &input.detector.efficiency;
    let source = &calibration.source;
    let age = began(calibration.started.as_ref())? - seconds(&source.date);
    let decay = catalogue.decay(&source.nuclide)?;
    let activity = source.activity_bq.value() * remaining(decay, age);
    let text = spectrum(decay, activity, &mut noise);
    files.insert(calibration.spectrum.clone(), text);

    for monitor in &input.monitors {
        let target = catalogue.target(&monitor.target)?;
        let element = catalogue.element(&target.element)?;
        let fraction = match &monitor.composition {
            Some(composition) => composition
                .get(&target.element)
                .ok_or_else(|| Error::new("the monitor lacks its target"))?
                .value(),
            None => 1.0,
        };
        let atoms = monitor.mass_mg.value() * 1e-3 * fraction * AVOGADRO * target.abundance.value
            / element.weight.value();
        let cooling = began(monitor.started.as_ref())? - seconds(&input.irradiation.end);
        let rate = match &target.reaction {
            Reaction::Capture(capture) => capture_rate(capture, monitor),
            Reaction::Threshold(threshold) => 1e-24 * threshold.average.value * FAST,
        };
        let activity = rate
            * atoms
            * (1.0 - remaining(&target.decay, input.irradiation.seconds))
            * remaining(&target.decay, cooling);
        let text = spectrum(&target.decay, activity, &mut noise);
        files.insert(monitor.spectrum.clone(), text);
    }
    Ok(files)
}

fn began(started: Option<&Datetime>) -> Result<f64> {
    let started = started.ok_or_else(|| Error::new("a count has no `started`"))?;
    Ok(seconds(started))
}

/// The rate per atom that the model of docs/theory.md predicts, written out on
/// its own and without self-shielding.
fn capture_rate(capture: &Capture, monitor: &Monitor) -> f64 {
    let (s0, i0) = (capture.thermal.value, capture.integral.value);
    let tail = 0.429 * s0;
    let resonances = (i0 - tail) / capture.effective_energy_ev.value.powf(ALPHA)
        + tail / ((2.0 * ALPHA + 1.0) * 0.55_f64.powf(ALPHA));
    let epithermal = 1e-24 * resonances * EPITHERMAL;
    match &monitor.cadmium {
        Some(passed) => passed.value() * epithermal,
        None => 1e-24 * capture.westcott * s0 * THERMAL + epithermal,
    }
}

fn efficiency(kev: f64) -> f64 {
    let x = (kev / 500.0).ln();
    (-5.4 - 0.75 * x - 0.08 * x * x).exp()
}

/// A TKA file of `activity` Bq of a nuclide on a sloping background, with
/// 2 channels per keV.
fn spectrum(decay: &Decay, activity: f64, noise: &mut impl FnMut(f64) -> f64) -> String {
    let decayed = LN_2 / decay.half_life.value * REAL;
    let decays = activity * LIVE * -(-decayed).exp_m1() / decayed;
    let mut lines = vec![LIVE.to_string(), REAL.to_string()];
    // The two times take the place of channels 1 and 2.
    for channel in 3..=4096 {
        let channel = f64::from(channel);
        let mut count = 400.0 - 0.05 * channel;
        for line in &decay.lines {
            let area = decays * line.intensity.value * efficiency(line.energy_kev);
            let width = 1.0 + 0.0004 * line.energy_kev;
            let away = (channel - 2.0 * line.energy_kev) / width;
            count += area * (-away * away / 2.0).exp() / (width * (2.0 * PI).sqrt());
        }
        lines.push(format!("{:.0}", noise(count)));
    }
    lines.join("\n") + "\n"
}

/// The share of a nuclide left after some seconds.
fn remaining(decay: &Decay, seconds: f64) -> f64 {
    (-LN_2 * seconds / decay.half_life.value).exp()
}

/// Seconds from a fixed day to a date without an offset.
fn seconds(at: &Datetime) -> f64 {
    let date = at.date.expect("the input has dates");
    let (year, month) = match date.month {
        1 | 2 => (i32::from(date.year) - 1, i32::from(date.month) + 9),
        month => (i32::from(date.year), i32::from(month) - 3),
    };
    let days = 365 * year + year / 4 - year / 100
        + year / 400
        + (153 * month + 2) / 5
        + i32::from(date.day);
    let clock = at.time.map_or(0.0, |time| {
        f64::from(time.hour) * 3600.0 + f64::from(time.minute) * 60.0
    });
    f64::from(days) * 86_400.0 + clock
}
