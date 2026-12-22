//! IAEA SPE: text in blocks that each start with `$NAME:`.

use toml::value::Datetime;

use super::{Content, CountFile, Format, datetime};
use crate::error::{Error, Result};
use crate::spectrum::{EnergyScale, Spectrum};

pub fn recognises(text: &str) -> bool {
    block(text, "DATA").is_some()
}

pub fn read(text: &str) -> Result<CountFile> {
    let data = numbers(text, "DATA").ok_or_else(|| Error::new("$DATA holds no counts"))?;
    let [first, last, counts @ ..] = &data[..] else {
        return Err(Error::new("$DATA does not say its channels"));
    };
    if last - first + 1.0 != counts.len() as f64 {
        return Err(Error::new(format!(
            "$DATA has {} counts for channels {first} to {last}",
            counts.len()
        )));
    }
    if counts.iter().any(|count| *count < 0.0) {
        return Err(Error::new("$DATA has a count below zero"));
    }
    let (live, real) = match numbers(text, "MEAS_TIM").as_deref() {
        Some([live, real, ..]) => (Some(*live), Some(*real)),
        _ => (None, None),
    };
    Ok(CountFile {
        format: Format::Spe,
        started: block(text, "DATE_MEA").and_then(date),
        live,
        real,
        scale: energy(text)
            .and_then(|energy| EnergyScale::calibrated(shifted(energy, *first), counts.len()).ok()),
        content: Content::Spectrum(Spectrum::new(counts.to_vec())),
    })
}

/// The text of a block, without its name.
fn block<'a>(text: &'a str, name: &str) -> Option<&'a str> {
    let start = format!("${name}:");
    let at = text
        .match_indices(&start)
        .map(|(at, _)| at)
        .find(|&at| at == 0 || text[..at].ends_with('\n'))?;
    let body = &text[at + start.len()..];
    Some(body.split("\n$").next().unwrap_or(body).trim())
}

/// The numbers at the start of a block.
fn numbers(text: &str, name: &str) -> Option<Vec<f64>> {
    let numbers: Vec<f64> = block(text, name)?
        .split_whitespace()
        .map_while(|word| word.parse().ok())
        .collect();
    (!numbers.is_empty()).then_some(numbers)
}

/// The energy as a polynomial in the channel numbers of the file.
fn energy(text: &str) -> Option<Vec<f64>> {
    let calibrated = numbers(text, "MCA_CAL").map(|all| all[1..].to_vec());
    calibrated
        .filter(|energy| energy.len() >= 2)
        .or_else(|| numbers(text, "ENER_FIT").filter(|energy| energy.len() >= 2))
}

/// The same polynomial for channels that count from 1, not from `first`.
fn shifted(energy: Vec<f64>, first: f64) -> Vec<f64> {
    let away = first - 1.0;
    let mut result = vec![0.0; energy.len()];
    for coefficient in energy.iter().rev() {
        for k in (1..result.len()).rev() {
            result[k] = result[k] * away + result[k - 1];
        }
        result[0] = result[0] * away + coefficient;
    }
    result
}

/// `mm/dd/yyyy hh:mm:ss`, also written with dashes.
fn date(text: &str) -> Option<Datetime> {
    let (date, clock) = text.split_once(char::is_whitespace)?;
    let mut date = date.split(['/', '-']).map(|part| part.parse().ok());
    let (month, day, year) = (date.next()??, date.next()??, date.next()??);
    let mut clock = clock.trim().split(':').map(|part| part.parse().ok());
    let clock = [
        clock.next()??,
        clock.next()??,
        clock.next().flatten().unwrap_or(0),
    ];
    datetime([year, month, day], clock)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn channels_count_from_one_whatever_the_file_calls_the_first() {
        let text = "$SPEC_ID:\r\nfoil\r\n$DATE_MEA:\r\n03/02/2026 12:34:56\r\n$MEAS_TIM:\r\n\
                    100 105\r\n$DATA:\r\n0 4\r\n1\r\n2\r\n30\r\n4\r\n5\r\n$MCA_CAL:\r\n3\r\n\
                    1.0 0.5 0.01 keV\r\n";
        let file = read(text).unwrap();
        assert_eq!(file.started.unwrap().to_string(), "2026-03-02T12:34:56");
        assert_eq!([file.live, file.real], [Some(100.0), Some(105.0)]);
        let Content::Spectrum(spectrum) = file.content else {
            panic!("an SPE file holds a spectrum");
        };
        assert_eq!(spectrum.slice(3, 3), [30.0]);
        // Channel 2 of the file, at 1 + 0.5 · 2 + 0.01 · 4 keV.
        assert!((file.scale.unwrap().channel(2.04) - 3.0).abs() < 1e-9);
    }
}
