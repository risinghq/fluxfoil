//! fluxfoil for a browser. Results cross to JavaScript as JSON text.

use fluxfoil::catalogue::{Catalogue, Reaction};
use fluxfoil::file::{Content, CountFile};
use fluxfoil::{Error, Irradiation};
use js_sys::Uint8Array;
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
                "fast": matches!(target.reaction, Reaction::Threshold(_)),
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

/// Reads the file of a count. `counts` starts at channel 1. `channels` holds
/// where the file's own energy scale puts each of `energies`, in keV.
#[wasm_bindgen]
pub fn read_file(bytes: &[u8], energies: &[f64]) -> Result<String, JsError> {
    let file = CountFile::read(bytes)?;
    let (counts, areas) = match &file.content {
        Content::Spectrum(spectrum) => (Some(spectrum.slice(1, spectrum.channels())), None),
        Content::Areas(areas) => (None, Some(areas)),
    };
    let channels = file.scale.map(|scale| {
        let channel = |energy: &f64| scale.channel(*energy);
        energies.iter().map(channel).collect::<Vec<f64>>()
    });
    Ok(json!({
        "format": file.format,
        "started": file.started.map(|date| date.to_string()),
        "live": file.live,
        "real": file.real,
        "counts": counts,
        "areas": areas,
        "channels": channels,
    })
    .to_string())
}

/// Evaluates an input file. `contents` holds the files that `names` lists, in
/// the same order.
#[wasm_bindgen]
pub fn evaluate(
    input: &str,
    names: Vec<String>,
    contents: Vec<Uint8Array>,
) -> Result<String, JsError> {
    let load = |wanted: &str| {
        names
            .iter()
            .position(|name| name == wanted)
            .and_then(|i| contents.get(i).map(Uint8Array::to_vec))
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
