//! Seconds between the dates of an input file.

use toml::value::{Datetime, Offset};

use crate::error::{Error, Result};

/// A date read as seconds since 1970, in UTC when the file gave an offset.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Moment {
    seconds: f64,
    has_offset: bool,
}

impl Moment {
    /// A date without a time is its midnight.
    pub fn new(datetime: &Datetime) -> Result<Self> {
        let Some(date) = datetime.date else {
            return Err(Error::new(format!("`{datetime}` has no date")));
        };
        let days = days_since_1970(date.year.into(), date.month.into(), date.day.into());
        let clock = datetime.time.map_or(0.0, |time| {
            f64::from(time.hour) * 3600.0
                + f64::from(time.minute) * 60.0
                + f64::from(time.second.unwrap_or(0))
                + f64::from(time.nanosecond.unwrap_or(0)) * 1e-9
        });
        let offset_minutes = match datetime.offset {
            Some(Offset::Custom { minutes }) => f64::from(minutes),
            Some(Offset::Z) | None => 0.0,
        };
        Ok(Self {
            seconds: days as f64 * 86_400.0 + clock - offset_minutes * 60.0,
            has_offset: datetime.offset.is_some(),
        })
    }

    pub fn since(self, earlier: Self) -> Result<f64> {
        if self.has_offset != earlier.has_offset {
            return Err(Error::new(
                "one date has a UTC offset and another has none; write it on all or on none",
            ));
        }
        Ok(self.seconds - earlier.seconds)
    }
}

/// Days in the Gregorian calendar, with the year starting in March so that
/// the leap day comes last.
fn days_since_1970(year: i64, month: i64, day: i64) -> i64 {
    let year = if month <= 2 { year - 1 } else { year };
    let months = (month + 9) % 12;
    let day_of_year = (153 * months + 2) / 5 + day - 1;
    365 * year + year.div_euclid(4) - year.div_euclid(100) + year.div_euclid(400) + day_of_year
        - 719_468
}

#[cfg(test)]
mod tests {
    use super::*;

    fn moment(text: &str) -> Moment {
        Moment::new(&text.parse().unwrap()).unwrap()
    }

    #[test]
    fn dates_count_leap_days_and_offsets() {
        let days = |a: &str, b: &str| moment(b).since(moment(a)).unwrap() / 86_400.0;
        assert_eq!(days("2018-02-06", "2026-10-15"), 3173.0);
        assert_eq!(days("2000-02-28", "2000-03-01"), 2.0);
        assert_eq!(
            days("2026-10-29T12:00:00-05:00", "2026-10-29T17:00:00Z"),
            0.0
        );
    }

    #[test]
    fn a_local_and_an_absolute_time_do_not_compare() {
        assert!(
            moment("2026-10-29T17:00:00Z")
                .since(moment("2026-10-29"))
                .is_err()
        );
    }
}
