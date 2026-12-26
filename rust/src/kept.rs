//! What an app keeps between starts, and the check that uses it. See `GUIDE.md`.

use std::fmt;

use crate::{Day, Error, Licence, ListError, Product, RefusedList, Standing, name_of, number_of};

const HEADER: &str = "Vindis kept 1";
/// The line after which the kept list follows, as it was fetched.
const LIST: &str = "list:";

/// What an app saves between starts, beside the pasted key: written with `to_string`, read with
/// `read`. It holds nothing secret.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Kept {
    /// The latest day seen, so that a clock set back does not help.
    latest: Option<Day>,
    /// Licences found on a list, and the day each first was.
    listed: Vec<(u64, Day)>,
    /// The last list taken; empty for none.
    list: String,
}

/// A licence the app accepts.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Checked {
    pub licence: Licence,
    /// The day to judge it by, such as with `Licence::opens`: never before one seen earlier.
    pub today: Day,
    /// The licence is revoked and stops on this day; the app says so.
    pub stops: Option<Day>,
}

impl Kept {
    /// Reads what `to_string` wrote. Anything else gives an empty one, as at the first start.
    pub fn read(text: &str) -> Self {
        let mut kept = Self::default();
        let mut lines = text.split_inclusive('\n');
        if lines.next().map(str::trim_end) != Some(HEADER) {
            return kept;
        }
        for line in lines.by_ref() {
            let line = line.trim_end();
            if line == LIST {
                kept.list = lines.collect();
                break;
            }
            if let Some(day) = line.strip_prefix("latest: ") {
                kept.latest = Day::read(day);
            } else if let Some((number, day)) = line
                .strip_prefix("listed: ")
                .and_then(|rest| rest.split_once(' '))
                && let (Some(number), Some(day)) = (number_of(number), Day::read(day))
            {
                kept.listed.push((number, day));
            }
        }
        kept
    }
}

impl fmt::Display for Kept {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "{HEADER}")?;
        if let Some(day) = self.latest {
            writeln!(f, "latest: {day}")?;
        }
        for (number, day) in &self.listed {
            writeln!(f, "listed: {} {day}", name_of(*number))?;
        }
        if !self.list.is_empty() {
            write!(f, "{LIST}\n{}", self.list)?;
        }
        Ok(())
    }
}

impl Product<'_> {
    fn kept_list(&self, kept: &Kept, list_keys: &[(u8, [u8; 32])]) -> Option<RefusedList> {
        self.read_list(&kept.list, list_keys).ok()
    }

    /// Keeps a fetched list of revoked licences if it is genuine and not older than the one kept.
    /// `true` if it was taken. If fetching fails, call nothing: the app carries on.
    pub fn take_list(
        &self,
        kept: &mut Kept,
        fetched: &str,
        list_keys: &[(u8, [u8; 32])],
    ) -> Result<bool, ListError> {
        let new = self.read_list(fetched, list_keys)?;
        let older = self
            .kept_list(kept, list_keys)
            .is_some_and(|old| new.number < old.number);
        if !older {
            kept.list = fetched.to_owned();
        }
        Ok(!older)
    }

    /// What an app asks at each start, and after taking a list: is this key good now? Pass
    /// `Day::today()`, and save `kept` afterwards, also after an error.
    ///
    /// A revoked licence is accepted for `WARNING_DAYS` from the day it is first found on a list,
    /// with `stops` set, and after that is `Error::Refused`.
    pub fn check(
        &self,
        kept: &mut Kept,
        pasted: &str,
        list_keys: &[(u8, [u8; 32])],
        today: Day,
    ) -> Result<Checked, Error> {
        let today = kept.latest.map_or(today, |latest| latest.max(today));
        kept.latest = Some(today);
        let licence = self.read(pasted)?;
        let mut stops = None;
        if let Some(list) = self.kept_list(kept, list_keys) {
            // Forgotten only once a list no longer holds it, so that another key pasted in
            // between does not start the warning anew.
            kept.listed.retain(|(number, _)| list.holds(*number));
            if list.holds(licence.number) {
                let seen = kept.listed.iter().find(|(n, _)| *n == licence.number);
                let first = match seen {
                    Some((_, day)) => *day,
                    None => {
                        kept.listed.push((licence.number, today));
                        today
                    }
                };
                match Standing::of(first, today) {
                    Standing::Warned { stops: day } => stops = Some(day),
                    Standing::Refused => return Err(Error::Refused),
                }
            }
        }
        Ok(Checked {
            licence,
            today,
            stops,
        })
    }
}
