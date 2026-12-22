//! fluxfoil for a browser. Results cross to JavaScript as JSON text.

use fluxfoil::{Error, Irradiation};
use wasm_bindgen::prelude::*;

/// The spectra that an input file names.
#[wasm_bindgen]
pub fn spectra(input: &str) -> Result<Vec<String>, JsError> {
    let input = Irradiation::parse(input)?;
    Ok(input.spectra().map(str::to_owned).collect())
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
