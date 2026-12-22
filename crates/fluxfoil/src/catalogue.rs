//! The nuclear data every result rests on. docs/catalogue.md has the sources.

use std::collections::BTreeMap;
use std::sync::LazyLock;

use serde::Deserialize;

use crate::error::{Error, Result};
use crate::uncertain::{Measured, Uncertain};

/// Spread between effective resonance energies computed from the evaluated
/// resonances and the measured ones in use for k0 standardisation.
const EFFECTIVE_ENERGY_SPREAD: f64 = 0.07;

static CATALOGUE: LazyLock<Catalogue> = LazyLock::new(Catalogue::read);

/// An element as monitor material. Cross sections in barn for 2200 m/s.
#[derive(Debug, Deserialize)]
pub struct Element {
    pub weight: Measured,
    pub density: f64,
    pub absorption: f64,
}

/// A nuclide that captures neutrons, with the data of its (n,γ) reaction.
#[derive(Debug)]
pub struct Target {
    pub name: String,
    pub element: String,
    pub abundance: Uncertain,
    pub product: String,
    /// Capture cross section at 2200 m/s, in barn.
    pub thermal: Uncertain,
    /// Resonance integral above 0.55 eV with its 1/v part, in barn.
    pub integral: Uncertain,
    pub westcott: f64,
    /// Energies of the lines to use when the input names none.
    pub lines_kev: Vec<f64>,
    pub effective_energy_ev: Uncertain,
    pub resonances: Vec<Resonance>,
}

#[derive(Clone, Debug)]
pub struct Resonance {
    /// Total cross section at the peak, without Doppler broadening.
    pub peak_barn: f64,
    /// Capture width over total width.
    pub gamma_share: f64,
    /// Contribution to the resonance integral, in relative units.
    pub weight: f64,
}

#[derive(Debug)]
pub struct Decay {
    pub half_life: Uncertain,
    pub lines: Vec<Line>,
}

#[derive(Clone, Debug)]
pub struct Line {
    pub energy_kev: f64,
    /// Photons per decay.
    pub intensity: Uncertain,
}

struct Catalogue {
    elements: BTreeMap<String, Element>,
    targets: BTreeMap<String, Target>,
    decays: BTreeMap<String, Decay>,
}

pub fn element(symbol: &str) -> Result<&'static Element> {
    look_up(&CATALOGUE.elements, symbol, "element")
}

pub fn target(name: &str) -> Result<&'static Target> {
    look_up(&CATALOGUE.targets, name, "target")
}

pub fn decay(nuclide: &str) -> Result<&'static Decay> {
    look_up(&CATALOGUE.decays, nuclide, "radionuclide")
}

pub fn targets() -> impl Iterator<Item = &'static Target> {
    CATALOGUE.targets.values()
}

fn look_up<T>(table: &'static BTreeMap<String, T>, key: &str, kind: &str) -> Result<&'static T> {
    table.get(key).ok_or_else(|| {
        let known: Vec<&str> = table.keys().map(String::as_str).collect();
        Error::new(format!(
            "no {kind} `{key}` in the catalogue, which has {}",
            known.join(", ")
        ))
    })
}

impl Decay {
    /// The index of the catalogue line closest to `energy_kev`, within 1 keV.
    pub fn line(&self, energy_kev: f64) -> Result<usize> {
        let away = |line: &usize| (self.lines[*line].energy_kev - energy_kev).abs();
        (0..self.lines.len())
            .min_by(|a, b| away(a).total_cmp(&away(b)))
            .filter(|line| away(line) <= 1.0)
            .ok_or_else(|| Error::new(format!("no line at {energy_kev} keV in the catalogue")))
    }
}

#[derive(Deserialize)]
struct TargetRow {
    element: String,
    abundance: Measured,
    product: String,
    thermal: Measured,
    integral: Measured,
    westcott: f64,
    lines_kev: Vec<f64>,
}

#[derive(Deserialize)]
struct ResonanceTable {
    mass_ratio: f64,
    effective_energy_ev: f64,
    resonances: Vec<ResonanceRow>,
}

#[derive(Deserialize)]
struct ResonanceRow {
    energy_ev: f64,
    spin_factor: f64,
    neutron_ev: f64,
    gamma_ev: f64,
}

#[derive(Deserialize)]
struct DecayRow {
    half_life_s: Measured,
    lines: Vec<LineRow>,
}

#[derive(Deserialize)]
struct LineRow {
    energy_kev: f64,
    percent: Measured,
}

impl Catalogue {
    fn read() -> Self {
        let targets: BTreeMap<String, TargetRow> = table(include_str!("../data/targets.toml"));
        let mut resonances: BTreeMap<String, ResonanceTable> =
            table(include_str!("../data/resonances.toml"));
        let decays: BTreeMap<String, DecayRow> = table(include_str!("../data/decay.toml"));
        Self {
            elements: table(include_str!("../data/elements.toml")),
            targets: targets
                .into_iter()
                .map(|(name, row)| {
                    let resonances = resonances.remove(&name).expect("every target has a table");
                    (name.clone(), row.with(name, resonances))
                })
                .collect(),
            decays: decays
                .into_iter()
                .map(|(name, row)| (name.clone(), row.named(&name)))
                .collect(),
        }
    }
}

fn table<T: for<'a> Deserialize<'a>>(text: &str) -> BTreeMap<String, T> {
    toml::from_str(text).expect("the embedded tables are valid")
}

impl TargetRow {
    fn with(self, name: String, table: ResonanceTable) -> Target {
        let energy = table.effective_energy_ev;
        Target {
            abundance: self.abundance.from_source(format!("{name} abundance")),
            thermal: self
                .thermal
                .from_source(format!("{name} thermal cross section")),
            integral: self
                .integral
                .from_source(format!("{name} resonance integral")),
            effective_energy_ev: Uncertain::new(
                energy,
                EFFECTIVE_ENERGY_SPREAD * energy,
                format!("{name} effective resonance energy"),
            ),
            resonances: table
                .resonances
                .iter()
                .map(|row| row.at_mass(table.mass_ratio))
                .collect(),
            name,
            element: self.element,
            product: self.product,
            westcott: self.westcott,
            lines_kev: self.lines_kev,
        }
    }
}

impl ResonanceRow {
    fn at_mass(&self, mass_ratio: f64) -> Resonance {
        // 4π times the square of the reduced neutron wavelength, in barn eV.
        const WAVE: f64 = 2.608e6;
        let width = self.neutron_ev + self.gamma_ev;
        let recoil = ((mass_ratio + 1.0) / mass_ratio).powi(2);
        Resonance {
            peak_barn: WAVE / self.energy_ev * recoil * self.spin_factor * self.neutron_ev / width,
            gamma_share: self.gamma_ev / width,
            weight: self.spin_factor * self.neutron_ev * self.gamma_ev
                / (width * self.energy_ev.powi(2)),
        }
    }
}

impl DecayRow {
    fn named(self, nuclide: &str) -> Decay {
        Decay {
            half_life: self.half_life_s.from_source(format!("{nuclide} half-life")),
            lines: self
                .lines
                .into_iter()
                .map(|line| {
                    let source = format!("{nuclide} {:.1} keV intensity", line.energy_kev);
                    let percent = line.percent.from_source(source);
                    Line {
                        energy_kev: line.energy_kev,
                        intensity: Uncertain::linear(0.0, [(0.01, &percent)]),
                    }
                })
                .collect(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_target_leads_to_an_element_and_to_lines() {
        for target in targets() {
            element(&target.element).unwrap();
            let decay = decay(&target.product).unwrap();
            for &energy in &target.lines_kev {
                decay.line(energy).unwrap();
            }
        }
    }
}
