//! Values whose uncertainty remembers where it came from.
//!
//! Two results that used the same certificate or cross section share that
//! part of their uncertainty, so their covariance follows from the parts.

use std::collections::BTreeMap;

use serde::ser::SerializeStruct;
use serde::{Deserialize, Serialize, Serializer};

/// How far a numeric derivative steps, in standard uncertainties.
const STEP: f64 = 1e-2;

/// A value with a signed uncertainty for each named source.
#[derive(Clone, Debug, Default)]
pub struct Uncertain {
    pub value: f64,
    parts: BTreeMap<String, f64>,
}

impl Uncertain {
    pub fn exact(value: f64) -> Self {
        Self {
            value,
            parts: BTreeMap::new(),
        }
    }

    /// Values built with the same `source` are fully correlated.
    pub fn new(value: f64, sigma: f64, source: impl Into<String>) -> Self {
        let mut parts = BTreeMap::new();
        if sigma != 0.0 {
            parts.insert(source.into(), sigma);
        }
        Self { value, parts }
    }

    pub fn sigma(&self) -> f64 {
        self.variance().sqrt()
    }

    pub fn variance(&self) -> f64 {
        // An empty float sum is -0.0, which would reach the JSON output.
        self.parts.values().map(|p| p * p).sum::<f64>() + 0.0
    }

    pub fn covariance(&self, other: &Self) -> f64 {
        self.parts
            .iter()
            .filter_map(|(source, p)| Some(p * other.parts.get(source)?))
            .sum()
    }

    pub fn correlation(&self, other: &Self) -> f64 {
        let scale = self.sigma() * other.sigma();
        if scale == 0.0 {
            0.0
        } else {
            self.covariance(other) / scale
        }
    }

    /// The sources with their share of the variance, largest first.
    pub fn budget(&self) -> Vec<Share> {
        let variance = self.variance();
        let mut shares: Vec<Share> = self
            .parts
            .iter()
            .map(|(source, p)| Share {
                source: source.clone(),
                fraction: p * p / variance,
            })
            .collect();
        shares.sort_by(|a, b| b.fraction.total_cmp(&a.fraction));
        shares
    }

    /// `constant + Σ weight · term`, exact for correlated terms.
    pub fn linear<'a>(
        constant: f64,
        terms: impl IntoIterator<Item = (f64, &'a Uncertain)>,
    ) -> Self {
        let mut sum = Self::exact(constant);
        for (weight, term) in terms {
            sum.value += weight * term.value;
            for (source, p) in &term.parts {
                *sum.parts.entry(source.clone()).or_default() += weight * p;
            }
        }
        sum
    }
}

impl Serialize for Uncertain {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut fields = serializer.serialize_struct("Uncertain", 2)?;
        fields.serialize_field("value", &self.value)?;
        fields.serialize_field("sigma", &self.sigma())?;
        fields.end()
    }
}

/// One source's fraction of a variance.
#[derive(Clone, Debug, Serialize)]
pub struct Share {
    pub source: String,
    pub fraction: f64,
}

/// `f` of the inputs, with their uncertainties carried through its slopes.
pub fn propagate<const N: usize>(
    inputs: [&Uncertain; N],
    f: impl Fn([f64; N]) -> f64,
) -> Uncertain {
    let values = inputs.map(|input| input.value);
    let slopes = std::array::from_fn::<f64, N, _>(|i| {
        let step = STEP * inputs[i].sigma();
        if step == 0.0 {
            return 0.0;
        }
        let shifted = |by: f64| {
            let mut at = values;
            at[i] += by;
            f(at)
        };
        (shifted(step) - shifted(-step)) / (2.0 * step)
    });
    let mut result = Uncertain::linear(0.0, slopes.into_iter().zip(inputs));
    result.value = f(values);
    result
}

/// A number from a file: `1.5`, or `[1.5, 0.2]` with its standard uncertainty.
#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(untagged, expecting = "expected a number or `[value, uncertainty]`")]
pub enum Measured {
    Exact(f64),
    Uncertain([f64; 2]),
}

impl Measured {
    pub fn value(self) -> f64 {
        match self {
            Self::Exact(value) | Self::Uncertain([value, _]) => value,
        }
    }

    pub fn from_source(self, source: impl Into<String>) -> Uncertain {
        match self {
            Self::Exact(value) => Uncertain::exact(value),
            Self::Uncertain([value, sigma]) => Uncertain::new(value, sigma, source),
        }
    }

    /// Whether the value is above zero and its uncertainty is not negative.
    pub fn is_positive(self) -> bool {
        let sigma = match self {
            Self::Exact(_) => 0.0,
            Self::Uncertain([_, sigma]) => sigma,
        };
        self.value() > 0.0 && self.value().is_finite() && sigma >= 0.0 && sigma.is_finite()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_shared_source_cancels_in_a_ratio() {
        let certificate = Uncertain::new(1.0, 0.025, "certificate");
        let a = propagate([&certificate, &Uncertain::new(2.0, 0.02, "a")], |[c, a]| {
            c * a
        });
        let b = propagate([&certificate, &Uncertain::new(4.0, 0.04, "b")], |[c, b]| {
            c * b
        });
        let ratio = propagate([&a, &b], |[a, b]| a / b);
        // Only the two independent 1 % parts are left.
        assert!((ratio.sigma() / ratio.value - 0.01 * 2f64.sqrt()).abs() < 1e-6);
        assert!((a.covariance(&b) - 0.05 * 0.1).abs() < 1e-9);
    }
}
