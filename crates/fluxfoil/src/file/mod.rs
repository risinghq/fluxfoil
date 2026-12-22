//! The files a count can come in. docs/input.md, "Spectra and peak tables",
//! lists them and what each one brings.

mod cnf;
mod report;
mod spe;
mod table;
mod tka;

use serde::Serialize;
use toml::value::Datetime;

use crate::error::{Error, Result};
use crate::spectrum::{EnergyScale, Spectrum};

/// What a file says about one count. The times and the scale are absent when
/// the format does not hold them.
#[derive(Clone, Debug)]
pub struct CountFile {
    pub format: Format,
    pub started: Option<Datetime>,
    pub live: Option<f64>,
    pub real: Option<f64>,
    pub scale: Option<EnergyScale>,
    pub content: Content,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum Format {
    #[serde(rename = "TKA")]
    Tka,
    #[serde(rename = "CNF")]
    Cnf,
    #[serde(rename = "SPE")]
    Spe,
    #[serde(rename = "Genie report")]
    Report,
    #[serde(rename = "Table")]
    Table,
    #[serde(rename = "Excel table")]
    Workbook,
}

#[derive(Clone, Debug)]
pub enum Content {
    Spectrum(Spectrum),
    /// Peak areas that another program found.
    Areas(Vec<Area>),
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Area {
    pub energy_kev: f64,
    pub net: f64,
    /// One standard uncertainty.
    pub net_sigma: f64,
}

impl CountFile {
    /// Recognises the format by the content, whatever the file is called.
    pub fn read(bytes: &[u8]) -> Result<Self> {
        if cnf::recognises(bytes) {
            return cnf::read(bytes);
        }
        if bytes.starts_with(b"PK\x03\x04") {
            return table::workbook(bytes);
        }
        let text = String::from_utf8_lossy(bytes);
        let text = text.trim_start_matches('\u{feff}');
        if text.contains('\0') {
            return Err(Error::new("not a spectrum or peak table of a known format"));
        }
        if spe::recognises(text) {
            spe::read(text)
        } else if report::recognises(text) {
            report::read(text)
        } else if tka::recognises(text) {
            tka::read(text)
        } else {
            table::text(text)
        }
    }
}

/// A date from its parts, without an offset.
fn datetime(date: [i64; 3], clock: [i64; 3]) -> Option<Datetime> {
    let [year, month, day] = date;
    let [hour, minute, second] = clock;
    format!("{year:04}-{month:02}-{day:02}T{hour:02}:{minute:02}:{second:02}")
        .parse()
        .ok()
}
