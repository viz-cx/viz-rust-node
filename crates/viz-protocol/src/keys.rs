//! secp256k1 keys and the 65-byte recoverable signatures VIZ uses.

use crate::types::{Ripemd160, Sha256, TypeError, deserialize_fixed, from_hex, from_text, serialize_fixed};
use secp256k1::ecdsa::{RecoverableSignature, RecoveryId};
use secp256k1::{All, Message, Secp256k1, SecretKey};
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::fmt;
use std::str::FromStr;
use std::sync::LazyLock;

static CONTEXT: LazyLock<Secp256k1<All>> = LazyLock::new(Secp256k1::new);

const PREFIX: &str = "VIZ";

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum KeyError {
    #[error("key does not start with VIZ")]
    BadPrefix,
    #[error("key is not base58")]
    BadBase58,
    #[error("key checksum does not match")]
    BadChecksum,
    #[error("key has the wrong length")]
    BadLength,
    #[error("signature recovery byte is out of range")]
    BadRecoveryId,
    #[error("signature is not canonical")]
    NotCanonical,
    #[error("signature does not recover to a key")]
    InvalidSignature,
    #[error("private key is out of range")]
    InvalidKey,
}

fn from_base58<const N: usize>(text: &str) -> Result<[u8; N], KeyError> {
    let bytes = bs58::decode(text).into_vec().map_err(|_| KeyError::BadBase58)?;
    bytes.try_into().map_err(|_| KeyError::BadLength)
}

/// A compressed public key. Not checked to be a point on the curve: C++ stores any 33 bytes, and
/// all zeros means "no key".
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PublicKey(pub [u8; 33]);

impl Default for PublicKey {
    fn default() -> Self {
        PublicKey([0; 33])
    }
}

impl fmt::Display for PublicKey {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let checksum = Ripemd160::hash(&self.0);
        let bytes = [&self.0[..], &checksum.0[..4]].concat();
        write!(f, "{PREFIX}{}", bs58::encode(bytes).into_string())
    }
}

impl fmt::Debug for PublicKey {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        fmt::Display::fmt(self, f)
    }
}

impl FromStr for PublicKey {
    type Err = KeyError;
    fn from_str(text: &str) -> Result<Self, KeyError> {
        let bytes: [u8; 37] = from_base58(text.strip_prefix(PREFIX).ok_or(KeyError::BadPrefix)?)?;
        let key = PublicKey(std::array::from_fn(|i| bytes[i]));
        if Ripemd160::hash(&key.0).0[..4] == bytes[33..] { Ok(key) } else { Err(KeyError::BadChecksum) }
    }
}

impl Serialize for PublicKey {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serialize_fixed(&self.0, self, serializer)
    }
}

impl<'de> Deserialize<'de> for PublicKey {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        if deserializer.is_human_readable() {
            from_text(deserializer)
        } else {
            deserialize_fixed(deserializer).map(PublicKey)
        }
    }
}

#[derive(Clone)]
pub struct PrivateKey(SecretKey);

impl PrivateKey {
    /// Reads the base58 wallet import format: 0x80, 32 key bytes, 4 checksum bytes.
    pub fn from_wif(text: &str) -> Result<Self, KeyError> {
        let bytes: [u8; 37] = from_base58(text)?;
        let (body, checksum) = bytes.split_at(33);
        if Sha256::hash(&Sha256::hash(body).0).0[..4] != *checksum {
            return Err(KeyError::BadChecksum);
        }
        if body[0] != 0x80 {
            return Err(KeyError::BadPrefix);
        }
        let secret = std::array::from_fn(|i| body[i + 1]);
        SecretKey::from_byte_array(secret).map(PrivateKey).map_err(|_| KeyError::InvalidKey)
    }

    pub fn public_key(&self) -> PublicKey {
        PublicKey(self.0.public_key(&CONTEXT).serialize())
    }

    /// Signs with a deterministic nonce, moving to the next one until the result is canonical.
    pub fn sign(&self, digest: &Sha256) -> Signature {
        let message = Message::from_digest(digest.0);
        let mut counter = 0u64;
        loop {
            let mut nonce_data = [0; 32];
            nonce_data[..8].copy_from_slice(&counter.to_le_bytes());
            let signature = CONTEXT.sign_ecdsa_recoverable_with_noncedata(message, &self.0, &nonce_data);
            let (recovery_id, body) = signature.serialize_compact();
            let mut bytes = [0; 65];
            bytes[0] = 27 + 4 + i32::from(recovery_id) as u8;
            bytes[1..].copy_from_slice(&body);
            if Signature(bytes).is_canonical() {
                return Signature(bytes);
            }
            counter += 1;
        }
    }
}

impl fmt::Debug for PrivateKey {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str("PrivateKey(<redacted>)")
    }
}

/// A recovery byte (27 to 34), then r and s.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Signature(pub [u8; 65]);

impl Signature {
    /// fc's rule: r and s are positive, with no needless leading zero byte.
    pub fn is_canonical(&self) -> bool {
        let positive_and_short = |at: usize| {
            let (first, second) = (self.0[at], self.0[at + 1]);
            first & 0x80 == 0 && !(first == 0 && second & 0x80 == 0)
        };
        positive_and_short(1) && positive_and_short(33)
    }

    /// The key that made this signature over `digest`.
    pub fn recover(&self, digest: &Sha256) -> Result<PublicKey, KeyError> {
        if !(27..35).contains(&self.0[0]) {
            return Err(KeyError::BadRecoveryId);
        }
        if !self.is_canonical() {
            return Err(KeyError::NotCanonical);
        }
        let recovery_id =
            RecoveryId::try_from(i32::from((self.0[0] - 27) & 3)).map_err(|_| KeyError::BadRecoveryId)?;
        RecoverableSignature::from_compact(&self.0[1..], recovery_id)
            .and_then(|signature| CONTEXT.recover_ecdsa(Message::from_digest(digest.0), &signature))
            .map(|key| PublicKey(key.serialize()))
            .map_err(|_| KeyError::InvalidSignature)
    }
}

impl Default for Signature {
    fn default() -> Self {
        Signature([0; 65])
    }
}

impl fmt::Display for Signature {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(&hex::encode(self.0))
    }
}

impl fmt::Debug for Signature {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        fmt::Display::fmt(self, f)
    }
}

impl FromStr for Signature {
    type Err = TypeError;
    fn from_str(text: &str) -> Result<Self, TypeError> {
        from_hex(text).map(Signature)
    }
}

impl Serialize for Signature {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serialize_fixed(&self.0, self, serializer)
    }
}

impl<'de> Deserialize<'de> for Signature {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        if deserializer.is_human_readable() {
            from_text(deserializer)
        } else {
            deserialize_fixed(deserializer).map(Signature)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::raw::{from_bytes, to_bytes};

    /// The well-known graphene test key.
    const WIF: &str = "5KQwrPbwdL6PhXujxW37FSSQZ1JiwsST4cqQzDeyXtP79zkvFD3";
    const PUBLIC: &str = "VIZ6MRyAjQq8ud7hVNYcfnVPJqcVpscN5So8BhtHuGYqET5GDW5CV";

    fn key() -> PrivateKey {
        PrivateKey::from_wif(WIF).unwrap()
    }

    #[test]
    fn wif_to_public() {
        assert_eq!(key().public_key().to_string(), PUBLIC);
        assert_eq!(PrivateKey::from_wif(&WIF.replace('Q', "R")).unwrap_err(), KeyError::BadChecksum);
        assert_eq!(PrivateKey::from_wif("5KQ").unwrap_err(), KeyError::BadLength);
        assert_eq!(PrivateKey::from_wif("0").unwrap_err(), KeyError::BadBase58);
    }

    #[test]
    fn public_key_text_and_bytes() {
        let public: PublicKey = PUBLIC.parse().unwrap();
        assert_eq!(public, key().public_key());
        assert_eq!(to_bytes(&public), public.0);
        assert_eq!(from_bytes::<PublicKey>(&public.0).unwrap(), public);
        assert_eq!(serde_json::to_string(&public).unwrap(), format!("\"{PUBLIC}\""));
        assert_eq!(serde_json::from_str::<PublicKey>(&format!("\"{PUBLIC}\"")).unwrap(), public);
        assert_eq!(PUBLIC.replace("VIZ", "STM").parse::<PublicKey>(), Err(KeyError::BadPrefix));
        assert_eq!(PUBLIC.replace("CV", "CW").parse::<PublicKey>(), Err(KeyError::BadChecksum));
    }

    #[test]
    fn every_signature_is_canonical_and_recovers() {
        let key = key();
        for i in 0..1000u32 {
            let digest = Sha256::hash(&i.to_le_bytes());
            let signature = key.sign(&digest);
            assert!(signature.is_canonical());
            assert_eq!(signature.recover(&digest), Ok(key.public_key()));
        }
    }

    #[test]
    fn signature_text_and_bytes() {
        let signature = key().sign(&Sha256::hash(b"x"));
        assert_eq!(from_bytes::<Signature>(&to_bytes(&signature)).unwrap(), signature);
        assert_eq!(to_bytes(&signature).len(), 65);
        let json = serde_json::to_string(&signature).unwrap();
        assert_eq!(json, format!("\"{}\"", hex::encode(signature.0)));
        assert_eq!(serde_json::from_str::<Signature>(&json).unwrap(), signature);
    }

    #[test]
    fn bad_signatures_are_errors() {
        let digest = Sha256::hash(b"x");
        let good = key().sign(&digest);
        for byte in [0, 26, 35, 255] {
            let mut bad = good;
            bad.0[0] = byte;
            assert_eq!(bad.recover(&digest), Err(KeyError::BadRecoveryId));
        }
        let mut bad = good;
        bad.0[1] |= 0x80;
        assert_eq!(bad.recover(&digest), Err(KeyError::NotCanonical));
        assert!(Signature([0; 65]).recover(&Sha256([0; 32])).is_err());
        // Well-formed, but for about half of all r values there is no such curve point.
        let results: Vec<_> = (0..32)
            .map(|r| {
                let mut made_up = Signature([1; 65]);
                (made_up.0[0], made_up.0[32]) = (31, r);
                made_up.recover(&digest)
            })
            .collect();
        assert!(results.contains(&Err(KeyError::InvalidSignature)));
    }

    #[test]
    fn debug_does_not_leak() {
        assert_eq!(format!("{:?}", key()), "PrivateKey(<redacted>)");
    }
}
