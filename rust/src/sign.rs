//! Writing and signing keys.

use ed25519_dalek::{Signer, SigningKey};

use crate::{
    Day, ENDS, FEATURE, FORMAT, HEAD, Licence, Product, RefusedList, SIGNATURE, feature_name, list,
    name_of, owner_name, purposed, text,
};

/// The number of the test key, which no real key may have.
pub const TEST_KEY: u8 = 255;
/// Secret of the test key, known to everyone. An app accepts its public half in test builds only.
pub const TEST_SECRET: [u8; 32] = *b"only for tests of Vindis, always";

/// The public half of a secret key.
pub fn public_of(secret: &[u8; 32]) -> [u8; 32] {
    SigningKey::from_bytes(secret).verifying_key().to_bytes()
}

impl Licence {
    fn payload(&self, key: u8) -> Result<Vec<u8>, String> {
        let owner = self.owner.trim();
        if !owner_name(owner) {
            return Err("The owner's name must have 1 to 120 bytes, on one line.".into());
        }
        if self.number >> 48 != 0 {
            return Err("The licence number is too big.".into());
        }
        let mut out = vec![FORMAT, 0, 0, key, self.kind];
        out.extend(&self.number.to_be_bytes()[2..]);
        out.extend(self.issued.number().to_be_bytes());
        out.extend(self.updates_until.map_or(0, Day::number).to_be_bytes());
        out.extend(self.people.max(1).to_be_bytes());
        out.push(owner.len() as u8);
        debug_assert_eq!(out.len(), HEAD);
        out.extend(owner.as_bytes());
        if let Some(ends) = self.ends {
            out.extend([ENDS, 2]);
            out.extend(ends.number().to_be_bytes());
        }
        for (at, grant) in self.features.iter().enumerate() {
            let name = grant.feature.as_str();
            if !feature_name(name) || self.features[..at].iter().any(|g| g.feature == name) {
                return Err(format!(
                    "Feature “{name}”: 1 to 40 of a–z, 0–9, dot, dash or underscore, once each."
                ));
            }
            out.extend([FEATURE, 2 + name.len() as u8]);
            out.extend(grant.ends.map_or(0, Day::number).to_be_bytes());
            out.extend(name.as_bytes());
        }
        let length = u16::try_from(out.len()).map_err(|_| "Too many features.")?;
        out[1..3].copy_from_slice(&length.to_be_bytes());
        Ok(out)
    }
}

impl Product<'_> {
    /// The key to send to the owner, signed with the signing key `number`.
    pub fn sign(&self, licence: &Licence, number: u8, secret: &[u8; 32]) -> Result<String, String> {
        let payload = licence.payload(number)?;
        self.seal(&payload, secret)
    }

    /// The list of refused licences as it is published, signed with the list key `key`.
    pub fn sign_list(&self, refused: &RefusedList, key: u8, secret: &[u8; 32]) -> String {
        let mut body = format!(
            "{}1\nkey: {key}\nlist: {}\nday: {}\n",
            list::HEADER,
            refused.number,
            refused.issued
        );
        for number in &refused.refused {
            body.push_str(&name_of(*number));
            body.push('\n');
        }
        let signature = SigningKey::from_bytes(secret).sign(&list::purposed(self.id, &body));
        format!("{body}signature: {}\n", text::to_hex(&signature.to_bytes()))
    }

    /// Signs a payload as it is. Only tests need this: to make keys no tool would.
    #[doc(hidden)]
    pub fn seal(&self, payload: &[u8], secret: &[u8; 32]) -> Result<String, String> {
        let mut bytes = payload.to_vec();
        let signature = SigningKey::from_bytes(secret).sign(&purposed(self.id, payload));
        bytes.extend(signature.to_bytes());
        debug_assert_eq!(bytes.len(), payload.len() + SIGNATURE);
        let mut out = self.prefix.to_owned();
        for (n, letter) in text::to_base32(&bytes).chars().enumerate() {
            if n % 8 == 0 {
                out.push('-');
            }
            out.push(letter);
        }
        Ok(out)
    }

    /// The payload of a licence, unsigned. For tests.
    #[doc(hidden)]
    pub fn payload_of(&self, licence: &Licence, number: u8) -> Result<Vec<u8>, String> {
        licence.payload(number)
    }
}
