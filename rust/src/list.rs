//! The signed list of refused licences, which an app fetches. See `FORMAT.md`.

use std::fmt;

use ed25519_dalek::{Signature, VerifyingKey};

use crate::{Day, Product, number_of};

/// The first line, without its format number.
pub(crate) const HEADER: &str = "Vindis refused ";
/// How long an app warns before a refused licence stops.
pub const WARNING_DAYS: u16 = 14;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RefusedList {
    /// Rises with every list. An app never takes a lower one than it has.
    pub number: u64,
    pub issued: Day,
    pub refused: Vec<u64>,
}

impl RefusedList {
    pub fn holds(&self, licence: u64) -> bool {
        self.refused.contains(&licence)
    }
}

/// What has become of a licence that is on the list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Standing {
    /// Still works; the app says that it stops on this day.
    Warned {
        stops: Day,
    },
    Refused,
}

impl Standing {
    /// `first_seen` is the day the app first found its licence on a list, which the app keeps.
    pub fn of(first_seen: Day, today: Day) -> Self {
        let stops = first_seen.after(WARNING_DAYS);
        if today < stops {
            Self::Warned { stops }
        } else {
            Self::Refused
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ListError {
    /// Not a refused list at all.
    NotAList,
    /// Changed, cut off, or not signed for this product.
    Wrong,
    /// Made for a newer version of the app.
    Newer,
}

impl fmt::Display for ListError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::NotAList => "This is not a list of revoked licences.",
            Self::Wrong => "The list of revoked licences is not right.",
            Self::Newer => "The list of revoked licences needs a newer version.",
        })
    }
}

impl std::error::Error for ListError {}

pub(crate) fn purposed(id: &str, body: &str) -> Vec<u8> {
    [b"Vindis refused 1\0", id.as_bytes(), b"\0", body.as_bytes()].concat()
}

fn signature(hex: &str) -> Option<Signature> {
    if hex.len() != 128 || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let mut bytes = [0; 64];
    for (n, byte) in bytes.iter_mut().enumerate() {
        *byte = u8::from_str_radix(&hex[n * 2..n * 2 + 2], 16).ok()?;
    }
    Some(Signature::from_bytes(&bytes))
}

impl Product<'_> {
    /// Reads a list with the public keys for lists, which are not those for licences.
    pub fn read_list(&self, text: &str, keys: &[(u8, [u8; 32])]) -> Result<RefusedList, ListError> {
        let first = text.lines().next().unwrap_or_default();
        let format = first.strip_prefix(HEADER).ok_or(ListError::NotAList)?;
        match format.parse::<u32>() {
            Ok(1) => {}
            Ok(n) if n > 1 => return Err(ListError::Newer),
            _ => return Err(ListError::Wrong),
        }
        // Line ends may have been changed on the way; the signature is over plain ones.
        let lines: Vec<&str> = text.lines().collect();
        let (last, lines) = lines.split_last().ok_or(ListError::Wrong)?;
        let signature = last
            .strip_prefix("signature: ")
            .and_then(signature)
            .ok_or(ListError::Wrong)?;
        let body: String = lines.iter().flat_map(|line| [line, "\n"]).collect();
        let [_, key, number, day, refused @ ..] = lines else {
            return Err(ListError::Wrong);
        };
        let key: u8 = key
            .strip_prefix("key: ")
            .and_then(|k| k.parse().ok())
            .ok_or(ListError::Wrong)?;
        let (_, key) = keys.iter().find(|k| k.0 == key).ok_or(ListError::Newer)?;
        VerifyingKey::from_bytes(key)
            .map_err(|_| ListError::Wrong)?
            .verify_strict(&purposed(self.id, &body), &signature)
            .map_err(|_| ListError::Wrong)?;
        Ok(RefusedList {
            number: number
                .strip_prefix("list: ")
                .and_then(|n| n.parse().ok())
                .ok_or(ListError::Wrong)?,
            issued: day
                .strip_prefix("day: ")
                .and_then(Day::read)
                .ok_or(ListError::Wrong)?,
            refused: refused
                .iter()
                .map(|line| number_of(line).ok_or(ListError::Wrong))
                .collect::<Result<_, _>>()?,
        })
    }
}
