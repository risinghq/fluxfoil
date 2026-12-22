//! Genie TKA: one number per line, the live and the real time in place of the
//! first two channels.

use super::{Content, CountFile, Format};
use crate::error::{Error, Result};
use crate::spectrum::Spectrum;

pub fn recognises(text: &str) -> bool {
    let mut lines = text.lines().map(str::trim).filter(|line| !line.is_empty());
    let mut number = || lines.next().is_some_and(|line| line.parse::<f64>().is_ok());
    number() && number()
}

pub fn read(text: &str) -> Result<CountFile> {
    let mut numbers = Vec::new();
    for (index, line) in text.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        match line.parse::<f64>() {
            Ok(number) if number >= 0.0 && number.is_finite() => numbers.push(number),
            _ => {
                return Err(Error::new(format!(
                    "line {} is `{line}`, not a count",
                    index + 1
                )));
            }
        }
    }
    let [live, real, ..] = numbers[..] else {
        return Err(Error::new("the file has no counting times"));
    };
    numbers[..2].fill(0.0);
    Ok(CountFile {
        format: Format::Tka,
        started: None,
        live: Some(live),
        real: Some(real),
        scale: None,
        content: Content::Spectrum(Spectrum::new(numbers)),
    })
}
