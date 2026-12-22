#![doc = include_str!("../README.md")]

mod activity;
pub mod catalogue;
pub mod coincidence;
pub mod crystal;
mod efficiency;
mod error;
mod evaluate;
mod fast;
pub mod file;
mod flux;
pub mod irradiation;
mod linear;
pub mod peak;
mod sample;
mod shielding;
pub mod spectrum;
mod time;
mod uncertain;

pub use efficiency::{CurvePoint, FittedPoint};
pub use error::{Error, Result};
pub use evaluate::{
    EfficiencyReport, Evaluation, FastFlux, FluxReport, LineReport, MonitorReport, evaluate,
};
pub use fast::{FastSpectrum, Group};
pub use irradiation::Irradiation;
pub use sample::Shielding;
pub use uncertain::{Measured, Share, Uncertain};
