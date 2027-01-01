use crate::types::{ShareType, TypeError, from_text};
use serde::ser::{Error, SerializeStruct};
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::fmt;
use std::str::FromStr;

const fn symbol(decimals: u8, name: &[u8]) -> u64 {
    let mut bytes = [0; 8];
    bytes[0] = decimals;
    let mut i = 0;
    while i < name.len() {
        bytes[i + 1] = name[i];
        i += 1;
    }
    u64::from_le_bytes(bytes)
}

/// The liquid token, VIZ.
pub const TOKEN_SYMBOL: u64 = symbol(3, b"VIZ");
/// The staked token, SHARES.
pub const SHARES_SYMBOL: u64 = symbol(6, b"SHARES");

const MAX_DECIMALS: usize = 14;

/// An amount and its symbol: decimals in the low byte, then up to six letters.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Asset {
    pub amount: ShareType,
    pub symbol: u64,
}

impl Asset {
    pub const fn viz(amount: i64) -> Self {
        Asset { amount: ShareType(amount), symbol: TOKEN_SYMBOL }
    }

    pub const fn shares(amount: i64) -> Self {
        Asset { amount: ShareType(amount), symbol: SHARES_SYMBOL }
    }
}

/// Fails for a symbol C++ cannot print either.
impl fmt::Display for Asset {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let [decimals, name @ .., end] = self.symbol.to_le_bytes();
        if decimals as usize > MAX_DECIMALS || end != 0 {
            return Err(fmt::Error);
        }
        let precision = 10i64.pow(decimals.into());
        write!(f, "{}", self.amount.0 / precision)?;
        if precision > 1 {
            // As in C++: right for positive amounts, a digit short for negative ones.
            write!(f, ".{}", &(precision + self.amount.0 % precision).to_string()[1..])?;
        }
        let name = name.split(|b| *b == 0).next().unwrap_or_default();
        write!(f, " {}", String::from_utf8_lossy(name))
    }
}

impl FromStr for Asset {
    type Err = TypeError;
    /// Takes what C++ takes, including symbols that do not exist. Amounts that overflow are
    /// errors; C++ lets them wrap around.
    fn from_str(text: &str) -> Result<Self, TypeError> {
        let parse = || {
            let (number, name) =
                text.trim_matches([' ', '\t', '\n', '\x0b', '\x0c', '\r']).split_once(' ')?;
            let (whole, fraction) = number.split_once('.').unwrap_or((number, ""));
            let stray_dot = !number.contains('.') && name.contains('.');
            if fraction.len() > MAX_DECIMALS || name.len() > 6 || stray_dot {
                return None;
            }
            let precision = 10i64.pow(fraction.len() as u32);
            // The leading 1 keeps zeros in the fraction and rejects a sign there.
            let fraction_part = format!("1{fraction}").parse::<i64>().ok()? - precision;
            let amount = whole.parse::<i64>().ok()?.checked_mul(precision)?.checked_add(fraction_part)?;
            Some(Asset { amount: ShareType(amount), symbol: symbol(fraction.len() as u8, name.as_bytes()) })
        };
        parse().ok_or(TypeError::BadAsset)
    }
}

impl Serialize for Asset {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        if serializer.is_human_readable() {
            let mut text = String::new();
            fmt::write(&mut text, format_args!("{self}"))
                .map_err(|_| S::Error::custom("bad asset symbol"))?;
            return serializer.serialize_str(&text);
        }
        let mut fields = serializer.serialize_struct("Asset", 2)?;
        fields.serialize_field("amount", &self.amount)?;
        fields.serialize_field("symbol", &self.symbol)?;
        fields.end()
    }
}

impl<'de> Deserialize<'de> for Asset {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        if deserializer.is_human_readable() {
            return from_text(deserializer);
        }
        let (amount, symbol) = Deserialize::deserialize(deserializer)?;
        Ok(Asset { amount, symbol })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::raw::to_bytes;

    fn json(value: &Asset) -> String {
        serde_json::to_string(value).unwrap()
    }

    #[test]
    fn binary_form() {
        assert_eq!(hex::encode(to_bytes(&Asset::viz(1000))), "e8030000000000000356495a00000000");
    }

    /// The fraction of a negative amount prints wrongly in C++; the API must match it.
    #[test]
    fn json_form() {
        assert_eq!(json(&Asset::viz(1000)), r#""1.000 VIZ""#);
        assert_eq!(json(&Asset::shares(1_500_000)), r#""1.500000 SHARES""#);
        assert_eq!(json(&Asset::viz(-1)), r#""0.99 VIZ""#);
        assert!(serde_json::to_string(&Asset { amount: ShareType(1), symbol: 15 }).is_err());
    }

    #[test]
    fn parses_like_cpp() {
        assert_eq!("1.000 VIZ".parse(), Ok(Asset::viz(1000)));
        assert_eq!(" 1.000 VIZ".parse(), Ok(Asset::viz(1000)));
        assert_eq!("0.001000 SHARES".parse(), Ok(Asset::shares(1000)));
        for other_symbol in ["1.00 VIZ", "1.0000 VIZ", "1.000 FOO"] {
            assert_ne!(other_symbol.parse::<Asset>().unwrap().symbol, TOKEN_SYMBOL);
        }
        for bad in [
            "1.000VIZ",
            "1e3 VIZ",
            "9223372036854775.808 VIZ",
            "",
            "VIZ",
            "1.000 TOOLONG",
            "1.-00 VIZ",
            "1 V.Z",
        ] {
            assert!(bad.parse::<Asset>().is_err(), "{bad}");
        }
    }
}
