//! Hex, base32, and the small lists an app keeps beside its code.

pub fn to_hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// Exactly 32 bytes written in hex.
pub fn from_hex(text: &str) -> Option<[u8; 32]> {
    if text.len() != 64 || !text.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let mut out = [0; 32];
    for (n, byte) in out.iter_mut().enumerate() {
        *byte = u8::from_str_radix(&text[n * 2..n * 2 + 2], 16).ok()?;
    }
    Some(out)
}

/// A licence number as people see it, such as `0A3F-92C1-77E0`.
pub fn name_of(number: u64) -> String {
    let hex = format!("{number:012X}");
    format!("{}-{}-{}", &hex[..4], &hex[4..8], &hex[8..])
}

/// Reads a licence number written by `name_of`.
pub fn number_of(name: &str) -> Option<u64> {
    let hex: String = name.chars().filter(|c| *c != '-').collect();
    (hex.len() == 12 && hex.bytes().all(|b| b.is_ascii_hexdigit()))
        .then(|| u64::from_str_radix(&hex, 16).ok())?
}

fn lines(text: &str) -> impl Iterator<Item = &str> {
    text.lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
}

/// Reads a list of public keys, one per line: number, public key in hex.
/// `None` if any line is not right.
pub fn read_keys(text: &str) -> Option<Vec<(u8, [u8; 32])>> {
    lines(text)
        .map(|line| {
            let (number, hex) = line.split_once(' ')?;
            Some((number.parse().ok()?, from_hex(hex.trim())?))
        })
        .collect()
}

/// Reads a list of refused licences, one licence number per line. `None` if any line is not right.
pub fn read_refused(text: &str) -> Option<Vec<u64>> {
    lines(text).map(number_of).collect()
}

const LETTERS: &[u8; 32] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ234567";

#[cfg(feature = "sign")]
pub(crate) fn to_base32(bytes: &[u8]) -> String {
    let mut out = String::new();
    let (mut held, mut bits) = (0u32, 0);
    for byte in bytes {
        held = held << 8 | u32::from(*byte);
        bits += 8;
        while bits >= 5 {
            bits -= 5;
            out.push(LETTERS[(held >> bits & 31) as usize] as char);
        }
        held &= (1 << bits) - 1;
    }
    if bits > 0 {
        out.push(LETTERS[(held << (5 - bits) & 31) as usize] as char);
    }
    out
}

/// The bytes, and whether the text is the one way to write them: no spare letter, unused bits zero.
/// A key that was cut off is often not, and must still be told apart by its length.
pub(crate) fn from_base32(text: &str) -> Option<(Vec<u8>, bool)> {
    let mut out = Vec::new();
    let (mut held, mut bits) = (0u32, 0);
    for letter in text.bytes() {
        let value = LETTERS.iter().position(|l| *l == letter)?;
        held = held << 5 | value as u32;
        bits += 5;
        if bits >= 8 {
            bits -= 8;
            out.push((held >> bits) as u8);
        }
        held &= (1 << bits) - 1;
    }
    Some((out, bits < 5 && held == 0))
}
