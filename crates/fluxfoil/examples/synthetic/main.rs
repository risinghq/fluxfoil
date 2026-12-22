//! Writes the spectra of this folder's irradiation.toml.

mod simulate;

use std::error::Error;
use std::f64::consts::PI;
use std::fs;
use std::path::Path;

use fluxfoil::Irradiation;

fn main() -> Result<(), Box<dyn Error>> {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/synthetic");
    let input = Irradiation::parse(&fs::read_to_string(folder.join("irradiation.toml"))?)?;
    let mut state = 1;
    // Every channel holds enough counts for a normal distribution.
    let noise = |mean: f64| {
        let radius = (-2.0 * uniform(&mut state).ln()).sqrt();
        let normal = radius * (2.0 * PI * uniform(&mut state)).cos();
        (mean + mean.sqrt() * normal).round().max(0.0)
    };
    for (name, text) in simulate::simulate(&input, noise)? {
        fs::write(folder.join(name), text)?;
    }
    Ok(())
}

/// The next number between 0 and 1 of a SplitMix64 sequence.
fn uniform(state: &mut u64) -> f64 {
    *state = state.wrapping_add(0x9e37_79b9_7f4a_7c15);
    let mut z = *state;
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    ((z ^ (z >> 31)) as f64 + 0.5) / 2f64.powi(64)
}
