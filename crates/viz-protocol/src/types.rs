//! Small types every other module is built from.

use crate::variant::{VariantSet, static_variant};
use ripemd::Digest as _;
use serde::de::{Error, SeqAccess, Visitor};
use serde::ser::SerializeTuple;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::cmp::Ordering;
use std::collections::BTreeMap;
use std::fmt;
use std::marker::PhantomData;
use std::ops::{Deref, DerefMut};
use std::str::FromStr;

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum TypeError {
    #[error("account name is longer than 32 bytes")]
    NameTooLong,
    #[error("not a YYYY-MM-DDTHH:MM:SS time between 1901 and 2106")]
    BadTime,
    #[error("not a hash in hex")]
    BadHash,
    #[error("not a major.hardfork.release version")]
    BadVersion,
    #[error("not an asset")]
    BadAsset,
}

/// A C++ `std::string`: any bytes, normally UTF-8. Only `validate` demands UTF-8, and only for
/// some fields, so a transaction may carry others. JSON shows bad bytes as U+FFFD.
#[derive(Clone, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct WireString(pub Vec<u8>);

impl From<&str> for WireString {
    fn from(text: &str) -> Self {
        WireString(text.as_bytes().to_vec())
    }
}

impl Deref for WireString {
    type Target = [u8];
    fn deref(&self) -> &[u8] {
        &self.0
    }
}

impl fmt::Display for WireString {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(&String::from_utf8_lossy(&self.0))
    }
}

impl fmt::Debug for WireString {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{:?}", String::from_utf8_lossy(&self.0))
    }
}

impl Serialize for WireString {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        if serializer.is_human_readable() {
            serializer.collect_str(self)
        } else {
            serializer.serialize_bytes(&self.0)
        }
    }
}

impl<'de> Deserialize<'de> for WireString {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct BytesVisitor;
        impl Visitor<'_> for BytesVisitor {
            type Value = WireString;
            fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
                f.write_str("a string")
            }
            fn visit_str<E: Error>(self, text: &str) -> Result<WireString, E> {
                Ok(text.into())
            }
            fn visit_bytes<E: Error>(self, bytes: &[u8]) -> Result<WireString, E> {
                Ok(WireString(bytes.to_vec()))
            }
        }
        if deserializer.is_human_readable() {
            deserializer.deserialize_str(BytesVisitor)
        } else {
            deserializer.deserialize_bytes(BytesVisitor)
        }
    }
}

/// `fixed_string_32`. Ordered as C++ orders it: as four little-endian 64-bit words, not as text.
/// Use [`NameByText`] where C++ compares names as strings.
#[derive(Clone, Copy, Default, PartialEq, Eq, Hash)]
pub struct AccountName([u8; 32]);

impl AccountName {
    pub fn new(name: &str) -> Result<Self, TypeError> {
        if name.len() > 32 { Err(TypeError::NameTooLong) } else { Ok(Self::cut(name.as_bytes())) }
    }

    /// What C++ makes of a name from outside: anything past 32 bytes is lost.
    fn cut(name: &[u8]) -> Self {
        let mut bytes = [0; 32];
        let len = name.len().min(32);
        bytes[..len].copy_from_slice(&name[..len]);
        AccountName(bytes)
    }

    pub fn as_bytes(&self) -> &[u8] {
        let end = if self.0[31] != 0 { None } else { self.0.iter().position(|b| *b == 0) };
        &self.0[..end.unwrap_or(32)]
    }

    pub fn is_empty(&self) -> bool {
        self.as_bytes().is_empty()
    }

    fn words(&self) -> [u64; 4] {
        std::array::from_fn(|i| u64::from_le_bytes(std::array::from_fn(|j| self.0[i * 8 + j])))
    }
}

impl Ord for AccountName {
    fn cmp(&self, other: &Self) -> Ordering {
        self.words().cmp(&other.words())
    }
}

impl PartialOrd for AccountName {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl fmt::Display for AccountName {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(&String::from_utf8_lossy(self.as_bytes()))
    }
}

impl fmt::Debug for AccountName {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{:?}", self.to_string())
    }
}

impl Serialize for AccountName {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        if serializer.is_human_readable() {
            serializer.collect_str(self)
        } else {
            serializer.serialize_bytes(self.as_bytes())
        }
    }
}

impl<'de> Deserialize<'de> for AccountName {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        Ok(Self::cut(&WireString::deserialize(deserializer)?))
    }
}

/// A name compared as text (C++ `string_less`), the order of `authority.account_auths`.
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize)]
#[serde(transparent)]
pub struct NameByText(pub AccountName);

impl Ord for NameByText {
    fn cmp(&self, other: &Self) -> Ordering {
        self.0.as_bytes().cmp(other.0.as_bytes())
    }
}

impl PartialOrd for NameByText {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl PartialEq for NameByText {
    // C++ fixed_string operator== compares the whole storage, not the text up to a NUL (which is
    // what `cmp`/string_less uses for ordering). Authority equality depends on this.
    fn eq(&self, other: &Self) -> bool {
        self.0 == other.0
    }
}

impl Eq for NameByText {}

/// Seconds since 1970, UTC.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TimePointSec(pub u32);

/// C++ prints the seconds through `int32`, so those from 2^31 on come out as 1901 to 1969.
impl fmt::Display for TimePointSec {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(&civil_time(i64::from(self.0 as i32)))
    }
}

/// `seconds` since 1970, for the years 0 to 9999.
fn civil_time(seconds: i64) -> String {
    // Civil date from a day count, with years that start in March.
    let (days, seconds) = (seconds.div_euclid(86_400) + 719_468, seconds.rem_euclid(86_400));
    let (era, day_of_era) = (days / 146_097, days % 146_097);
    let year_of_era = (day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let shifted_month = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * shifted_month + 2) / 5 + 1;
    let month = if shifted_month < 10 { shifted_month + 3 } else { shifted_month - 9 };
    let year = year_of_era + era * 400 + i64::from(month <= 2);
    let (hour, minute, second) = (seconds / 3600, seconds / 60 % 60, seconds % 60);
    format!("{year:04}-{month:02}-{day:02}T{hour:02}:{minute:02}:{second:02}")
}

/// Takes the signed and the unsigned spelling of the seconds from 2^31 on, as C++ does.
impl FromStr for TimePointSec {
    type Err = TypeError;
    fn from_str(text: &str) -> Result<Self, TypeError> {
        let number = |from: usize, to: usize| -> Result<i64, TypeError> {
            text.get(from..to).and_then(|part| part.parse().ok()).ok_or(TypeError::BadTime)
        };
        let (year, month, day) = (number(0, 4)?, number(5, 7)?, number(8, 10)?);
        let (hour, minute, second) = (number(11, 13)?, number(14, 16)?, number(17, 19)?);
        // The same March-based calendar, backwards.
        let (year, month) = if month > 2 { (year, month - 3) } else { (year - 1, month + 9) };
        if !(1901..=2106).contains(&year) {
            return Err(TypeError::BadTime);
        }
        let days = 365 * year + year / 4 - year / 100 + year / 400 + (153 * month + 2) / 5 + day - 719_469;
        let seconds = days * 86_400 + hour * 3600 + minute * 60 + second;
        let in_range = (i64::from(i32::MIN)..=i64::from(u32::MAX)).contains(&seconds);
        // Printing it back catches wrong separators and out-of-range parts.
        if in_range && civil_time(seconds) == text {
            Ok(TimePointSec(seconds as u32))
        } else {
            Err(TypeError::BadTime)
        }
    }
}

impl Serialize for TimePointSec {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        if serializer.is_human_readable() {
            serializer.collect_str(self)
        } else {
            self.0.serialize(serializer)
        }
    }
}

impl<'de> Deserialize<'de> for TimePointSec {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        if deserializer.is_human_readable() {
            from_text(deserializer)
        } else {
            u32::deserialize(deserializer).map(TimePointSec)
        }
    }
}

pub(crate) fn from_text<'de, T, D>(deserializer: D) -> Result<T, D::Error>
where
    T: FromStr<Err: fmt::Display>,
    D: Deserializer<'de>,
{
    String::deserialize(deserializer)?.parse().map_err(D::Error::custom)
}

/// Fixed-size bytes: as they are in binary, `text` in JSON.
pub(crate) fn serialize_fixed<S: Serializer>(
    bytes: &[u8],
    text: impl fmt::Display,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    if serializer.is_human_readable() {
        return serializer.collect_str(&text);
    }
    let mut tuple = serializer.serialize_tuple(bytes.len())?;
    for byte in bytes {
        tuple.serialize_element(byte)?;
    }
    tuple.end()
}

/// The binary half of reading what [`serialize_fixed`] wrote.
pub(crate) fn deserialize_fixed<'de, const N: usize, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<[u8; N], D::Error> {
    struct FixedVisitor<const N: usize>;
    impl<'de, const N: usize> Visitor<'de> for FixedVisitor<N> {
        type Value = [u8; N];
        fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
            write!(f, "{N} bytes")
        }
        fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<[u8; N], A::Error> {
            let mut bytes = [0; N];
            for (i, byte) in bytes.iter_mut().enumerate() {
                *byte = seq.next_element()?.ok_or_else(|| A::Error::invalid_length(i, &self))?;
            }
            Ok(bytes)
        }
    }
    deserializer.deserialize_tuple(N, FixedVisitor)
}

pub(crate) fn from_hex<const N: usize>(text: &str) -> Result<[u8; N], TypeError> {
    let mut bytes = [0; N];
    hex::decode_to_slice(text, &mut bytes).map_err(|_| TypeError::BadHash)?;
    Ok(bytes)
}

#[derive(Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Sha256(pub [u8; 32]);

impl Sha256 {
    pub fn hash(data: &[u8]) -> Self {
        Sha256(sha2::Sha256::digest(data).into())
    }
}

impl fmt::Display for Sha256 {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(&hex::encode(self.0))
    }
}

impl fmt::Debug for Sha256 {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        fmt::Display::fmt(self, f)
    }
}

impl FromStr for Sha256 {
    type Err = TypeError;
    fn from_str(text: &str) -> Result<Self, TypeError> {
        from_hex(text).map(Sha256)
    }
}

impl Serialize for Sha256 {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serialize_fixed(&self.0, self, serializer)
    }
}

impl<'de> Deserialize<'de> for Sha256 {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        if deserializer.is_human_readable() {
            from_text(deserializer)
        } else {
            deserialize_fixed(deserializer).map(Sha256)
        }
    }
}

#[derive(Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Ripemd160(pub [u8; 20]);

impl Ripemd160 {
    pub fn hash(data: &[u8]) -> Self {
        Ripemd160(ripemd::Ripemd160::digest(data).into())
    }
}

impl fmt::Display for Ripemd160 {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(&hex::encode(self.0))
    }
}

impl fmt::Debug for Ripemd160 {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        fmt::Display::fmt(self, f)
    }
}

impl FromStr for Ripemd160 {
    type Err = TypeError;
    fn from_str(text: &str) -> Result<Self, TypeError> {
        from_hex(text).map(Ripemd160)
    }
}

impl Serialize for Ripemd160 {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serialize_fixed(&self.0, self, serializer)
    }
}

impl<'de> Deserialize<'de> for Ripemd160 {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        if deserializer.is_human_readable() {
            from_text(deserializer)
        } else {
            deserialize_fixed(deserializer).map(Ripemd160)
        }
    }
}

pub type BlockId = Ripemd160;
pub type TransactionId = Ripemd160;
pub type Checksum = Ripemd160;
pub type Digest = Sha256;
pub type ChainId = Sha256;

/// Mainnet. C++ `CHAIN_ID` is `fc::sha256::hash(CHAIN_NAME)` where `CHAIN_NAME` ("VIZ") goes
/// through fc's templated hash, which fc::raw::pack's the string — so it is hashed WITH its varint
/// length prefix, i.e. sha256(0x03 "VIZ"), not sha256("VIZ").
pub const CHAIN_ID: ChainId = Sha256([
    0x20, 0x40, 0xef, 0xfd, 0xa1, 0x78, 0xd4, 0xff, 0xff, 0xf5, 0xea, 0xb7, 0xa9, 0x15, 0xd4, 0x01, 0x98,
    0x79, 0xf5, 0x20, 0x5c, 0xc5, 0x39, 0x2e, 0x4b, 0xcc, 0xed, 0x2b, 0x6e, 0xdd, 0xa0, 0xcd,
]);

/// For `#[serde(with)]` on 64-bit integers: JSON writes those above `0xffffffff` as strings and
/// reads both forms.
pub mod json_int {
    use super::*;

    pub fn serialize<T, S>(value: &T, serializer: S) -> Result<S::Ok, S::Error>
    where
        T: Copy + Into<i128> + Serialize + fmt::Display,
        S: Serializer,
    {
        if serializer.is_human_readable() && (*value).into() > 0xffff_ffff {
            serializer.collect_str(value)
        } else {
            value.serialize(serializer)
        }
    }

    pub fn deserialize<'de, T, D>(deserializer: D) -> Result<T, D::Error>
    where
        T: Deserialize<'de> + FromStr<Err: fmt::Display> + TryFrom<i64> + TryFrom<u64>,
        D: Deserializer<'de>,
    {
        struct IntVisitor<T>(PhantomData<T>);
        impl<T: FromStr<Err: fmt::Display> + TryFrom<i64> + TryFrom<u64>> Visitor<'_> for IntVisitor<T> {
            type Value = T;
            fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
                f.write_str("an integer or an integer in a string")
            }
            fn visit_i64<E: Error>(self, value: i64) -> Result<T, E> {
                T::try_from(value).map_err(|_| E::custom("integer out of range"))
            }
            fn visit_u64<E: Error>(self, value: u64) -> Result<T, E> {
                T::try_from(value).map_err(|_| E::custom("integer out of range"))
            }
            fn visit_str<E: Error>(self, value: &str) -> Result<T, E> {
                value.parse().map_err(E::custom)
            }
        }
        if deserializer.is_human_readable() {
            deserializer.deserialize_any(IntVisitor(PhantomData))
        } else {
            T::deserialize(deserializer)
        }
    }
}

/// An amount in the smallest unit of some asset.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct ShareType(#[serde(with = "json_int")] pub i64);

/// `major.hardfork.release`, packed as 8, 8 and 16 bits.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Version(pub u32);

impl Version {
    pub const fn new(major: u8, hardfork: u8, release: u16) -> Self {
        Version((major as u32) << 24 | (hardfork as u32) << 16 | release as u32)
    }
}

impl fmt::Display for Version {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}.{}.{}", self.0 >> 24, self.0 >> 16 & 0xff, self.0 & 0xffff)
    }
}

impl FromStr for Version {
    type Err = TypeError;
    fn from_str(text: &str) -> Result<Self, TypeError> {
        let parse = || {
            let (major, rest) = text.split_once('.')?;
            let (hardfork, release) = rest.split_once('.')?;
            Some(Version::new(major.parse().ok()?, hardfork.parse().ok()?, release.parse().ok()?))
        };
        parse().ok_or(TypeError::BadVersion)
    }
}

impl Serialize for Version {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        if serializer.is_human_readable() {
            serializer.collect_str(self)
        } else {
            self.0.serialize(serializer)
        }
    }
}

impl<'de> Deserialize<'de> for Version {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        if deserializer.is_human_readable() {
            from_text(deserializer)
        } else {
            u32::deserialize(deserializer).map(Version)
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct HardforkVersionVote {
    pub hf_version: Version,
    pub hf_time: TimePointSec,
}

/// C++ `void_t`: nothing in binary, `{}` in JSON.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Void {}

static_variant! {
    /// Room for later additions; only `Void` exists so far.
    FutureExtension { Void(Void), }
}

pub type Extensions = VariantSet<FutureExtension>;

/// `fc::flat_map`: sorted by key, the first of two equal keys wins. JSON is a list of pairs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FlatMap<K, V>(pub BTreeMap<K, V>);

impl<K, V> Default for FlatMap<K, V> {
    fn default() -> Self {
        FlatMap(BTreeMap::new())
    }
}

impl<K, V> Deref for FlatMap<K, V> {
    type Target = BTreeMap<K, V>;
    fn deref(&self) -> &BTreeMap<K, V> {
        &self.0
    }
}

impl<K, V> DerefMut for FlatMap<K, V> {
    fn deref_mut(&mut self) -> &mut BTreeMap<K, V> {
        &mut self.0
    }
}

impl<K: Serialize, V: Serialize> Serialize for FlatMap<K, V> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_seq(&self.0)
    }
}

impl<'de, K: Ord + Deserialize<'de>, V: Deserialize<'de>> Deserialize<'de> for FlatMap<K, V> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct PairsVisitor<K, V>(PhantomData<(K, V)>);
        impl<'de, K: Ord + Deserialize<'de>, V: Deserialize<'de>> Visitor<'de> for PairsVisitor<K, V> {
            type Value = FlatMap<K, V>;
            fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
                f.write_str("a sequence of [key, value] pairs")
            }
            fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<FlatMap<K, V>, A::Error> {
                let mut map = BTreeMap::new();
                while let Some((key, value)) = seq.next_element()? {
                    map.entry(key).or_insert(value);
                }
                Ok(FlatMap(map))
            }
        }
        deserializer.deserialize_seq(PairsVisitor(PhantomData))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::raw::{from_bytes, to_bytes};

    fn json<T: Serialize>(value: &T) -> String {
        serde_json::to_string(value).unwrap()
    }

    fn name(s: &str) -> AccountName {
        AccountName::new(s).unwrap()
    }

    #[test]
    fn name_by_text_equality_compares_all_bytes() {
        // C++ fixed_string operator== compares the whole storage (`a.data == b.data`), so two
        // names that share the text before a NUL but differ after it are NOT equal. This drives
        // authority equality (recover_account); text-only comparison diverges from consensus.
        let x: AccountName = from_bytes(&[5, b'b', b'o', b'b', 0, b'x']).unwrap();
        let y: AccountName = from_bytes(&[5, b'b', b'o', b'b', 0, b'y']).unwrap();
        assert_ne!(NameByText(x), NameByText(y));
    }

    #[test]
    fn chain_id() {
        // C++ hashes the packed string (varint length 0x03, then "VIZ"), not the raw bytes.
        assert_eq!(CHAIN_ID, Sha256::hash(&crate::raw::to_bytes(&"VIZ")));
        assert_eq!(CHAIN_ID, Sha256::hash(b"\x03VIZ"));
        assert_eq!(CHAIN_ID.to_string(), "2040effda178d4fffff5eab7a915d4019879f5205cc5392e4bcced2b6edda0cd");
    }

    #[test]
    fn time() {
        assert_eq!(json(&TimePointSec(1798810192)), r#""2027-01-01T13:29:52""#);
        assert_eq!(hex::encode(to_bytes(&TimePointSec(1))), "01000000");
        for seconds in [0, 951_782_400, 1_709_164_800, 1_798_810_192, u32::MAX] {
            let time = TimePointSec(seconds);
            assert_eq!(serde_json::from_str::<TimePointSec>(&json(&time)).unwrap(), time);
        }
        for bad in ["2027-01-01", "2027-02-30T00:00:00", "2027-01-01T24:00:00", "", "é027-01-01T00:00:00"] {
            assert!(bad.parse::<TimePointSec>().is_err(), "{bad}");
        }
    }

    #[test]
    fn time_prints_through_int32_like_cpp() {
        for (seconds, text) in [
            (u32::MAX, "1969-12-31T23:59:59"),
            (0x8000_0000, "1901-12-13T20:45:52"),
            (0x7fff_ffff, "2038-01-19T03:14:07"),
            (0, "1970-01-01T00:00:00"),
        ] {
            assert_eq!(TimePointSec(seconds).to_string(), text);
            assert_eq!(text.parse::<TimePointSec>().unwrap(), TimePointSec(seconds));
        }
        // C++ reads the unsigned spelling too and wraps it to the same value.
        assert_eq!("2106-02-07T06:28:15".parse::<TimePointSec>().unwrap(), TimePointSec(u32::MAX));
        assert!("1901-12-13T20:45:51".parse::<TimePointSec>().is_err());
        assert!("2106-02-07T06:28:16".parse::<TimePointSec>().is_err());
    }

    #[test]
    fn account_name() {
        assert_eq!(hex::encode(to_bytes(&name("alice"))), "05616c696365");
        assert_eq!(json(&name("alice")), r#""alice""#);
        assert!(AccountName::new(&"a".repeat(32)).is_ok());
        assert!(AccountName::new(&"a".repeat(33)).is_err());
        // C++ cuts a longer name on the wire, and ids are taken from the cut form.
        let long = to_bytes(&"a".repeat(40));
        assert_eq!(from_bytes::<AccountName>(&long).unwrap(), name(&"a".repeat(32)));
    }

    /// `fixed_string_32` compares little-endian words, so the last letter of the first eight
    /// decides, and a shorter name goes first.
    #[test]
    fn account_name_order() {
        let mut names = ["b", "aa", "a1", "a", "za", "ab"].map(name);
        names.sort();
        assert_eq!(names.map(|n| n.to_string()), ["a", "b", "a1", "aa", "za", "ab"]);
        let mut names = ["b", "aa", "a1", "a"].map(|n| NameByText(name(n)));
        names.sort();
        assert_eq!(names.map(|n| n.0.to_string()), ["a", "a1", "aa", "b"]);
    }

    #[test]
    fn hashes_have_no_length_prefix() {
        let hash = Ripemd160([0xab; 20]);
        assert_eq!(to_bytes(&hash).len(), 20);
        assert_eq!(json(&hash), format!("\"{}\"", "ab".repeat(20)));
        assert_eq!(serde_json::from_str::<Ripemd160>(&json(&hash)).unwrap(), hash);
        assert!("abcd".parse::<Ripemd160>().is_err());
    }

    #[test]
    fn large_integers_are_json_strings() {
        assert_eq!(json(&ShareType(4294967295)), "4294967295");
        assert_eq!(json(&ShareType(4294967296)), r#""4294967296""#);
        assert_eq!(json(&ShareType(-4294967296)), "-4294967296");
        assert_eq!(serde_json::from_str::<ShareType>("\"5\"").unwrap().0, 5);
        assert_eq!(serde_json::from_str::<ShareType>("5").unwrap().0, 5);
        assert_eq!(serde_json::from_str::<ShareType>("-5").unwrap().0, -5);
    }

    #[test]
    fn version() {
        let version = Version::new(4, 4, 0);
        assert_eq!(json(&version), r#""4.4.0""#);
        assert_eq!(serde_json::from_str::<Version>(r#""4.4.0""#).unwrap(), version);
        assert_eq!(hex::encode(to_bytes(&version)), "00000404");
        assert!("4.4".parse::<Version>().is_err());
        assert!("256.0.0".parse::<Version>().is_err());
    }

    #[test]
    fn wire_strings_keep_any_bytes() {
        let bytes = [3, 0xff, 0, b'a'];
        let text = from_bytes::<WireString>(&bytes).unwrap();
        assert_eq!(to_bytes(&text), bytes);
        assert_eq!(json(&WireString::from("é\n")), "\"é\\n\"");
    }

    #[test]
    fn flat_map_sorts_and_keeps_the_first_duplicate() {
        let map = from_bytes::<FlatMap<u8, u8>>(&[3, 2, 20, 1, 10, 2, 99]).unwrap();
        assert_eq!(to_bytes(&map), [2, 1, 10, 2, 20]);
        assert_eq!(json(&map), "[[1,10],[2,20]]");
        assert_eq!(serde_json::from_str::<FlatMap<u8, u8>>("[[2,20],[1,10],[2,99]]").unwrap(), map);
    }

    #[test]
    fn extensions_collapse_to_one_void() {
        assert_eq!(to_bytes(&Extensions::default()), [0]);
        let extensions = from_bytes::<Extensions>(&[2, 0, 0]).unwrap();
        assert_eq!(to_bytes(&extensions), [1, 0]);
        assert_eq!(json(&extensions), "[[0,{}]]");
        assert!(from_bytes::<Extensions>(&[1, 1]).is_err());
    }
}
