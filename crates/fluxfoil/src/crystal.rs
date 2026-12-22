//! The chance that a photon of a source leaves any energy in the detector.
//!
//! docs/theory.md, "Coincidence summing", has the geometry.

use std::sync::LazyLock;

use serde::Deserialize;

use crate::error::Result;
use crate::irradiation::above_zero;

const GERMANIUM_DENSITY: f64 = 5.323;
const ALUMINIUM_DENSITY: f64 = 2.699;
const ANGLES: usize = 200;

static ATTENUATION: LazyLock<Vec<[f64; 3]>> = LazyLock::new(|| {
    #[derive(Deserialize)]
    struct Table {
        rows: Vec<[f64; 3]>,
    }
    let table: Table = toml::from_str(include_str!("../data/attenuation.toml"))
        .expect("the embedded tables are valid");
    table.rows
});

/// A germanium cylinder with the source on its axis. Lengths in millimetres.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Crystal {
    pub diameter_mm: f64,
    pub length_mm: f64,
    /// From the source to the germanium.
    pub distance_mm: f64,
    /// Germanium on the front face that gives no signal.
    #[serde(default = "Crystal::usual_dead_layer")]
    pub dead_layer_mm: f64,
    /// Aluminium between the source and the germanium.
    #[serde(default = "Crystal::usual_window")]
    pub window_mm: f64,
}

impl Crystal {
    fn usual_dead_layer() -> f64 {
        0.7
    }

    fn usual_window() -> f64 {
        1.0
    }

    pub(crate) fn check(&self) -> Result<()> {
        above_zero(self.diameter_mm, "diameter_mm")?;
        above_zero(self.distance_mm, "distance_mm")?;
        above_zero(
            self.length_mm - self.dead_layer_mm,
            "length_mm less the dead layer",
        )?;
        not_negative(self.dead_layer_mm, "dead_layer_mm")?;
        not_negative(self.window_mm, "window_mm")
    }

    /// The total efficiency for photons of `kev`.
    pub fn total(&self, kev: f64) -> f64 {
        let Some([germanium, aluminium]) = attenuation(kev) else {
            return 0.0;
        };
        let front = self.distance_mm + self.dead_layer_mm;
        let back = self.distance_mm + self.length_mm;
        let radius = self.diameter_mm / 2.0;
        let absorbers = germanium * self.dead_layer_mm + aluminium * self.window_mm;
        let widest = (radius / front).atan();
        let step = widest / ANGLES as f64;
        (0..ANGLES)
            .map(|i| {
                let (sin, cos) = ((i as f64 + 0.5) * step).sin_cos();
                let path = (back / cos).min(radius / sin) - front / cos;
                sin * (-absorbers / cos).exp() * -(-germanium * path).exp_m1()
            })
            .sum::<f64>()
            * step
            / 2.0
    }
}

fn not_negative(value: f64, key: &str) -> Result<()> {
    if value == 0.0 {
        Ok(())
    } else {
        above_zero(value, key)
    }
}

/// Linear attenuation of germanium and aluminium, per millimetre. `None` below
/// the table, where no photon passes the window.
fn attenuation(kev: f64) -> Option<[f64; 2]> {
    let rows = &*ATTENUATION;
    let above = rows.partition_point(|row| row[0] <= kev);
    if above == 0 {
        return None;
    }
    let (low, high) = (rows[above - 1], rows[above.min(rows.len() - 1)]);
    let share = if high[0] > low[0] {
        (kev / low[0]).ln() / (high[0] / low[0]).ln()
    } else {
        0.0
    };
    let between = |column: usize, density: f64| {
        0.1 * density * low[column] * (high[column] / low[column]).powf(share)
    };
    Some([between(1, GERMANIUM_DENSITY), between(2, ALUMINIUM_DENSITY)])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_total_efficiency_matches_photons_followed_one_by_one() {
        // 4 million photons each, through the same attenuation table.
        for (sizes, followed) in [
            (
                [60.0, 60.0, 60.0, 0.7, 1.0],
                [0.02234, 0.03832, 0.03100, 0.02530],
            ),
            (
                [60.0, 60.0, 20.0, 0.7, 1.0],
                [0.07808, 0.15185, 0.11615, 0.09244],
            ),
            (
                [50.0, 40.0, 150.0, 1.2, 1.5],
                [0.00176, 0.00475, 0.00420, 0.00337],
            ),
        ] {
            let [
                diameter_mm,
                length_mm,
                distance_mm,
                dead_layer_mm,
                window_mm,
            ] = sizes;
            let crystal = Crystal {
                diameter_mm,
                length_mm,
                distance_mm,
                dead_layer_mm,
                window_mm,
            };
            for (kev, followed) in [60.0, 122.0, 511.0, 1332.0].into_iter().zip(followed) {
                let total = crystal.total(kev);
                assert!(
                    (total / followed - 1.0).abs() < 0.005,
                    "{total} for {followed}"
                );
            }
        }
    }
}
