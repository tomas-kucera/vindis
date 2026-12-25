//! A day of the calendar.

use std::fmt;
use std::time::{SystemTime, UNIX_EPOCH};

/// The first day that can be written, less one: 1 January 2020 is number 1.
const START: i64 = 18_261;

/// A day, counted from the end of 2019; up to the year 2199.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Day(u16);

impl Day {
    /// `None` if there is no such day, or it is out of range. May be used in constants.
    pub const fn new(year: i64, month: i64, day: i64) -> Option<Self> {
        if year < 2020 || year > 2198 || month < 1 || month > 12 || day < 1 {
            return None;
        }
        let long = match month {
            2 if year % 4 == 0 && (year % 100 != 0 || year % 400 == 0) => 29,
            2 => 28,
            4 | 6 | 9 | 11 => 30,
            _ => 31,
        };
        if day > long {
            return None;
        }
        // Years start in March, so that the odd day comes last.
        let (y, m) = if month > 2 {
            (year, month - 3)
        } else {
            (year - 1, month + 9)
        };
        let days = 365 * y + y / 4 - y / 100 + y / 400 + (153 * m + 2) / 5 + day - 1 - 719_468;
        Some(Self((days - START) as u16))
    }

    #[cfg(feature = "sign")]
    pub(crate) const fn number(self) -> u16 {
        self.0
    }

    pub(crate) const fn from_number(number: u16) -> Self {
        Self(number)
    }

    /// Today, in world time.
    pub fn today() -> Self {
        let since = SystemTime::now().duration_since(UNIX_EPOCH);
        let days = since.map_or(0, |s| s.as_secs() / 86_400) as i64 - START;
        Self(days.clamp(1, i64::from(u16::MAX)) as u16)
    }

    pub fn after(self, days: u16) -> Self {
        Self(self.0.saturating_add(days))
    }

    /// How many days `later` is after this one; 0 if it is not.
    pub fn until(self, later: Self) -> u16 {
        later.0.saturating_sub(self.0)
    }

    /// The same day a year later; 28 February for the 29th.
    pub fn next_year(self) -> Self {
        let (y, m, d) = self.parts();
        Self::new(y + 1, m, d)
            .or_else(|| Self::new(y + 1, m, d - 1))
            .unwrap_or(self)
    }

    fn parts(self) -> (i64, i64, i64) {
        let days = i64::from(self.0) + START + 719_468;
        let era = days / 146_097;
        let of_era = days % 146_097;
        let y = (of_era - of_era / 1460 + of_era / 36_524 - of_era / 146_096) / 365;
        let of_year = of_era - (365 * y + y / 4 - y / 100);
        let m = (5 * of_year + 2) / 153;
        let day = of_year - (153 * m + 2) / 5 + 1;
        let month = if m < 10 { m + 3 } else { m - 9 };
        (y + era * 400 + i64::from(month <= 2), month, day)
    }

    /// Reads `2027-01-05`.
    pub fn read(text: &str) -> Option<Self> {
        let mut parts = text.trim().splitn(3, '-').map(|p| p.parse().ok());
        Self::new(parts.next()??, parts.next()??, parts.next()??)
    }
}

/// Written as `2027-01-05`.
impl fmt::Display for Day {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (y, m, d) = self.parts();
        write!(f, "{y:04}-{m:02}-{d:02}")
    }
}

#[cfg(test)]
mod tests {
    use super::Day;

    #[test]
    fn days_are_counted_and_written() {
        let first = Day::new(2020, 1, 1).unwrap();
        assert_eq!(first, Day::from_number(1));
        let mut day = first;
        for _ in 0..60_000 {
            let text = day.to_string();
            assert_eq!(Day::read(&text), Some(day), "{text}");
            day = day.after(1);
        }
        assert_eq!(first.after(366).to_string(), "2021-01-01");
        assert!(Day::today() > Day::new(2026, 12, 1).unwrap());
    }

    #[test]
    fn what_is_no_day_is_refused() {
        for text in [
            "",
            "2027",
            "2027-02-29",
            "2027-13-01",
            "2027-04-31",
            "2019-12-31",
            "a-b-c",
            "2027-1-0",
        ] {
            assert_eq!(Day::read(text), None, "{text}");
        }
        assert!(Day::read("2028-02-29").is_some());
    }

    #[test]
    fn a_year_later() {
        let year = |text| Day::read(text).unwrap().next_year().to_string();
        assert_eq!(year("2027-01-05"), "2028-01-05");
        assert_eq!(year("2028-02-29"), "2029-02-28");
    }
}
