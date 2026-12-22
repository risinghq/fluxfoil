//! Evaluates spectra computed from a known flux and expects that flux back.

#[path = "../examples/synthetic/simulate.rs"]
mod simulate;

use std::collections::HashMap;
use std::path::Path;

use fluxfoil::peak::Peak;
use fluxfoil::{Error, Evaluation, Irradiation, evaluate};
use simulate::{ALPHA, EPITHERMAL, FAST, THERMAL, efficiency, simulate};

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
    evaluate(&input, |name| Ok(files[name].clone().into_bytes())).unwrap()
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
    let error = evaluate(&shaped, |name| Ok(files[name].clone().into_bytes())).unwrap_err();
    assert!(error.to_string().contains("resonances"), "{error}");
}

const COVERED_GOLD: &str = r#"
[[monitor]]
name = "covered gold"
target = "Au-197"
spectrum = "covered gold"
started = 2026-03-03T00:00:00
mass_mg = 0.001
cadmium = 0.95
"#;

const NICKEL: &str = r#"
[[monitor]]
name = "nickel"
target = "Ni-58(n,p)"
spectrum = "nickel"
started = 2026-03-11T00:00:00
mass_mg = 100.0
"#;

/// Expects the fast flux of the last monitor within `limit` standard
/// uncertainties.
fn assert_fast(evaluation: &Evaluation, limit: f64) {
    let nickel = evaluation.monitors.last().unwrap();
    let flux = &nickel.fast.as_ref().unwrap().flux;
    let off = (flux.value - FAST).abs();
    assert!(off <= limit * flux.sigma(), "{} for {FAST}", flux.value);
    assert_eq!(evaluation.flux.residuals.last(), Some(&None));
}

#[test]
fn a_covered_monitor_measures_the_epithermal_flux_alone() {
    let start = INPUT.find("[[monitor]]\nname = \"manganese\"").unwrap();
    let pair = format!(
        "{}{COVERED_GOLD}\n[flux]\nalpha = {ALPHA}\n",
        &INPUT[..start]
    );
    assert_recovers(&noise_free(&pair), SUMMATION);
}

#[test]
fn a_threshold_monitor_gives_the_fast_flux_and_leaves_the_others_alone() {
    let evaluation = noise_free(&format!("{INPUT}{NICKEL}"));
    assert_recovers(&evaluation, SUMMATION);
    assert_fast(&evaluation, SUMMATION);
    assert_eq!(
        evaluation.flux.thermal.value,
        noise_free(INPUT).flux.thermal.value
    );

    let covered = format!("{INPUT}{NICKEL}cadmium = 1.0\n");
    let covered = Irradiation::parse(&covered).unwrap();
    let files = simulate(&covered, |count| count).unwrap();
    let error = evaluate(&covered, |name| Ok(files[name].clone().into_bytes())).unwrap_err();
    assert!(error.to_string().contains("cadmium"), "{error}");
}

/// A detector close enough to its source to lose counts to summing.
const CRYSTAL: &str = r#"
[detector.crystal]
diameter_mm = 60
length_mm = 60
distance_mm = 60
"#;

#[test]
fn a_crystal_undoes_coincidence_summing() {
    let input = Irradiation::parse(&format!("{INPUT}{CRYSTAL}")).unwrap();
    let files = simulate(&input, |count| count).unwrap();
    let load = |name: &str| Ok(files[name].clone().into_bytes());
    let corrected = evaluate(&input, load).unwrap();
    assert_recovers(&corrected, SUMMATION);
    let ignored = evaluate(&Irradiation::parse(INPUT).unwrap(), load).unwrap();

    let worst = |evaluation: &Evaluation| {
        let points = evaluation.efficiency.points.iter();
        let off = points.map(|p| (p.efficiency / efficiency(p.energy_kev) - 1.0).abs());
        off.fold(0.0, f64::max)
    };
    assert!(worst(&corrected) < 0.01, "{}", worst(&corrected));
    assert!(worst(&ignored) > 0.05, "{}", worst(&ignored));
}

/// Nickel under a name the catalogue lacks.
const OWN_THRESHOLD: &str = r#"
[target.own-nickel]
element = "Ni"
abundance = 0.680769
product = "Co-58"
half_life_s = 6122304
lines = [{ energy_kev = 810.76, percent = 99.45 }]
average_mb = [108.0, 1.5]
"#;

#[test]
fn a_threshold_reaction_of_the_input_gives_the_fast_flux() {
    let nickel = NICKEL.replace("Ni-58(n,p)", "own-nickel");
    let input = format!("{INPUT}{nickel}{OWN_THRESHOLD}");
    let evaluation = noise_free(&input);
    assert_fast(&evaluation, SUMMATION);
    assert!(evaluation.fast.is_none());

    // With the cross section by energy it takes part in the fast spectrum.
    let evaluation = noise_free(&format!(
        "{input}cross_section_mb = [[1, 0], [6, 600], [20, 100]]"
    ));
    let fast = evaluation.fast.unwrap();
    for group in &fast.groups {
        assert!((group.flux.value / group.fission - 1.0).abs() < 1e-9);
    }

    let mixed = Irradiation::parse(&format!("{input}thermal = 1.0")).unwrap_err();
    assert!(mixed.to_string().contains("one kind"), "{mixed}");
}

#[test]
fn areas_of_another_program_give_the_result_of_the_spectra() {
    let input = Irradiation::parse(INPUT).unwrap();
    let files = simulate(&input, |count| count).unwrap();
    let from_spectra = evaluate(&input, |name| Ok(files[name].clone().into_bytes())).unwrap();

    let table = |lines: Vec<(f64, &Peak)>| {
        let rows: Vec<String> = lines
            .iter()
            .map(|(energy, peak)| format!("{energy}\t{}\t{}", peak.net, peak.net_sigma))
            .collect();
        format!(
            "Live time\t20000\nReal time\t20400\nEnergy\tNet area\tUncertainty\n{}\n",
            rows.join("\n")
        )
    };
    // Lines of the source that no other line touches.
    let alone = |energy: f64| {
        let lines = [121.8, 244.7, 344.3, 778.9, 1408.0];
        lines.iter().any(|line| (line - energy).abs() < 0.1)
    };
    let calibration = from_spectra.efficiency.points.iter();
    let calibration = calibration
        .filter(|p| alone(p.energy_kev))
        .map(|p| (p.energy_kev, &p.peak));
    let mut tables = HashMap::from([("source", table(calibration.collect()))]);
    for monitor in &from_spectra.monitors {
        let lines = monitor.lines.iter().map(|l| (l.energy_kev, &l.peak));
        tables.insert(&monitor.name, table(lines.collect()));
    }
    let from_tables = evaluate(&input, |name| Ok(tables[name].clone().into_bytes())).unwrap();
    assert_recovers(&from_tables, SUMMATION);
    let ratio = from_tables.flux.thermal.value / from_spectra.flux.thermal.value;
    assert!((ratio - 1.0).abs() < 1e-3, "{ratio}");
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
    let shielding = after.shielding.as_ref().unwrap();
    assert_eq!(shielding.thermal.value, 0.9);
    assert_eq!(shielding.resonance.sigma(), 0.02);
    assert!(!corrected.warnings.iter().any(|w| w.starts_with("gold")));
}

#[test]
fn the_example_gives_its_flux_through_counting_noise() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/synthetic");
    let load = |name: &str| std::fs::read(folder.join(name)).map_err(|e| Error::new(e.to_string()));
    let text = String::from_utf8(load("irradiation.toml").unwrap()).unwrap();
    let evaluation = evaluate(&Irradiation::parse(&text).unwrap(), load).unwrap();
    assert_eq!(evaluation.warnings, Vec::<String>::new());
    assert_recovers(&evaluation, 2.0);
    assert_fast(&evaluation, 2.0);
}
