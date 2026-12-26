//! Licence keys an app checks offline. Nothing here needs the internet or the time.
//! The format is in `FORMAT.md`.

mod day;
mod kept;
mod list;
#[cfg(feature = "sign")]
mod sign;
mod text;

use std::fmt;

use ed25519_dalek::{Signature, VerifyingKey};

pub use day::Day;
pub use kept::{Checked, Kept};
pub use list::{ListError, RefusedList, Standing, WARNING_DAYS};
#[cfg(feature = "sign")]
pub use sign::{TEST_KEY, TEST_SECRET, public_of};
pub use text::{from_hex, name_of, number_of, read_keys, read_refused, to_hex};

const FORMAT: u8 = 1;
/// Bytes of the payload before the owner's name.
const HEAD: usize = 18;
const SIGNATURE: usize = 64;
const ENDS: u8 = 1;
const FEATURE: u8 = 2;
/// Fields from this tag on may be skipped by a reader that does not know them.
const OPTIONAL: u8 = 128;
/// The longest name of an owner, in bytes.
pub const LONGEST_OWNER: usize = 120;
/// The longest name of a feature, in bytes.
pub const LONGEST_FEATURE: usize = 40;

/// What an app knows of itself.
#[derive(Clone, Copy, Debug)]
pub struct Product<'a> {
    /// Signed with every key, such as `cursoris`.
    pub id: &'a str,
    /// What its keys start with, capital letters and digits, such as `CURSORIS`.
    pub prefix: &'a str,
    /// The public keys it accepts, by number.
    pub keys: &'a [(u8, [u8; 32])],
    /// Licence numbers it no longer accepts.
    pub refused: &'a [u64],
}

/// A feature granted by name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Grant {
    pub feature: String,
    /// The last day it is granted; `None` for as long as the licence.
    pub ends: Option<Day>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Licence {
    /// What it means is the product's to say.
    pub kind: u8,
    /// Names the licence, such as in the list of refused ones. At most 48 bits.
    pub number: u64,
    pub issued: Day,
    /// Features that came out up to this day are covered; `None` for all.
    pub updates_until: Option<Day>,
    /// The last day the licence is valid; `None` for good.
    pub ends: Option<Day>,
    pub people: u16,
    pub owner: String,
    pub features: Vec<Grant>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    /// Not a key of this product.
    NotAKey,
    /// Shorter than it says it is.
    NotWhole,
    /// Changed, or not signed for this product.
    Wrong,
    /// Made for a newer version of the app.
    Newer,
    /// On the list of refused licences.
    Refused,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::NotAKey => "This is not a licence key of this product.",
            Self::NotWhole => "A part of the key is missing. Copy all of it, up to its last line.",
            Self::Wrong => "The key is not right: something in it was changed. Copy it again.",
            Self::Newer => "This key needs a newer version.",
            Self::Refused => "This licence is no longer valid.",
        })
    }
}

impl std::error::Error for Error {}

fn purposed(id: &str, payload: &[u8]) -> Vec<u8> {
    [b"Vindis licence 1\0", id.as_bytes(), b"\0", payload].concat()
}

fn feature_name(name: &str) -> bool {
    (1..=LONGEST_FEATURE).contains(&name.len())
        && name
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b"._-".contains(&b))
}

fn owner_name(name: &str) -> bool {
    (1..=LONGEST_OWNER).contains(&name.len()) && !name.contains(char::is_control)
}

fn day_at(bytes: &[u8], at: usize) -> Option<Day> {
    let number = u16::from_be_bytes([bytes[at], bytes[at + 1]]);
    (number != 0).then(|| Day::from_number(number))
}

impl Product<'_> {
    /// Reads a key as it was pasted: spaces, line breaks and dashes do not matter, nor does case.
    pub fn read(&self, text: &str) -> Result<Licence, Error> {
        let letters: String = text
            .chars()
            .filter(char::is_ascii_alphanumeric)
            .map(|c| c.to_ascii_uppercase())
            .collect();
        let letters = letters.strip_prefix(self.prefix).ok_or(Error::NotAKey)?;
        let (bytes, exact) = text::from_base32(letters).ok_or(Error::Wrong)?;
        let format = *bytes.first().ok_or(Error::NotWhole)?;
        if format != FORMAT {
            return Err(if format > FORMAT {
                Error::Newer
            } else {
                Error::Wrong
            });
        }
        let [_, high, low, ..] = bytes[..] else {
            return Err(Error::NotWhole);
        };
        let length = usize::from(u16::from_be_bytes([high, low]));
        match bytes.len().cmp(&(length + SIGNATURE)) {
            std::cmp::Ordering::Less => return Err(Error::NotWhole),
            std::cmp::Ordering::Greater => return Err(Error::Wrong),
            std::cmp::Ordering::Equal => {}
        }
        if !exact || length < HEAD {
            return Err(Error::Wrong);
        }
        let (payload, signature) = bytes.split_at(length);
        // A signing key made after this version came out is not known here.
        let (_, key) = self
            .keys
            .iter()
            .find(|k| k.0 == payload[3])
            .ok_or(Error::Newer)?;
        let key = VerifyingKey::from_bytes(key).map_err(|_| Error::Wrong)?;
        let signature = Signature::from_slice(signature).map_err(|_| Error::Wrong)?;
        key.verify_strict(&purposed(self.id, payload), &signature)
            .map_err(|_| Error::Wrong)?;
        let licence = parse(payload)?;
        if self.refused.contains(&licence.number) {
            return Err(Error::Refused);
        }
        Ok(licence)
    }
}

/// What a payload says, once its signature is checked.
fn parse(payload: &[u8]) -> Result<Licence, Error> {
    let end = HEAD + usize::from(payload[HEAD - 1]);
    let owner = payload.get(HEAD..end).ok_or(Error::Wrong)?;
    let owner = std::str::from_utf8(owner).map_err(|_| Error::Wrong)?;
    if !owner_name(owner) {
        return Err(Error::Wrong);
    }
    let mut number = [0; 8];
    number[2..].copy_from_slice(&payload[5..11]);
    let mut licence = Licence {
        kind: payload[4],
        number: u64::from_be_bytes(number),
        issued: day_at(payload, 11).ok_or(Error::Wrong)?,
        updates_until: day_at(payload, 13),
        ends: None,
        people: u16::from_be_bytes([payload[15], payload[16]]),
        owner: owner.into(),
        features: Vec::new(),
    };
    let mut rest = &payload[end..];
    while !rest.is_empty() {
        let [tag, length, after @ ..] = rest else {
            return Err(Error::Wrong);
        };
        let (value, next) = after
            .split_at_checked(usize::from(*length))
            .ok_or(Error::Wrong)?;
        match *tag {
            ENDS if value.len() == 2 && licence.ends.is_none() => {
                licence.ends = Some(day_at(value, 0).ok_or(Error::Wrong)?);
            }
            FEATURE if value.len() > 2 => {
                let name = std::str::from_utf8(&value[2..]).map_err(|_| Error::Wrong)?;
                if !feature_name(name) || licence.features.iter().any(|g| g.feature == name) {
                    return Err(Error::Wrong);
                }
                licence.features.push(Grant {
                    feature: name.into(),
                    ends: day_at(value, 0),
                });
            }
            ENDS | FEATURE => return Err(Error::Wrong),
            unknown if unknown < OPTIONAL => return Err(Error::Newer),
            _ => {}
        }
        rest = next;
    }
    Ok(licence)
}

impl Licence {
    /// The licence number as people see it.
    pub fn name(&self) -> String {
        name_of(self.number)
    }

    pub fn valid_on(&self, today: Day) -> bool {
        self.ends.is_none_or(|ends| today <= ends)
    }

    /// Whether a feature that came out on `released` is covered by the date of updates.
    pub fn covers(&self, released: Day) -> bool {
        self.updates_until.is_none_or(|until| released <= until)
    }

    /// Whether a feature is granted by name on this day.
    pub fn grants(&self, feature: &str, today: Day) -> bool {
        self.features
            .iter()
            .any(|g| g.feature == feature && g.ends.is_none_or(|ends| today <= ends))
    }

    /// The usual rule: the licence is valid, and the feature is covered or granted.
    pub fn opens(&self, feature: &str, released: Day, today: Day) -> bool {
        self.valid_on(today) && (self.covers(released) || self.grants(feature, today))
    }
}
