//! How much a monitor shades its own inside from the neutrons.
//!
//! docs/theory.md, "Self-shielding", derives both factors.

use std::f64::consts::{FRAC_PI_2, PI};

use crate::catalogue::Resonance;
use crate::uncertain::{Uncertain, propagate};

/// The temperature of 2200 m/s neutrons, and the default of the input file.
pub const ROOM_TEMPERATURE_K: f64 = 293.59;

/// A monitor's shape with its size in cm.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Shape {
    Foil { thickness: f64 },
    Wire { radius: f64 },
    Sphere { radius: f64 },
}

impl Shape {
    /// The length that puts the three shapes on one resonance curve.
    fn resonance_length(self) -> f64 {
        match self {
            Self::Foil { thickness } => 1.5 * thickness,
            Self::Wire { radius } => 2.0 * radius,
            Self::Sphere { radius } => radius,
        }
    }
}

/// The mean over the volume of an isotropic flux inside an absorber, relative
/// to the flux outside. `absorption` is in 1/cm.
pub fn thermal(shape: Shape, absorption: f64) -> f64 {
    match shape {
        Shape::Foil { thickness } => {
            let depth = absorption * thickness;
            shaded(depth, || {
                // The cosine is `root` squared, which keeps thin foils smooth.
                2.0 / depth * simpson(1.0, |root| root.powi(3) * absorbed(depth / root.powi(2)))
            })
        }
        Shape::Wire { radius } => {
            let depth = absorption * radius;
            shaded(depth, || {
                let across = |sine: f64| {
                    simpson(FRAC_PI_2, |turn| {
                        turn.sin() * absorbed(2.0 * depth * turn.sin() / sine)
                    })
                };
                2.0 / (PI * depth)
                    * simpson(FRAC_PI_2, |polar| polar.sin().powi(2) * across(polar.sin()))
            })
        }
        Shape::Sphere { radius } => {
            let depth = absorption * radius;
            shaded(depth, || {
                1.5 / depth * simpson(1.0, |cosine| cosine * absorbed(2.0 * depth * cosine))
            })
        }
    }
}

/// Mean 1/v cross section of a Maxwellian spectrum over that at 2200 m/s.
pub fn maxwellian_mean(temperature_k: f64) -> f64 {
    PI.sqrt() / 2.0 * (ROOM_TEMPERATURE_K / temperature_k).sqrt()
}

fn shaded(depth: f64, factor: impl Fn() -> f64) -> f64 {
    if depth < 1e-9 { 1.0 } else { factor() }
}

fn absorbed(path: f64) -> f64 {
    if path.is_finite() {
        -(-path).exp_m1()
    } else {
        1.0
    }
}

/// The integral of `f` from 0 to `end`, where `f` may be undefined at 0 and
/// goes to zero there.
fn simpson(end: f64, f: impl Fn(f64) -> f64) -> f64 {
    const INTERVALS: usize = 64;
    let step = end / INTERVALS as f64;
    let inner: f64 = (1..INTERVALS)
        .map(|i| if i % 2 == 1 { 4.0 } else { 2.0 } * f(i as f64 * step))
        .sum();
    (inner + f(end)) * step / 3.0
}

/// The same factor for the resonance integral of a target with `density`
/// atoms per barn-cm, averaged over its resonances.
pub fn resonance(shape: Shape, density: &Uncertain, resonances: &[Resonance]) -> Uncertain {
    let source = "resonance self-shielding curve";
    let [plateau, middle, slope] = [
        Uncertain::new(0.060, 0.011, format!("{source} (plateau)")),
        Uncertain::new(2.70, 0.09, format!("{source} (middle)")),
        Uncertain::new(0.82, 0.02, format!("{source} (slope)")),
    ];
    let length = shape.resonance_length();
    propagate(
        [density, &plateau, &middle, &slope],
        |[density, plateau, middle, slope]| {
            let (mut sum, mut weights) = (0.0, 0.0);
            for r in resonances {
                let z = density * length * r.peak_barn * r.gamma_share.sqrt();
                let factor = (1.0 - plateau) / (1.0 + (z / middle).powf(slope)) + plateau;
                sum += r.weight * factor;
                weights += r.weight;
            }
            sum / weights
        },
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    const SHAPES: [Shape; 3] = [
        Shape::Foil { thickness: 1.0 },
        Shape::Wire { radius: 1.0 },
        Shape::Sphere { radius: 1.0 },
    ];

    #[test]
    fn a_thin_monitor_loses_half_its_mean_square_chord() {
        // First order: 1 - Σ <l²> / (2 <l>). A foil's <l²> diverges, so it is
        // checked against E3 below.
        let depth = 1e-3;
        assert!((thermal(SHAPES[1], depth) - (1.0 - 4.0 / 3.0 * depth)).abs() < 1e-5);
        assert!((thermal(SHAPES[2], depth) - (1.0 - 0.75 * depth)).abs() < 1e-6);
    }

    #[test]
    fn a_foil_matches_the_exponential_integral() {
        // E3(0.5) = 0.2216044, Abramowitz and Stegun, table 5.4.
        let expected = (1.0 - 2.0 * 0.221_604_4) / (2.0 * 0.5);
        assert!((thermal(SHAPES[0], 0.5) - expected).abs() < 1e-5);
    }

    #[test]
    fn a_black_monitor_absorbs_what_reaches_its_surface() {
        // Surface over 4 Σ volume.
        for (shape, expected) in SHAPES.into_iter().zip([0.5, 0.5, 0.75]) {
            let ratio = thermal(shape, 200.0) * 200.0 / expected;
            assert!((ratio - 1.0).abs() < 1e-3, "{shape:?}: {ratio}");
        }
    }
}
