//! What a monitor is made of: its target atoms, density and shading.

use std::f64::consts::PI;

use crate::catalogue::{Catalogue, Target};
use crate::error::{Error, Result};
use crate::irradiation::{Monitor, ShapeKind};
use crate::shielding::{self, Shape};
use crate::uncertain::{Measured, Uncertain, propagate};

const AVOGADRO: f64 = 6.022_140_76e23;
const BARN: f64 = 1e-24;

pub struct Sample {
    pub atoms: Uncertain,
    pub thermal_shielding: Uncertain,
    pub resonance_shielding: Uncertain,
}

impl Sample {
    pub fn new(
        catalogue: &Catalogue,
        monitor: &Monitor,
        target: &Target,
        neutron_temperature_k: f64,
    ) -> Result<Self> {
        let composition = composition(monitor, target);
        let Some((_, fraction)) = composition.iter().find(|(e, _)| *e == target.element) else {
            return Err(Error::new(format!(
                "the composition has no {}, the element of {}",
                target.element, target.name
            )));
        };
        let element = catalogue.element(&target.element)?;
        let weight = element
            .weight
            .from_source(format!("{} atomic weight", target.element));
        let per_gram = propagate(
            [fraction, &target.abundance, &weight],
            |[fraction, abundance, weight]| AVOGADRO * fraction * abundance / weight,
        );
        let mass = monitor
            .mass_mg
            .from_source(format!("{} mass", monitor.name));
        let atoms = propagate([&mass, &per_gram], |[mass, n]| mass * 1e-3 * n);

        if let Some(factors) = &monitor.shielding {
            let factor = |value: Measured, kind: &str| {
                value.from_source(format!("{} {kind} self-shielding", monitor.name))
            };
            return Ok(Self {
                atoms,
                thermal_shielding: factor(factors.thermal, "thermal"),
                resonance_shielding: factor(factors.resonance, "resonance"),
            });
        }
        let density = match monitor.density {
            Some(density) => density,
            None => mixed_density(catalogue, &composition)?,
        };
        let Some(shape) = shape(monitor, density)? else {
            return Ok(Self {
                atoms,
                thermal_shielding: Uncertain::exact(1.0),
                resonance_shielding: Uncertain::exact(1.0),
            });
        };
        if target.resonances.is_empty() {
            return Err(Error::new(format!(
                "{} has no `resonances`, which self-shielding needs; add them, or give the \
                 factors in `shielding` in place of the shape",
                target.name
            )));
        }
        let absorption = density
            * absorption_per_gram(catalogue, &composition)?
            * shielding::maxwellian_mean(neutron_temperature_k);
        let target_density = propagate([&per_gram], |[n]| n * density * BARN);
        Ok(Self {
            atoms,
            thermal_shielding: Uncertain::exact(shielding::thermal(shape, absorption)),
            resonance_shielding: shielding::resonance(shape, &target_density, &target.resonances),
        })
    }
}

fn composition(monitor: &Monitor, target: &Target) -> Vec<(String, Uncertain)> {
    match &monitor.composition {
        None => vec![(target.element.clone(), Uncertain::exact(1.0))],
        Some(fractions) => fractions
            .iter()
            .map(|(element, fraction)| {
                let source = format!("{} {element} fraction", monitor.name);
                (element.clone(), fraction.from_source(source))
            })
            .collect(),
    }
}

/// The density if the elements kept their own volumes.
fn mixed_density(catalogue: &Catalogue, composition: &[(String, Uncertain)]) -> Result<f64> {
    let mut volume = 0.0;
    for (element, fraction) in composition {
        volume += fraction.value / catalogue.element(element)?.density;
    }
    Ok(1.0 / volume)
}

/// Absorption cross section for 2200 m/s of one gram, in cm².
fn absorption_per_gram(catalogue: &Catalogue, composition: &[(String, Uncertain)]) -> Result<f64> {
    let mut sum = 0.0;
    for (name, fraction) in composition {
        let element = catalogue.element(name)?;
        sum += AVOGADRO * fraction.value / element.weight.value() * element.absorption * BARN;
    }
    Ok(sum)
}

fn shape(monitor: &Monitor, density: f64) -> Result<Option<Shape>> {
    const CM: f64 = 0.1;
    let Some(kind) = monitor.shape else {
        if monitor.thickness_mm.is_some() || monitor.diameter_mm.is_some() {
            return Err(Error::new("the size needs a `shape`"));
        }
        return Ok(None);
    };
    let thickness = monitor.thickness_mm.map(|t| t * CM);
    let radius = monitor.diameter_mm.map(|d| d * CM / 2.0);
    let shape = match (kind, thickness, radius) {
        (ShapeKind::Foil, Some(thickness), _) => Shape::Foil { thickness },
        (ShapeKind::Foil, None, Some(radius)) => Shape::Foil {
            thickness: monitor.mass_mg.value() * 1e-3 / (density * PI * radius * radius),
        },
        (ShapeKind::Foil, None, None) => {
            return Err(Error::new(
                "a foil needs `thickness_mm`, or `diameter_mm` to get it from the mass",
            ));
        }
        (_, Some(_), _) => return Err(Error::new("only a foil has `thickness_mm`")),
        (_, None, None) => return Err(Error::new("a wire or sphere needs `diameter_mm`")),
        (ShapeKind::Wire, None, Some(radius)) => Shape::Wire { radius },
        (ShapeKind::Sphere, None, Some(radius)) => Shape::Sphere { radius },
    };
    Ok(Some(shape))
}
