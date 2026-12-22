//! The input file. docs/input.md describes every key.

use std::collections::BTreeMap;

use serde::Deserialize;
use toml::value::Datetime;

use crate::catalogue::{Element, LineRow, ResonanceRow};
use crate::crystal::Crystal;
use crate::error::{Error, Result};
use crate::peak::{Region, Sides};
use crate::uncertain::Measured;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Irradiation {
    pub name: String,
    pub irradiation: Exposure,
    #[serde(default)]
    pub flux: Model,
    pub detector: Detector,
    #[serde(rename = "monitor")]
    pub monitors: Vec<Monitor>,
    /// Elements that the catalogue lacks, or that replace its own.
    #[serde(default, rename = "element")]
    pub elements: BTreeMap<String, Element>,
    /// The same for nuclides, with the reaction that activates them.
    #[serde(default, rename = "target")]
    pub targets: BTreeMap<String, OwnTarget>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OwnTarget {
    pub element: String,
    pub abundance: Measured,
    pub product: String,
    pub half_life_s: Measured,
    pub lines: Vec<LineRow>,
    /// These five describe a capture.
    pub thermal: Option<Measured>,
    pub integral: Option<Measured>,
    pub effective_energy_ev: Option<Measured>,
    pub westcott: Option<f64>,
    #[serde(default)]
    pub resonances: Vec<ResonanceRow>,
    /// And these three a threshold reaction.
    pub average_mb: Option<Measured>,
    pub median_mev: Option<f64>,
    /// Pairs of an energy in MeV and the cross section there.
    pub cross_section_mb: Option<Vec<[f64; 2]>>,
}

/// The values that an own target cannot do without.
#[derive(Clone, Copy, Debug)]
pub enum OwnReaction {
    Capture {
        thermal: Measured,
        integral: Measured,
        effective_energy_ev: Measured,
    },
    Threshold {
        average_mb: Measured,
    },
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Exposure {
    pub end: Datetime,
    pub seconds: f64,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct Model {
    /// Fitted when absent.
    pub alpha: Option<Measured>,
    pub neutron_temperature_k: f64,
}

impl Default for Model {
    fn default() -> Self {
        Self {
            alpha: None,
            neutron_temperature_k: crate::shielding::ROOM_TEMPERATURE_K,
        }
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Detector {
    /// Pairs of energy in keV and channel, in place of the energy scale of the
    /// spectrum files.
    pub energy_points: Option<Vec<[f64; 2]>>,
    #[serde(default)]
    pub continuum_channels: Sides,
    pub efficiency: Calibration,
    /// Corrects for coincidence summing when present.
    pub crystal: Option<Crystal>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Calibration {
    pub source: Source,
    /// The file with the spectrum, or with its peak areas.
    pub spectrum: String,
    /// The start and the counting times replace those of the file.
    pub started: Option<Datetime>,
    pub live: Option<f64>,
    pub real: Option<f64>,
    pub lines: Option<Vec<LineChoice>>,
    pub degree: Option<usize>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Source {
    pub nuclide: String,
    pub activity_bq: Measured,
    pub date: Datetime,
}

/// One file of a count and the lines to read from it.
#[derive(Clone, Copy, Debug)]
pub struct Count<'a> {
    pub spectrum: &'a str,
    pub started: Option<&'a Datetime>,
    pub live: Option<f64>,
    pub real: Option<f64>,
    pub lines: Option<&'a [LineChoice]>,
}

/// A line by its energy, `411.8`, or with its channels,
/// `{ kev = 411.8, region = [817, 830], correction = [1.02, 0.01] }`.
#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(
    untagged,
    expecting = "expected an energy in keV, or a table with `kev` and any of `region`, `continuum` and `correction`"
)]
pub enum LineChoice {
    Energy(f64),
    Detailed(DetailedLine),
}

#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DetailedLine {
    pub kev: f64,
    /// Found automatically when absent.
    pub region: Option<Region>,
    /// In place of `continuum_channels` of the detector.
    pub continuum: Option<Sides>,
    /// Multiplies the net area.
    pub correction: Option<Measured>,
}

impl LineChoice {
    pub fn energy_kev(self) -> f64 {
        match self {
            Self::Energy(kev) => kev,
            Self::Detailed(line) => line.kev,
        }
    }

    pub fn region(self) -> Option<Region> {
        match self {
            Self::Energy(_) => None,
            Self::Detailed(line) => line.region,
        }
    }

    pub fn continuum(self) -> Option<Sides> {
        match self {
            Self::Energy(_) => None,
            Self::Detailed(line) => line.continuum,
        }
    }

    pub fn correction(self) -> Option<Measured> {
        match self {
            Self::Energy(_) => None,
            Self::Detailed(line) => line.correction,
        }
    }

    fn check(self) -> Result<()> {
        let place = |e: Error| e.within(format_args!("{} keV", self.energy_kev()));
        if self.correction().is_some_and(|c| !c.is_positive()) {
            return Err(place(Error::new("correction must be above zero")));
        }
        check_sides(self.continuum().unwrap_or_default(), "continuum").map_err(place)
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Monitor {
    pub name: String,
    pub target: String,
    /// The file with the spectrum, or with its peak areas.
    pub spectrum: String,
    /// The start and the counting times replace those of the file.
    pub started: Option<Datetime>,
    pub live: Option<f64>,
    pub real: Option<f64>,
    pub lines: Option<Vec<LineChoice>>,
    pub mass_mg: Measured,
    /// Mass fraction of each element. The pure target element when absent.
    pub composition: Option<BTreeMap<String, Measured>>,
    /// In g/cm³. Estimated from the elements when absent.
    pub density: Option<f64>,
    pub shape: Option<ShapeKind>,
    pub thickness_mm: Option<f64>,
    pub diameter_mm: Option<f64>,
    /// Known factors, in place of those a shape gives.
    pub shielding: Option<Factors>,
    /// For a monitor under cadmium, the share of its epithermal reactions that
    /// the cover lets through.
    pub cadmium: Option<Measured>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Factors {
    pub thermal: Measured,
    pub resonance: Measured,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum ShapeKind {
    Foil,
    Wire,
    Sphere,
}

impl Irradiation {
    pub fn parse(text: &str) -> Result<Self> {
        let input: Self = toml::from_str(text).map_err(|e| Error::new(e.to_string().trim_end()))?;
        input.check()?;
        Ok(input)
    }

    fn check(&self) -> Result<()> {
        above_zero(self.irradiation.seconds, "seconds").map_err(|e| e.within("[irradiation]"))?;
        above_zero(self.flux.neutron_temperature_k, "neutron_temperature_k")
            .map_err(|e| e.within("[flux]"))?;
        if !self.detector.efficiency.source.activity_bq.is_positive() {
            return Err(Error::new("activity_bq must be above zero").within("source"));
        }
        check_sides(self.detector.continuum_channels, "continuum_channels")
            .map_err(|e| e.within("[detector]"))?;
        check_lines(self.detector.efficiency.lines.as_deref())
            .map_err(|e| e.within("[detector.efficiency]"))?;
        if let Some(crystal) = &self.detector.crystal {
            crystal
                .check()
                .map_err(|e| e.within("[detector.crystal]"))?;
        }
        for (name, element) in &self.elements {
            check_element(element).map_err(|e| e.within(format_args!("[element.{name}]")))?;
        }
        for (name, target) in &self.targets {
            target
                .check()
                .map_err(|e| e.within(format_args!("[target.{name}]")))?;
        }
        for monitor in &self.monitors {
            monitor.check().map_err(|e| e.within(&monitor.name))?;
        }
        Ok(())
    }
}

impl OwnTarget {
    /// The one reaction the table describes.
    pub fn reaction(&self) -> Result<OwnReaction> {
        let capture = [
            (self.thermal.is_some(), "thermal"),
            (self.integral.is_some(), "integral"),
            (self.effective_energy_ev.is_some(), "effective_energy_ev"),
            (self.westcott.is_some(), "westcott"),
            (!self.resonances.is_empty(), "resonances"),
        ];
        if let Some(average_mb) = self.average_mb {
            return match capture.iter().find(|(given, _)| *given) {
                None => Ok(OwnReaction::Threshold { average_mb }),
                Some((_, key)) => Err(Error::new(format!(
                    "`{key}` is of a capture and `average_mb` of a threshold reaction; give one kind"
                ))),
            };
        }
        if self.median_mev.is_some() || self.cross_section_mb.is_some() {
            return Err(Error::new("a threshold reaction needs `average_mb`"));
        }
        match (self.thermal, self.integral, self.effective_energy_ev) {
            (Some(thermal), Some(integral), Some(effective_energy_ev)) => {
                Ok(OwnReaction::Capture {
                    thermal,
                    integral,
                    effective_energy_ev,
                })
            }
            _ => Err(Error::new(
                "a capture needs `thermal`, `integral` and `effective_energy_ev`, \
                 and a threshold reaction `average_mb`",
            )),
        }
    }

    fn check(&self) -> Result<()> {
        positive(self.abundance, "abundance")?;
        positive(self.half_life_s, "half_life_s")?;
        match self.reaction()? {
            OwnReaction::Capture {
                thermal,
                integral,
                effective_energy_ev,
            } => {
                positive(thermal, "thermal")?;
                positive(integral, "integral")?;
                positive(effective_energy_ev, "effective_energy_ev")?;
            }
            OwnReaction::Threshold { average_mb } => positive(average_mb, "average_mb")?,
        }
        if let Some(westcott) = self.westcott {
            above_zero(westcott, "westcott")?;
        }
        if let Some(median) = self.median_mev {
            above_zero(median, "median_mev")?;
        }
        if let Some(points) = &self.cross_section_mb {
            let rising = points.windows(2).all(|pair| pair[0][0] < pair[1][0]);
            let valid = points.iter().flatten().all(|v| *v >= 0.0 && v.is_finite());
            if points.len() < 2 || !rising || !valid {
                return Err(Error::new(
                    "cross_section_mb needs two points or more, as [MeV, millibarn], \
                     from the lowest energy to the highest",
                ));
            }
        }
        if self.abundance.value() > 1.0 {
            return Err(Error::new("abundance is a fraction, at most 1"));
        }
        if self.lines.is_empty() {
            return Err(Error::new("lines must have one line or more"));
        }
        for line in &self.lines {
            above_zero(line.energy_kev, "energy_kev")?;
            positive(line.percent, "percent")?;
        }
        for row in &self.resonances {
            above_zero(row.energy_ev, "energy_ev")?;
            above_zero(row.spin_factor, "spin_factor")?;
            above_zero(row.neutron_ev, "neutron_ev")?;
            above_zero(row.gamma_ev, "gamma_ev")?;
        }
        Ok(())
    }
}

impl Calibration {
    pub fn count(&self) -> Count<'_> {
        Count {
            spectrum: &self.spectrum,
            started: self.started.as_ref(),
            live: self.live,
            real: self.real,
            lines: self.lines.as_deref(),
        }
    }
}

impl Monitor {
    pub fn count(&self) -> Count<'_> {
        Count {
            spectrum: &self.spectrum,
            started: self.started.as_ref(),
            live: self.live,
            real: self.real,
            lines: self.lines.as_deref(),
        }
    }

    fn check(&self) -> Result<()> {
        if !self.mass_mg.is_positive() {
            return Err(Error::new("mass_mg must be above zero"));
        }
        for (size, key) in [
            (self.density, "density"),
            (self.thickness_mm, "thickness_mm"),
            (self.diameter_mm, "diameter_mm"),
        ] {
            if let Some(size) = size {
                above_zero(size, key)?;
            }
        }
        check_lines(self.lines.as_deref())?;
        if let Some(factor) = self.cadmium {
            // A resonance that the cover scatters into can lift it above 1.
            if !factor.is_positive() || factor.value() > 1.2 {
                return Err(Error::new(
                    "`cadmium` is the share of the epithermal reactions that passes the cover, \
                     close to 1",
                ));
            }
        }
        if let Some(factors) = &self.shielding {
            if self.shape.is_some() || self.thickness_mm.is_some() || self.diameter_mm.is_some() {
                return Err(Error::new(
                    "give a shape and its size, or `shielding`, not both",
                ));
            }
            for (factor, key) in [
                (factors.thermal, "thermal"),
                (factors.resonance, "resonance"),
            ] {
                if !factor.is_positive() || factor.value() > 1.0 {
                    return Err(Error::new(format!(
                        "the {key} factor of `shielding` must be above 0 and at most 1"
                    )));
                }
            }
        }
        if let Some(composition) = &self.composition {
            if !composition.values().all(|fraction| fraction.is_positive()) {
                return Err(Error::new("every mass fraction must be above zero"));
            }
            let sum: f64 = composition.values().map(|fraction| fraction.value()).sum();
            if (sum - 1.0).abs() > 1e-3 {
                return Err(Error::new(format!(
                    "the mass fractions add up to {sum}, not to 1"
                )));
            }
        }
        Ok(())
    }
}

fn check_lines(lines: Option<&[LineChoice]>) -> Result<()> {
    lines
        .unwrap_or_default()
        .iter()
        .try_for_each(|line| line.check())
}

fn check_sides(sides: Sides, key: &str) -> Result<()> {
    if sides.left > 0 && sides.right > 0 {
        Ok(())
    } else {
        Err(Error::new(format!(
            "{key} needs one channel or more on each side"
        )))
    }
}

fn check_element(element: &Element) -> Result<()> {
    positive(element.weight, "weight")?;
    above_zero(element.density, "density")?;
    if element.absorption >= 0.0 && element.absorption.is_finite() {
        Ok(())
    } else {
        Err(Error::new("absorption must be zero or more"))
    }
}

fn positive(value: Measured, key: &str) -> Result<()> {
    if value.is_positive() {
        Ok(())
    } else {
        Err(Error::new(format!(
            "{key} must be above zero, with no negative uncertainty"
        )))
    }
}

pub(crate) fn above_zero(value: f64, key: &str) -> Result<()> {
    if value > 0.0 && value.is_finite() {
        Ok(())
    } else {
        Err(Error::new(format!("{key} must be above zero")))
    }
}
