//! Evaluates spectra computed from a known flux and expects that flux back.

#[path = "../examples/synthetic/simulate.rs"]
mod simulate;

use std::path::Path;

use fluxfoil::{Error, Evaluation, Irradiation, evaluate};
use simulate::{ALPHA, EPITHERMAL, THERMAL, simulate};

/// Bare monitors, so that no self-shielding is involved.
const INPUT: &str = r#"
name = "noise-free"
[irradiation]
end = 2026-03-01T00:00:00
seconds = 600
[detector]
energy_points = [[100, 200], [2000, 4000]]
[detector.efficiency]
spectrum = "source"
started = 2026-01-01T00:00:00
source = { nuclide = "Eu-152", activity_bq = [40000, 400], date = 2026-01-01 }
[[monitor]]
name = "gold"
target = "Au-197"
spectrum = "gold"
started = 2026-03-03T00:00:00
mass_mg = 0.001
[[monitor]]
name = "manganese"
target = "Mn-55"
spectrum = "manganese"
started = 2026-03-02T00:00:00
mass_mg = 0.1
[[monitor]]
name = "scandium"
target = "Sc-45"
spectrum = "scandium"
started = 2026-03-11T00:00:00
mass_mg = 0.5
[[monitor]]
name = "molybdenum"
target = "Mo-98"
spectrum = "molybdenum"
started = 2026-03-03T00:00:00
mass_mg = 20.0
"#;

fn noise_free(text: &str) -> Evaluation {
    let input = Irradiation::parse(text).unwrap();
    let files = simulate(&input, |count| count).unwrap();
    evaluate(&input, |name| Ok(files[name].clone())).unwrap()
}

/// Expects the flux within `limit` standard uncertainties.
fn assert_recovers(evaluation: &Evaluation, limit: f64) {
    let flux = &evaluation.flux;
    for (name, found, truth) in [
        ("thermal", &flux.thermal, THERMAL),
        ("epithermal", &flux.epithermal, EPITHERMAL),
        ("alpha", &flux.alpha, ALPHA),
    ] {
        let off = (found.value - truth).abs();
        assert!(
            off <= limit * found.sigma() + 1e-12,
            "{name}: {} ± {} for {truth}",
            found.value,
            found.sigma()
        );
    }
}

// Spectra without noise leave only the error of the peak summation.
const SUMMATION: f64 = 0.2;

#[test]
fn the_flux_behind_the_spectra_comes_back() {
    let fixed = format!("{INPUT}\n[flux]\nalpha = {ALPHA}\n");
    assert_recovers(&noise_free(&fixed), SUMMATION);
}

#[test]
fn a_fit_finds_alpha_too() {
    assert_recovers(&noise_free(INPUT), SUMMATION);
}

#[test]
fn a_nuclide_of_the_input_stands_for_one_of_the_catalogue() {
    // Molybdenum under names the catalogue lacks, with its round data.
    let own = r#"
[element.Xx]
weight = 95.95
density = 10.22
absorption = 2.48
[target.Xx-98]
element = "Xx"
abundance = 0.243
product = "Xx-99"
half_life_s = 237500
lines = [{ energy_kev = 739.5, percent = [12.1, 0.2] }]
thermal = [0.13, 0.006]
integral = [6.7, 0.3]
effective_energy_ev = [241, 17]
"#;
    let input = INPUT.replace(r#"target = "Mo-98""#, r#"target = "Xx-98""#) + own;
    assert_recovers(&noise_free(&input), SUMMATION);

    let shaped = input.replace(
        "mass_mg = 20.0",
        "mass_mg = 20.0\nshape = \"wire\"\ndiameter_mm = 1",
    );
    let shaped = Irradiation::parse(&shaped).unwrap();
    let files = simulate(&shaped, |count| count).unwrap();
    let error = evaluate(&shaped, |name| Ok(files[name].clone())).unwrap_err();
    assert!(error.to_string().contains("resonances"), "{error}");
}

#[test]
fn known_corrections_reach_the_rate_with_their_uncertainty() {
    let plain = noise_free(INPUT);
    let corrected = noise_free(&INPUT.replace(
        "mass_mg = 0.001",
        "mass_mg = 0.001\nlines = [{ kev = 411.8, correction = [1.10, 0.05] }]\n\
         shielding = { thermal = [0.9, 0.01], resonance = [0.5, 0.02] }",
    ));
    let [before, after] = [&plain, &corrected].map(|e| &e.monitors[0]);
    assert!((after.rate.value / before.rate.value - 1.10).abs() < 1e-9);
    let added = (after.rate.sigma() / after.rate.value).powi(2)
        - (before.rate.sigma() / before.rate.value).powi(2);
    assert!((added.sqrt() - 0.05 / 1.10).abs() < 1e-6);
    assert_eq!(after.thermal_shielding.value, 0.9);
    assert_eq!(after.resonance_shielding.sigma(), 0.02);
    assert!(!corrected.warnings.iter().any(|w| w.starts_with("gold")));
}

#[test]
fn the_example_gives_its_flux_through_counting_noise() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/synthetic");
    let load = |name: &str| {
        std::fs::read_to_string(folder.join(name)).map_err(|e| Error::new(e.to_string()))
    };
    let input = Irradiation::parse(&load("irradiation.toml").unwrap()).unwrap();
    let evaluation = evaluate(&input, load).unwrap();
    assert_eq!(evaluation.warnings, Vec::<String>::new());
    assert_recovers(&evaluation, 2.0);
}
