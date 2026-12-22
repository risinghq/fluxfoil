//! The peak analysis report of Genie 2000, saved as text.

use toml::value::Datetime;

use super::{Area, Content, CountFile, Format, datetime};
use crate::error::{Error, Result};

pub fn recognises(text: &str) -> bool {
    text.contains("Net Peak") && text.contains("centroid")
}

pub fn read(text: &str) -> Result<CountFile> {
    let quoted = after(text, "Errors quoted at")
        .and_then(|rest| rest.split_whitespace().next()?.parse::<f64>().ok())
        .filter(|sigmas| *sigmas > 0.0)
        .unwrap_or(1.0);
    let areas: Vec<Area> = text
        .lines()
        .filter_map(peak)
        .map(|area| Area {
            net_sigma: area.net_sigma / quoted,
            ..area
        })
        .collect();
    if areas.is_empty() {
        return Err(Error::new("the report has no table of peaks"));
    }
    let seconds = |name: &str| {
        let value = after(text, name)?.trim_start_matches([' ', ':']);
        value.split_whitespace().next()?.parse().ok()
    };
    Ok(CountFile {
        format: Format::Report,
        started: started(text),
        live: seconds("Live Time"),
        real: seconds("Real Time"),
        scale: None,
        content: Content::Areas(areas),
    })
}

/// The rest of the line that holds `name`.
fn after<'a>(text: &'a str, name: &str) -> Option<&'a str> {
    text.lines()
        .find_map(|line| line.split_once(name))
        .map(|(_, rest)| rest)
}

/// A row: an optional mark, the number, first and last channel with a dash
/// between them, centroid, energy, FWHM, net area, its uncertainty and the
/// continuum.
fn peak(line: &str) -> Option<Area> {
    let row = line.trim_start().trim_start_matches(['F', 'M', 'm']);
    let (start, rest) = row.split_once('-')?;
    let start: Vec<usize> = whole(start.split_whitespace())?;
    let numbers: Vec<f64> = whole(rest.split_whitespace())?;
    let ([_, _], [_, _, energy_kev, _, net, net_sigma, _]) = (&start[..], &numbers[..]) else {
        return None;
    };
    Some(Area {
        energy_kev: *energy_kev,
        net: *net,
        net_sigma: *net_sigma,
    })
}

fn whole<'a, T: std::str::FromStr>(words: impl Iterator<Item = &'a str>) -> Option<Vec<T>> {
    words.map(|word| word.parse().ok()).collect()
}

/// Genie writes dates in the order of the computer's region. The start is read
/// when some date of the report can only have one order.
fn started(text: &str) -> Option<Datetime> {
    let dates = || text.split_whitespace().filter_map(slashed);
    let day_first = dates().any(|[first, _, _]| first > 12);
    let month_first = dates().any(|[_, second, _]| second > 12);
    if day_first == month_first {
        return None;
    }
    let line = after(text, "Acquisition Started")?.trim_start_matches([' ', ':']);
    let mut words = line.split_whitespace();
    let [first, second, year] = slashed(words.next()?)?;
    let clock: Vec<i64> = whole(words.next()?.split(':'))?;
    let &[hour, minute, second_of_minute] = &clock[..] else {
        return None;
    };
    let hour = match words.next() {
        Some("AM") => hour % 12,
        Some("PM") => hour % 12 + 12,
        _ => hour,
    };
    let (day, month) = if day_first {
        (first, second)
    } else {
        (second, first)
    };
    datetime([year, month, day], [hour, minute, second_of_minute])
}

fn slashed(word: &str) -> Option<[i64; 3]> {
    whole(word.split('/'))?.try_into().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    const REPORT: &str = "
Report Generated On                  : 04/12/2026 08:08:25 AM
Acquisition Started                  : 03/12/2026 01:21:49 PM
Live Time                            :      4960.1 seconds
Real Time                            :      5000.0 seconds
Energy Calibration Used Done On      : 26/11/2026

    Peak ROI ROI        Peak     Energy     FWHM Net Peak    Net Area   Continuum
     No. start end    centroid    (keV)     (keV) Area       Uncert.     Counts

F    1   1163- 1169   1165.72     582.94    1.29        183.74    46.47           2128.17
 M  12    815- 842     823.88   411.02   1.40   15882.89   143.12    6099.17
 m  13    815- 842     833.73   415.93   1.40     -17.51    62.24    5343.02

Errors quoted at   2.000 sigma
";

    #[test]
    fn a_report_gives_areas_with_one_standard_uncertainty() {
        let file = read(REPORT).unwrap();
        let Content::Areas(areas) = file.content else {
            panic!("a report holds areas");
        };
        assert_eq!(areas.len(), 3);
        assert_eq!(
            areas[1],
            Area {
                energy_kev: 411.02,
                net: 15882.89,
                net_sigma: 71.56
            }
        );
        assert_eq!([file.live, file.real], [Some(4960.1), Some(5000.0)]);
        assert_eq!(file.started.unwrap().to_string(), "2026-12-03T13:21:49");
    }

    #[test]
    fn a_date_of_two_readings_is_left_open() {
        let vague = REPORT.replace("26/11/2026", "06/11/2026");
        assert!(read(&vague).unwrap().started.is_none());
    }
}
