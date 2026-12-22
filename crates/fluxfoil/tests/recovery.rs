//! Evaluates spectra computed from a known flux and expects that flux back.

use std::collections::HashMap;
use std::f64::consts::{LN_2, PI};

use fluxfoil::{Error, Evaluation, Irradiation, catalogue, evaluate};

const THERMAL: f64 = 5.0e11;
const EPITHERMAL: f64 = 1.0e10;
const ALPHA: f64 = 0.08;
const IRRADIATION: f64 = 600.0;
const LIVE: f64 = 20_000.0;
const REAL: f64 = 20_400.0;
const SOURCE_BQ: f64 = 40_000.0;
const DAY: f64 = 86_400.0;

/// Name, milligrams and days between the irradiation and the count.
const MONITORS: [(&str, f64, f64); 4] = [
    ("Au-197", 0.001, 2.0),
    ("Mn-55", 0.1, 1.0),
    ("Sc-45", 0.5, 10.0),
    ("Mo-98", 20.0, 2.0),
];

fn efficiency(kev: f64) -> f64 {
    let x = (kev / 500.0).ln();
    (-5.4 - 0.75 * x - 0.08 * x * x).exp()
}

/// The rate the model of docs/theory.md predicts, written out on its own.
fn rate_per_atom(target: &catalogue::Target) -> f64 {
    let (s0, i0) = (target.thermal.value, target.integral.value);
    let tail = 0.429 * s0;
    let epithermal = (i0 - tail) / target.effective_energy_ev.value.powf(ALPHA)
        + tail / ((2.0 * ALPHA + 1.0) * 0.55_f64.powf(ALPHA));
    1e-24 * (target.westcott * s0 * THERMAL + epithermal * EPITHERMAL)
}

/// A TKA file of `activity` Bq of `nuclide` on a stepped, noise-free
/// background, with 2 channels per keV.
fn spectrum(nuclide: &str, activity: f64) -> String {
    let decay = catalogue::decay(nuclide).unwrap();
    let decayed = LN_2 / decay.half_life.value * REAL;
    let decays = activity * LIVE * -(-decayed).exp_m1() / decayed;
    let mut counts = vec![0.0_f64; 4096];
    for (i, count) in counts.iter_mut().enumerate() {
        let channel = (i + 1) as f64;
        *count = 400.0 - 0.05 * channel;
        for line in &decay.lines {
            let area = decays * line.intensity.value * efficiency(line.energy_kev);
            let width = 1.0 + 0.0004 * line.energy_kev;
            let away = (channel - 2.0 * line.energy_kev) / width;
            *count += area * (-away * away / 2.0).exp() / (width * (2.0 * PI).sqrt());
        }
    }
    let channels: Vec<String> = counts[2..].iter().map(|c| format!("{c:.0}")).collect();
    format!("{LIVE}\n{REAL}\n{}\n", channels.join("\n"))
}

fn evaluated(alpha: &str) -> Evaluation {
    let mut files = HashMap::from([("source".to_owned(), spectrum("Eu-152", SOURCE_BQ))]);
    let mut input = format!(
        r#"
        name = "synthetic"
        [irradiation]
        end = 2026-03-01T00:00:00
        seconds = {IRRADIATION}
        [flux]
        {alpha}
        [detector]
        energy_points = [[100, 200], [2000, 4000]]
        [detector.efficiency]
        spectrum = "source"
        started = 2026-01-01T00:00:00
        source = {{ nuclide = "Eu-152", activity_bq = [{SOURCE_BQ}, 400], date = 2026-01-01 }}
        "#
    );
    for (name, milligrams, days) in MONITORS {
        let target = catalogue::target(name).unwrap();
        let element = catalogue::element(&target.element).unwrap();
        let constant = LN_2 / catalogue::decay(&target.product).unwrap().half_life.value;
        let atoms =
            milligrams * 1e-3 * 6.02214076e23 * target.abundance.value / element.weight.value();
        let activity = rate_per_atom(target)
            * atoms
            * -(-constant * IRRADIATION).exp_m1()
            * (-constant * days * DAY).exp();
        files.insert(name.to_owned(), spectrum(&target.product, activity));
        input += &format!(
            r#"
            [[monitor]]
            name = "{name}"
            target = "{name}"
            spectrum = "{name}"
            started = 2026-03-{:02}T00:00:00
            mass_mg = {milligrams}
            "#,
            days + 1.0
        );
    }
    let load = |name: &str| {
        files
            .get(name)
            .cloned()
            .ok_or_else(|| Error::new("no file"))
    };
    evaluate(&Irradiation::parse(&input).unwrap(), load).unwrap()
}

fn assert_recovers(evaluation: &Evaluation) {
    let flux = &evaluation.flux;
    for (name, found, truth) in [
        ("thermal", &flux.thermal, THERMAL),
        ("epithermal", &flux.epithermal, EPITHERMAL),
        ("alpha", &flux.alpha, ALPHA),
    ] {
        let off = (found.value - truth).abs();
        // The spectra have no noise, so what is left is the peak summation.
        assert!(
            off <= 0.2 * found.sigma() + 1e-12,
            "{name}: {} ± {} for {truth}",
            found.value,
            found.sigma()
        );
    }
}

#[test]
fn the_flux_behind_the_spectra_comes_back() {
    assert_recovers(&evaluated(&format!("alpha = {ALPHA}")));
}

#[test]
fn a_fit_finds_alpha_too() {
    assert_recovers(&evaluated(""));
}
