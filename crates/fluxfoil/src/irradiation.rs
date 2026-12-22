//! The input file. docs/input.md describes every key.

use std::collections::BTreeMap;

use serde::Deserialize;
use toml::value::Datetime;

use crate::error::{Error, Result};
use crate::peak::Region;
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
    /// Pairs of energy in keV and channel.
    pub energy_points: Vec<[f64; 2]>,
    pub efficiency: Calibration,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Calibration {
    pub source: Source,
    pub spectrum: String,
    pub started: Datetime,
    /// Counting times that replace the rounded ones in the spectrum file.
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

/// One spectrum and the lines to read from it.
#[derive(Clone, Copy, Debug)]
pub struct Count<'a> {
    pub spectrum: &'a str,
    pub started: &'a Datetime,
    pub live: Option<f64>,
    pub real: Option<f64>,
    pub lines: Option<&'a [LineChoice]>,
}

/// A line by its energy, `411.8`, or with its channels,
/// `{ kev = 411.8, region = [817, 830] }`.
#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(
    untagged,
    expecting = "expected an energy in keV or `{ kev = 411.8, region = [817, 830] }`"
)]
pub enum LineChoice {
    Automatic(f64),
    Manual { kev: f64, region: Region },
}

impl LineChoice {
    pub fn energy_kev(self) -> f64 {
        match self {
            Self::Automatic(kev) | Self::Manual { kev, .. } => kev,
        }
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Monitor {
    pub name: String,
    pub target: String,
    pub spectrum: String,
    pub started: Datetime,
    /// Counting times that replace the rounded ones in the spectrum file.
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

    /// The spectra by the names the input gives them.
    pub fn spectra(&self) -> impl Iterator<Item = &str> {
        let calibration = self.detector.efficiency.spectrum.as_str();
        let monitors = self.monitors.iter().map(|m| m.spectrum.as_str());
        std::iter::once(calibration).chain(monitors)
    }

    fn check(&self) -> Result<()> {
        above_zero(self.irradiation.seconds, "seconds").map_err(|e| e.within("[irradiation]"))?;
        above_zero(self.flux.neutron_temperature_k, "neutron_temperature_k")
            .map_err(|e| e.within("[flux]"))?;
        if !self.detector.efficiency.source.activity_bq.is_positive() {
            return Err(Error::new("activity_bq must be above zero").within("source"));
        }
        for monitor in &self.monitors {
            monitor.check().map_err(|e| e.within(&monitor.name))?;
        }
        Ok(())
    }
}

impl Calibration {
    pub fn count(&self) -> Count<'_> {
        Count {
            spectrum: &self.spectrum,
            started: &self.started,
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
            started: &self.started,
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

fn above_zero(value: f64, key: &str) -> Result<()> {
    if value > 0.0 && value.is_finite() {
        Ok(())
    } else {
        Err(Error::new(format!("{key} must be above zero")))
    }
}
