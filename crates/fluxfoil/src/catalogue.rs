//! The nuclear data every result rests on. docs/catalogue.md has the sources.

use std::collections::BTreeMap;
use std::sync::LazyLock;

use serde::Deserialize;

use crate::coincidence::Level;
use crate::error::{Error, Result};
use crate::fast;
use crate::irradiation::{Irradiation, OwnReaction, OwnTarget};
use crate::uncertain::{Measured, Uncertain};

/// Spread between effective resonance energies computed from the evaluated
/// resonances and the measured ones in use for k0 standardisation.
const EFFECTIVE_ENERGY_SPREAD: f64 = 0.07;

/// Neutron mass in atomic mass units.
const NEUTRON_WEIGHT: f64 = 1.008_665;

static BUILT_IN: LazyLock<Catalogue> = LazyLock::new(Catalogue::read);

/// An element as monitor material. Cross sections in barn for 2200 m/s.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Element {
    pub weight: Measured,
    pub density: f64,
    pub absorption: f64,
}

/// A nuclide and the reaction of it that a monitor is counted by. A capture
/// has the name of the nuclide, as `Au-197`, and a threshold reaction names
/// itself, as `Ni-58(n,p)`.
#[derive(Clone, Debug)]
pub struct Target {
    pub name: String,
    pub element: String,
    pub abundance: Uncertain,
    pub product: String,
    /// Of the product.
    pub decay: Decay,
    /// Energies of the lines to use when the input names none.
    pub lines_kev: Vec<f64>,
    pub reaction: Reaction,
}

#[derive(Clone, Debug)]
pub enum Reaction {
    Capture(Capture),
    Threshold(Threshold),
}

/// The (n,γ) reaction, which thermal and epithermal neutrons cause.
#[derive(Clone, Debug)]
pub struct Capture {
    /// Cross section at 2200 m/s, in barn.
    pub thermal: Uncertain,
    /// Resonance integral above 0.55 eV with its 1/v part, in barn.
    pub integral: Uncertain,
    pub westcott: f64,
    pub effective_energy_ev: Uncertain,
    /// Empty when the input gives a target without them.
    pub resonances: Vec<Resonance>,
}

/// A reaction that only fast neutrons cause.
#[derive(Clone, Debug)]
pub struct Threshold {
    /// Mean cross section for the fission neutrons of U-235, in barn.
    pub average: Uncertain,
    /// Half of the reactions in that spectrum happen above this energy.
    pub median_mev: Option<f64>,
    /// How the reactions in that spectrum divide over the groups of
    /// `data/fast.toml`. None when the input gives no cross section by energy.
    pub shares: Option<Vec<f64>>,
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

#[derive(Clone, Debug)]
pub struct Decay {
    pub half_life: Uncertain,
    pub lines: Vec<Line>,
}

#[derive(Clone, Debug)]
pub struct Line {
    pub energy_kev: f64,
    /// Photons per decay.
    pub intensity: Uncertain,
    /// Share of the counts that stays in the peak when other photons of the
    /// same decay can reach the detector too.
    pub kept: Uncertain,
}

#[derive(Clone)]
pub struct Catalogue {
    elements: BTreeMap<String, Element>,
    targets: BTreeMap<String, Target>,
    decays: BTreeMap<String, Decay>,
    /// Decay schemes, by parent.
    schemes: BTreeMap<String, Scheme>,
}

#[derive(Clone, Deserialize)]
struct Scheme {
    levels: Vec<Level>,
}

fn look_up<'a, T>(table: &'a BTreeMap<String, T>, key: &str, kind: &str) -> Result<&'a T> {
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
struct ThresholdRow {
    element: String,
    abundance: Measured,
    product: String,
    average_mb: Measured,
    median_mev: f64,
    lines_kev: Vec<f64>,
}

#[derive(Deserialize)]
struct ResonanceTable {
    mass_ratio: f64,
    effective_energy_ev: f64,
    resonances: Vec<ResonanceRow>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ResonanceRow {
    pub energy_ev: f64,
    pub spin_factor: f64,
    pub neutron_ev: f64,
    pub gamma_ev: f64,
}

#[derive(Deserialize)]
struct DecayRow {
    half_life_s: Measured,
    lines: Vec<LineRow>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LineRow {
    pub energy_kev: f64,
    /// Photons per 100 decays.
    pub percent: Measured,
}

impl Catalogue {
    pub fn built_in() -> &'static Self {
        &BUILT_IN
    }

    /// The built-in tables with the ones `input` brings, which come first.
    pub fn with(input: &Irradiation) -> Result<Self> {
        let mut catalogue = BUILT_IN.clone();
        for (symbol, element) in &input.elements {
            catalogue.elements.insert(symbol.clone(), element.clone());
        }
        for (name, own) in &input.targets {
            let place = |e: Error| e.within(format_args!("[target.{name}]"));
            let weight = catalogue.element(&own.element).map_err(place)?.weight;
            let target = own.target(name, weight.value() / NEUTRON_WEIGHT);
            catalogue
                .targets
                .insert(name.clone(), target.map_err(place)?);
        }
        Ok(catalogue)
    }

    pub fn element(&self, symbol: &str) -> Result<&Element> {
        look_up(&self.elements, symbol, "element")
    }

    pub fn target(&self, name: &str) -> Result<&Target> {
        look_up(&self.targets, name, "target")
    }

    pub fn decay(&self, nuclide: &str) -> Result<&Decay> {
        look_up(&self.decays, nuclide, "radionuclide")
    }

    /// The levels that a decay of `nuclide` feeds.
    pub fn levels(&self, nuclide: &str) -> Option<&[Level]> {
        Some(&self.schemes.get(nuclide)?.levels)
    }

    /// Every target, by name.
    pub fn targets(&self) -> impl Iterator<Item = &Target> {
        self.targets.values()
    }

    fn read() -> Self {
        let captures: BTreeMap<String, TargetRow> = table(include_str!("../data/targets.toml"));
        let thresholds: BTreeMap<String, ThresholdRow> =
            table(include_str!("../data/thresholds.toml"));
        let mut resonances: BTreeMap<String, ResonanceTable> =
            table(include_str!("../data/resonances.toml"));
        let decays: BTreeMap<String, DecayRow> = table(include_str!("../data/decay.toml"));
        let decays: BTreeMap<String, Decay> = decays
            .into_iter()
            .map(|(name, row)| (name.clone(), row.named(&name)))
            .collect();
        let captures = captures.into_iter().map(|(name, row)| {
            let resonances = resonances.remove(&name).expect("every target has a table");
            let decay = decays[&row.product].clone();
            (name.clone(), row.with(name, resonances, decay))
        });
        let thresholds = thresholds.into_iter().map(|(name, row)| {
            let decay = decays[&row.product].clone();
            (name.clone(), row.with(name, decay))
        });
        Self {
            elements: table(include_str!("../data/elements.toml")),
            targets: captures.chain(thresholds).collect(),
            decays,
            schemes: table(include_str!("../data/cascades.toml")),
        }
    }
}

fn table<T: for<'a> Deserialize<'a>>(text: &str) -> BTreeMap<String, T> {
    toml::from_str(text).expect("the embedded tables are valid")
}

impl OwnTarget {
    fn target(&self, name: &str, mass_ratio: f64) -> Result<Target> {
        let measured =
            |value: Measured, quantity: &str| value.from_source(format!("{name} {quantity}"));
        let reaction = match self.reaction()? {
            OwnReaction::Capture {
                thermal,
                integral,
                effective_energy_ev,
            } => Reaction::Capture(Capture {
                thermal: measured(thermal, "thermal cross section"),
                integral: measured(integral, "resonance integral"),
                westcott: self.westcott.unwrap_or(1.0),
                effective_energy_ev: measured(effective_energy_ev, "effective resonance energy"),
                resonances: self
                    .resonances
                    .iter()
                    .map(|row| row.at_mass(mass_ratio))
                    .collect(),
            }),
            OwnReaction::Threshold { average_mb } => {
                let average = measured(average_mb, "mean cross section");
                let points = self.cross_section_mb.as_deref();
                let (shares, median) = points.map(fast::shares).transpose()?.unzip();
                Reaction::Threshold(Threshold {
                    average: Uncertain::linear(0.0, [(1e-3, &average)]),
                    median_mev: self.median_mev.or(median),
                    shares,
                })
            }
        };
        Ok(Target {
            name: name.to_owned(),
            element: self.element.clone(),
            abundance: measured(self.abundance, "abundance"),
            product: self.product.clone(),
            decay: DecayRow {
                half_life_s: self.half_life_s,
                lines: self.lines.clone(),
            }
            .named(&self.product),
            lines_kev: self.lines.iter().map(|line| line.energy_kev).collect(),
            reaction,
        })
    }
}

impl TargetRow {
    fn with(self, name: String, table: ResonanceTable, decay: Decay) -> Target {
        let energy = table.effective_energy_ev;
        Target {
            abundance: self.abundance.from_source(format!("{name} abundance")),
            element: self.element,
            product: self.product,
            decay,
            lines_kev: self.lines_kev,
            reaction: Reaction::Capture(Capture {
                thermal: self
                    .thermal
                    .from_source(format!("{name} thermal cross section")),
                integral: self
                    .integral
                    .from_source(format!("{name} resonance integral")),
                westcott: self.westcott,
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
            }),
            name,
        }
    }
}

impl ThresholdRow {
    fn with(self, name: String, decay: Decay) -> Target {
        let nuclide = name.split('(').next().unwrap_or(&name).to_owned();
        let average = self
            .average_mb
            .from_source(format!("{name} mean cross section"));
        Target {
            abundance: self.abundance.from_source(format!("{nuclide} abundance")),
            element: self.element,
            product: self.product,
            decay,
            lines_kev: self.lines_kev,
            reaction: Reaction::Threshold(Threshold {
                average: Uncertain::linear(0.0, [(1e-3, &average)]),
                median_mev: Some(self.median_mev),
                shares: fast::listed(&name),
            }),
            name,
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
                        kept: Uncertain::exact(1.0),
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
        let catalogue = Catalogue::built_in();
        for target in catalogue.targets() {
            catalogue.element(&target.element).unwrap();
            for &energy in &target.lines_kev {
                target.decay.line(energy).unwrap();
            }
        }
    }
}
