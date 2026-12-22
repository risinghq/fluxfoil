//! Standard output carries results. Standard error carries warnings, errors
//! and notices.

use std::fmt::Display;

use anstream::eprintln;
use anstyle::{AnsiColor, Style};
use fluxfoil::Uncertain;

pub const HEADING: Style = Style::new().bold();
const ERROR: Style = AnsiColor::Red.on_default().bold();
const WARNING: Style = AnsiColor::Yellow.on_default().bold();

pub fn error(line: impl Display) {
    eprintln!("{ERROR}error:{ERROR:#} {line}");
}

pub fn warn(line: impl Display) {
    eprintln!("{WARNING}warning:{WARNING:#} {line}");
}

pub fn notice(line: impl Display) {
    eprintln!("{line}");
}

/// Writes a value with two figures of its uncertainty: `(1.234 ± 0.056)e9`.
pub fn figure(value: &Uncertain) -> String {
    let sigma = value.sigma();
    let largest = value.value.abs().max(sigma);
    if largest == 0.0 {
        return "0".into();
    }
    if sigma == 0.0 {
        return format!("{}", value.value);
    }
    let power = largest.log10().floor() as i32;
    // Plain numbers from 0.01 to 9999 need no power of ten.
    let power = if (-2..4).contains(&power) { 0 } else { power };
    let unit = 10f64.powi(power);
    let decimals = (1 - (sigma / unit).log10().floor() as i32).max(0) as usize;
    let (value, sigma) = (value.value / unit, sigma / unit);
    if power == 0 {
        format!("{value:.decimals$} ± {sigma:.decimals$}")
    } else {
        format!("({value:.decimals$} ± {sigma:.decimals$})e{power}")
    }
}
