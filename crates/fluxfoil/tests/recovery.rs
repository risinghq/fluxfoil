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
