//! The odd JSON forms fc gives to the types of the chain objects.

use serde::de::{DeserializeOwned, Error, Visitor};
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use serde_json::value::RawValue;
use std::fmt;

/// C++ `shared_string`: text as it is stored, any bytes.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct StateString(pub Vec<u8>);

impl Serialize for StateString {
    // shortcut: a non-UTF-8 state string cannot be written (serde_json only writes str); export
    // fails instead of corrupting. Upgrade to a byte-exact JSON writer if stage 3 finds an
    // evaluator that stores unvalidated strings.
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(std::str::from_utf8(&self.0).map_err(serde::ser::Error::custom)?)
    }
}

impl<'de> Deserialize<'de> for StateString {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct BytesVisitor;
        impl Visitor<'_> for BytesVisitor {
            type Value = StateString;
            fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
                f.write_str("a string")
            }
            fn visit_bytes<E: Error>(self, bytes: &[u8]) -> Result<StateString, E> {
                Ok(StateString(bytes.to_vec()))
            }
        }
        // serde_json checks UTF-8 for `str` only.
        deserializer.deserialize_bytes(BytesVisitor)
    }
}

/// C++ `vector<char>`: hex.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct HexBytes(pub Vec<u8>);

impl Serialize for HexBytes {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&hex::encode(&self.0))
    }
}

impl<'de> Deserialize<'de> for HexBytes {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        hex::decode(String::deserialize(deserializer)?).map(HexBytes).map_err(D::Error::custom)
    }
}

/// `fc::uint128`: always a decimal string.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct U128(pub u128);

impl Serialize for U128 {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_str(&self.0)
    }
}

impl<'de> Deserialize<'de> for U128 {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        String::deserialize(deserializer)?.parse().map(U128).map_err(D::Error::custom)
    }
}

/// `fc::array` of anything is the hex of its memory, here `N` slots of `SIZE` bytes.
fn slots<'de, const SIZE: usize, const N: usize, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<[[u8; SIZE]; N], D::Error> {
    let mut slots = [[0; SIZE]; N];
    hex::decode_to_slice(String::deserialize(deserializer)?, slots.as_flattened_mut())
        .map_err(D::Error::custom)?;
    Ok(slots)
}

/// `fc::array<account_name_type, N>`: raw 32-byte slots, names padded with NULs, not validated.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NameArray<const N: usize>(pub [[u8; 32]; N]);

impl<const N: usize> Serialize for NameArray<N> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&hex::encode(self.0.as_flattened()))
    }
}

impl<'de, const N: usize> Deserialize<'de> for NameArray<N> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        slots(deserializer).map(NameArray)
    }
}

/// `fc::array<share_type, N>`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ShareArray<const N: usize>(pub [i64; N]);

impl<const N: usize> Serialize for ShareArray<N> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&hex::encode(self.0.map(i64::to_le_bytes).as_flattened()))
    }
}

impl<'de, const N: usize> Deserialize<'de> for ShareArray<N> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        slots(deserializer).map(|slots| ShareArray(slots.map(i64::from_le_bytes)))
    }
}

/// `fc::array` of bytes or bools.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ByteArray<const N: usize>(pub [u8; N]);

impl<const N: usize> Serialize for ByteArray<N> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&hex::encode(self.0))
    }
}

impl<'de, const N: usize> Deserialize<'de> for ByteArray<N> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        slots(deserializer).map(|slots| ByteArray(slots.map(|[byte]| byte)))
    }
}

/// For protocol types, which skip JSON keys they do not know: reads a value only if writing it
/// gives the same text, so nothing in a state is lost unnoticed.
pub fn exact<'de, T, D>(deserializer: D) -> Result<T, D::Error>
where
    T: Serialize + DeserializeOwned,
    D: Deserializer<'de>,
{
    let raw = Box::<RawValue>::deserialize(deserializer)?;
    let value = serde_json::from_str(raw.get()).map_err(D::Error::custom)?;
    if serde_json::to_string(&value).map_err(D::Error::custom)? != raw.get() {
        return Err(D::Error::custom("unknown field or unusual spelling"));
    }
    Ok(value)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::from_str;

    fn to_string<T: Serialize>(value: &T) -> String {
        serde_json::to_string(value).unwrap()
    }

    #[test]
    fn helpers_match_fc() {
        assert_eq!(to_string(&U128(u128::MAX)), r#""340282366920938463463374607431768211455""#);
        assert_eq!(from_str::<U128>(r#""7""#).unwrap().0, 7);
        let shares = format!(r#""0e2b7b07{}""#, "0".repeat(56));
        assert_eq!(to_string(&ShareArray([0x077b2b0e, 0, 0, 0])), shares);
        assert_eq!(from_str::<ShareArray<4>>(&shares).unwrap().0, [0x077b2b0e, 0, 0, 0]);
        assert_eq!(to_string(&ByteArray([0u8; 21])), format!(r#""{}""#, "0".repeat(42)));
        let text = format!(r#""{}{}""#, hex::encode("denis-skripnik"), "0".repeat(1344 - 28));
        let names: NameArray<21> = from_str(&text).unwrap();
        assert_eq!(&names.0[0][..14], b"denis-skripnik");
        assert_eq!(to_string(&names), text);
        assert_eq!(to_string(&from_str::<HexBytes>(r#""00ff""#).unwrap()), r#""00ff""#);
        assert!(from_str::<ShareArray<4>>(r#""00""#).is_err());
        assert!(from_str::<NameArray<21>>(r#""00""#).is_err());
        assert!(from_str::<ByteArray<21>>(r#""00""#).is_err());
    }

    #[test]
    fn exact_refuses_what_a_flattened_struct_ignores() {
        #[derive(Debug, Serialize, Deserialize)]
        struct Inner {
            a: u8,
        }
        #[derive(Debug, Serialize, Deserialize)]
        struct Outer {
            #[serde(deserialize_with = "exact")]
            inner: Inner,
        }
        assert!(from_str::<Outer>(r#"{"inner":{"a":1}}"#).is_ok());
        assert!(from_str::<Outer>(r#"{"inner":{"a":1,"b":2}}"#).is_err());
    }

    #[test]
    fn state_string_keeps_bad_bytes_and_refuses_to_write_them() {
        let text: StateString = serde_json::from_slice(b"\"a\xffb\"").unwrap();
        assert_eq!(text.0, b"a\xffb");
        assert!(serde_json::to_string(&text).is_err());
        assert_eq!(to_string(&StateString("Ж\u{1}\"".into())), "\"Ж\\u0001\\\"\"");
    }
}
