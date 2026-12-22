#![doc = include_str!("../README.md")]

mod activity;
pub mod catalogue;
mod efficiency;
mod error;
mod evaluate;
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
pub use irradiation::Irradiation;
pub use sample::Shielding;
pub use uncertain::{Measured, Share, Uncertain};
