//! Genie 2000 CNF, a binary format without a public description.
//! docs/formats.md has the layout this module relies on.

use super::{Content, CountFile, Format, datetime};
use crate::error::{Error, Result};
use crate::spectrum::{EnergyScale, Spectrum};

const FIRST_HEADER: usize = 0x70;
const HEADER_LENGTH: usize = 0x30;
const PARAMETERS: u32 = 0x0001_2000;
const CHANNELS: u32 = 0x0001_2005;
/// Seconds from the epoch of a CNF date, 17 November 1858, to 1970.
const EPOCH: i64 = 3_506_716_800;
/// A CNF time counts steps of 100 ns.
const STEPS: u64 = 10_000_000;

pub fn recognises(bytes: &[u8]) -> bool {
    Cnf(bytes).long(FIRST_HEADER) == Some(PARAMETERS)
}

pub fn read(bytes: &[u8]) -> Result<CountFile> {
    Cnf(bytes)
        .file()
        .ok_or_else(|| Error::new("the CNF file is incomplete, or of a layout that is not known"))
}

struct Cnf<'a>(&'a [u8]);

impl Cnf<'_> {
    fn bytes<const N: usize>(&self, at: usize) -> Option<[u8; N]> {
        self.0.get(at..at.checked_add(N)?)?.try_into().ok()
    }

    fn short(&self, at: usize) -> Option<usize> {
        self.bytes(at).map(|b| u16::from_le_bytes(b).into())
    }

    fn long(&self, at: usize) -> Option<u32> {
        self.bytes(at).map(u32::from_le_bytes)
    }

    fn steps(&self, at: usize) -> Option<u64> {
        self.bytes(at).map(u64::from_le_bytes)
    }

    /// A duration in seconds, stored as a negative number of steps.
    fn duration(&self, at: usize) -> Option<f64> {
        Some(self.steps(at)?.wrapping_neg() as f64 / STEPS as f64)
    }

    /// A PDP-11 number: its two words are swapped and its exponent is 2 higher.
    fn real(&self, at: usize) -> Option<f64> {
        let [a, b, c, d] = self.bytes(at)?;
        Some(f64::from(f32::from_le_bytes([c, d, a, b])) / 4.0)
    }

    /// Where the section of a kind begins.
    fn section(&self, kind: u32) -> Option<usize> {
        let mut header = FIRST_HEADER;
        loop {
            match self.long(header)? {
                0 => return None,
                found if found == kind => return self.long(header + 0x0a)?.try_into().ok(),
                _ => header += HEADER_LENGTH,
            }
        }
    }

    fn file(&self) -> Option<CountFile> {
        let section = self.section(PARAMETERS)?;
        let parameters = section + HEADER_LENGTH;
        let times = parameters + self.short(section + 0x24)?;
        let calibration = parameters + self.short(section + 0x22)?;

        let started = i64::try_from(self.steps(times + 1)? / STEPS).ok()? - EPOCH;
        let energy: Vec<f64> = (0..4)
            .map(|k| self.real(calibration + 0x44 + 4 * k))
            .collect::<Option<_>>()?;

        let channels = 256 * usize::from(self.bytes::<1>(parameters + 0x8a)?[0]);
        let data = self.section(CHANNELS)? + HEADER_LENGTH + 0x1d0;
        let counts = (0..channels)
            .map(|i| self.long(data + 4 * i).map(f64::from))
            .collect::<Option<Vec<f64>>>()?;
        Some(CountFile {
            format: Format::Cnf,
            started: civil(started),
            live: Some(self.duration(times + 0x11)?),
            real: Some(self.duration(times + 9)?),
            scale: EnergyScale::calibrated(energy, counts.len()).ok(),
            content: Content::Spectrum(Spectrum::new(counts)),
        })
    }
}

/// The date of some seconds since 1970.
fn civil(seconds: i64) -> Option<toml::value::Datetime> {
    let (days, clock) = (seconds.div_euclid(86_400), seconds.rem_euclid(86_400));
    // Years start in March, so that the leap day comes last.
    let days = days + 719_468;
    let era = days.div_euclid(146_097);
    let of_era = days.rem_euclid(146_097);
    let year = (of_era - of_era / 1460 + of_era / 36_524 - of_era / 146_096) / 365;
    let of_year = of_era - (365 * year + year / 4 - year / 100);
    let month = (5 * of_year + 2) / 153;
    let day = of_year - (153 * month + 2) / 5 + 1;
    let month = if month < 10 { month + 3 } else { month - 9 };
    let year = year + 400 * era + i64::from(month <= 2);
    datetime(
        [year, month, day],
        [clock / 3600, clock / 60 % 60, clock % 60],
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A file with the offsets of those that Genie writes, 256 channels long.
    fn file() -> Vec<u8> {
        let mut bytes = vec![0; 0x1800];
        let mut put = |at: usize, value: &[u8]| bytes[at..at + value.len()].copy_from_slice(value);
        put(0x70, &PARAMETERS.to_le_bytes());
        put(0x7a, &0x800_u32.to_le_bytes());
        put(0xa0, &CHANNELS.to_le_bytes());
        put(0xaa, &0x1000_u32.to_le_bytes());
        put(0x822, &0x100_u16.to_le_bytes());
        put(0x824, &0x200_u16.to_le_bytes());
        put(0x830 + 0x8a, &[1]);
        let started = (1_772_454_896 + EPOCH) as u64 * STEPS;
        put(0xa31, &started.to_le_bytes());
        put(0xa39, &(105 * STEPS).wrapping_neg().to_le_bytes());
        put(0xa41, &(1005 * STEPS / 10).wrapping_neg().to_le_bytes());
        // 0.5 keV per channel, as PDP-11 stores it.
        let [a, b, c, d] = 2.0_f32.to_le_bytes();
        put(0x930 + 0x48, &[c, d, a, b]);
        put(0x1000 + 0x30 + 0x1d0 + 4 * 99, &7_u32.to_le_bytes());
        bytes
    }

    #[test]
    fn a_file_brings_its_times_scale_and_counts() {
        let bytes = file();
        assert!(recognises(&bytes));
        let file = read(&bytes).unwrap();
        assert_eq!(file.started.unwrap().to_string(), "2026-03-02T12:34:56");
        assert_eq!([file.live, file.real], [Some(100.5), Some(105.0)]);
        assert!((file.scale.unwrap().channel(50.0) - 100.0).abs() < 1e-9);
        let Content::Spectrum(spectrum) = file.content else {
            panic!("a CNF file holds a spectrum");
        };
        assert_eq!(spectrum.channels(), 256);
        assert_eq!(spectrum.slice(100, 100), [7.0]);
    }

    #[test]
    fn a_file_that_is_cut_short_is_an_error() {
        assert!(read(&file()[..0x1300]).is_err());
    }
}
