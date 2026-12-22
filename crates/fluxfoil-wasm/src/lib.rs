//! fluxfoil for a browser. Results cross to JavaScript as JSON text.

use fluxfoil::catalogue::Catalogue;
use fluxfoil::spectrum::Spectrum;
use fluxfoil::{Error, Irradiation};
use serde_json::{Value, json};
use wasm_bindgen::prelude::*;

/// The nuclides a monitor can be evaluated by.
#[wasm_bindgen]
pub fn targets() -> String {
    Catalogue::built_in()
        .targets()
        .map(|target| {
            json!({
                "name": target.name,
                "element": target.element,
                "lines_kev": target.lines_kev,
            })
        })
        .collect::<Value>()
        .to_string()
}

/// Reads an input file, checked, with the keys the file has.
#[wasm_bindgen]
pub fn read_input(text: &str) -> Result<String, JsError> {
    Irradiation::parse(text)?;
    let table: toml::Table = text.parse()?;
    Ok(plain(toml::Value::Table(table)).to_string())
}

/// Reads a TKA file. The first count belongs to channel 1.
#[wasm_bindgen]
pub fn read_spectrum(text: &str) -> Result<String, JsError> {
    let spectrum = Spectrum::from_tka(text)?;
    Ok(json!({
        "live": spectrum.live,
        "real": spectrum.real,
        "counts": spectrum.slice(1, spectrum.channels()),
    })
    .to_string())
}

/// Evaluates an input file. `texts` holds the spectra that `names` lists, in
/// the same order.
#[wasm_bindgen]
pub fn evaluate(input: &str, names: Vec<String>, texts: Vec<String>) -> Result<String, JsError> {
    let load = |wanted: &str| {
        names
            .iter()
            .position(|name| name == wanted)
            .and_then(|i| texts.get(i).cloned())
            .ok_or_else(|| Error::new("the file is missing"))
    };
    let evaluation = fluxfoil::evaluate(&Irradiation::parse(input)?, load)?;
    Ok(serde_json::to_string(&evaluation)?)
}

/// `value` as JSON, with dates as TOML writes them.
fn plain(value: toml::Value) -> Value {
    match value {
        toml::Value::String(text) => text.into(),
        toml::Value::Integer(number) => number.into(),
        toml::Value::Float(number) => number.into(),
        toml::Value::Boolean(truth) => truth.into(),
        toml::Value::Datetime(date) => date.to_string().into(),
        toml::Value::Array(values) => values.into_iter().map(plain).collect(),
        toml::Value::Table(table) => table
            .into_iter()
            .map(|(key, value)| (key, plain(value)))
            .collect(),
    }
}
