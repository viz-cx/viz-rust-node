//! The C++ `fc::raw` binary format as a serde format.
//!
//! Integers are little-endian and fixed width. Strings, sequences and maps start with a varint
//! count. An option is a 0/1 byte, then the value. An enum is a varint index, then the body.
//! Structs, tuples and fixed-size arrays are their parts, one after another, with no prefix.

use serde::de::{self, DeserializeOwned, DeserializeSeed, IntoDeserializer, Visitor};
use serde::ser::{self, Serialize};
use std::fmt::Display;

/// How many containers may be open at once while decoding. C++ has no working limit here (its
/// counter restarts at every struct) and aborts on a ~40-deep proposal stack (stack overflow);
/// the 107-arm operation decoder has a large per-level frame, so the guard must fire well below
/// that on a 2 MB stack. 64 is ~16 nested proposals (one proposal inside another costs 4 levels)
/// — far beyond anything a real block holds, and decoding to depth 64 stays under ~1 MB.
/// shortcut: rejects adversarial proposals deeper than 16 that C++ would try to accept (and
/// crash on); revisit in stage 4 (P2P) if a legitimate block ever nests deeper.
const MAX_DEPTH: u32 = 64;

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum Error {
    #[error("unexpected end of input")]
    UnexpectedEof,
    #[error("bytes left over after the value")]
    TrailingBytes,
    #[error("declared length is larger than the input")]
    LengthTooLarge,
    #[error("value is nested too deeply")]
    DepthExceeded,
    #[error("malformed varint")]
    BadVarint,
    #[error("flag byte is neither 0 nor 1")]
    BadBool,
    #[error("string is not UTF-8")]
    BadUtf8,
    #[error("type {0} has no binary form")]
    Unsupported(&'static str),
    #[error("{0}")]
    Custom(String),
}

impl ser::Error for Error {
    fn custom<T: Display>(msg: T) -> Self {
        Error::Custom(msg.to_string())
    }
}

impl de::Error for Error {
    fn custom<T: Display>(msg: T) -> Self {
        Error::Custom(msg.to_string())
    }
}

/// Encodes `value`. Panics if its type has no binary form, which is a bug in the type.
pub fn to_bytes<T: Serialize + ?Sized>(value: &T) -> Vec<u8> {
    try_to_bytes(value).expect("type has a binary form")
}

pub fn try_to_bytes<T: Serialize + ?Sized>(value: &T) -> Result<Vec<u8>, Error> {
    let mut out = Serializer(Vec::new());
    value.serialize(&mut out)?;
    Ok(out.0)
}

/// Decodes a value that must take up all of `bytes`.
pub fn from_bytes<T: DeserializeOwned>(bytes: &[u8]) -> Result<T, Error> {
    let mut input = Deserializer { input: bytes, depth: 0 };
    let value = T::deserialize(&mut input)?;
    if input.input.is_empty() { Ok(value) } else { Err(Error::TrailingBytes) }
}

struct Serializer(Vec<u8>);

impl Serializer {
    fn varint(&mut self, mut value: u32) {
        while value >= 0x80 {
            self.0.push(value as u8 | 0x80);
            value >>= 7;
        }
        self.0.push(value as u8);
    }

    fn length(&mut self, len: Option<usize>) -> Result<(), Error> {
        let len = len.ok_or(Error::Unsupported("sequence of unknown length"))?;
        self.varint(u32::try_from(len).map_err(|_| Error::LengthTooLarge)?);
        Ok(())
    }
}

impl ser::Serializer for &mut Serializer {
    type Ok = ();
    type Error = Error;
    type SerializeSeq = Self;
    type SerializeTuple = Self;
    type SerializeTupleStruct = Self;
    type SerializeTupleVariant = Self;
    type SerializeMap = Self;
    type SerializeStruct = Self;
    type SerializeStructVariant = Self;

    fn is_human_readable(&self) -> bool {
        false
    }

    fn serialize_bool(self, v: bool) -> Result<(), Error> {
        self.serialize_u8(v.into())
    }
    fn serialize_i8(self, v: i8) -> Result<(), Error> {
        self.0.extend(v.to_le_bytes());
        Ok(())
    }
    fn serialize_i16(self, v: i16) -> Result<(), Error> {
        self.0.extend(v.to_le_bytes());
        Ok(())
    }
    fn serialize_i32(self, v: i32) -> Result<(), Error> {
        self.0.extend(v.to_le_bytes());
        Ok(())
    }
    fn serialize_i64(self, v: i64) -> Result<(), Error> {
        self.0.extend(v.to_le_bytes());
        Ok(())
    }
    fn serialize_u8(self, v: u8) -> Result<(), Error> {
        self.0.push(v);
        Ok(())
    }
    fn serialize_u16(self, v: u16) -> Result<(), Error> {
        self.0.extend(v.to_le_bytes());
        Ok(())
    }
    fn serialize_u32(self, v: u32) -> Result<(), Error> {
        self.0.extend(v.to_le_bytes());
        Ok(())
    }
    fn serialize_u64(self, v: u64) -> Result<(), Error> {
        self.0.extend(v.to_le_bytes());
        Ok(())
    }
    fn serialize_f32(self, _: f32) -> Result<(), Error> {
        Err(Error::Unsupported("f32"))
    }
    fn serialize_f64(self, _: f64) -> Result<(), Error> {
        Err(Error::Unsupported("f64"))
    }
    fn serialize_char(self, _: char) -> Result<(), Error> {
        Err(Error::Unsupported("char"))
    }
    fn serialize_str(self, v: &str) -> Result<(), Error> {
        self.serialize_bytes(v.as_bytes())
    }
    fn serialize_bytes(self, v: &[u8]) -> Result<(), Error> {
        self.length(Some(v.len()))?;
        self.0.extend(v);
        Ok(())
    }
    fn serialize_none(self) -> Result<(), Error> {
        self.serialize_u8(0)
    }
    fn serialize_some<T: Serialize + ?Sized>(self, value: &T) -> Result<(), Error> {
        self.0.push(1);
        value.serialize(self)
    }
    fn serialize_unit(self) -> Result<(), Error> {
        Ok(())
    }
    fn serialize_unit_struct(self, _: &'static str) -> Result<(), Error> {
        Ok(())
    }
    fn serialize_unit_variant(self, _: &'static str, index: u32, _: &'static str) -> Result<(), Error> {
        self.varint(index);
        Ok(())
    }
    fn serialize_newtype_struct<T: Serialize + ?Sized>(
        self,
        _: &'static str,
        value: &T,
    ) -> Result<(), Error> {
        value.serialize(self)
    }
    fn serialize_newtype_variant<T: Serialize + ?Sized>(
        self,
        _: &'static str,
        index: u32,
        _: &'static str,
        value: &T,
    ) -> Result<(), Error> {
        self.varint(index);
        value.serialize(self)
    }
    fn serialize_seq(self, len: Option<usize>) -> Result<Self, Error> {
        self.length(len)?;
        Ok(self)
    }
    fn serialize_tuple(self, _: usize) -> Result<Self, Error> {
        Ok(self)
    }
    fn serialize_tuple_struct(self, _: &'static str, _: usize) -> Result<Self, Error> {
        Ok(self)
    }
    fn serialize_tuple_variant(
        self,
        _: &'static str,
        index: u32,
        _: &'static str,
        _: usize,
    ) -> Result<Self, Error> {
        self.varint(index);
        Ok(self)
    }
    fn serialize_map(self, len: Option<usize>) -> Result<Self, Error> {
        self.length(len)?;
        Ok(self)
    }
    fn serialize_struct(self, _: &'static str, _: usize) -> Result<Self, Error> {
        Ok(self)
    }
    fn serialize_struct_variant(
        self,
        _: &'static str,
        index: u32,
        _: &'static str,
        _: usize,
    ) -> Result<Self, Error> {
        self.varint(index);
        Ok(self)
    }
}

impl ser::SerializeSeq for &mut Serializer {
    type Ok = ();
    type Error = Error;
    fn serialize_element<T: Serialize + ?Sized>(&mut self, value: &T) -> Result<(), Error> {
        value.serialize(&mut **self)
    }
    fn end(self) -> Result<(), Error> {
        Ok(())
    }
}

impl ser::SerializeTuple for &mut Serializer {
    type Ok = ();
    type Error = Error;
    fn serialize_element<T: Serialize + ?Sized>(&mut self, value: &T) -> Result<(), Error> {
        value.serialize(&mut **self)
    }
    fn end(self) -> Result<(), Error> {
        Ok(())
    }
}

impl ser::SerializeTupleStruct for &mut Serializer {
    type Ok = ();
    type Error = Error;
    fn serialize_field<T: Serialize + ?Sized>(&mut self, value: &T) -> Result<(), Error> {
        value.serialize(&mut **self)
    }
    fn end(self) -> Result<(), Error> {
        Ok(())
    }
}

impl ser::SerializeTupleVariant for &mut Serializer {
    type Ok = ();
    type Error = Error;
    fn serialize_field<T: Serialize + ?Sized>(&mut self, value: &T) -> Result<(), Error> {
        value.serialize(&mut **self)
    }
    fn end(self) -> Result<(), Error> {
        Ok(())
    }
}

impl ser::SerializeMap for &mut Serializer {
    type Ok = ();
    type Error = Error;
    fn serialize_key<T: Serialize + ?Sized>(&mut self, key: &T) -> Result<(), Error> {
        key.serialize(&mut **self)
    }
    fn serialize_value<T: Serialize + ?Sized>(&mut self, value: &T) -> Result<(), Error> {
        value.serialize(&mut **self)
    }
    fn end(self) -> Result<(), Error> {
        Ok(())
    }
}

impl ser::SerializeStruct for &mut Serializer {
    type Ok = ();
    type Error = Error;
    fn serialize_field<T: Serialize + ?Sized>(&mut self, _: &'static str, value: &T) -> Result<(), Error> {
        value.serialize(&mut **self)
    }
    /// Only options are ever skipped, when empty, to keep them out of JSON. Binary needs the flag.
    fn skip_field(&mut self, _: &'static str) -> Result<(), Error> {
        self.0.push(0);
        Ok(())
    }
    fn end(self) -> Result<(), Error> {
        Ok(())
    }
}

impl ser::SerializeStructVariant for &mut Serializer {
    type Ok = ();
    type Error = Error;
    fn serialize_field<T: Serialize + ?Sized>(&mut self, _: &'static str, value: &T) -> Result<(), Error> {
        value.serialize(&mut **self)
    }
    fn end(self) -> Result<(), Error> {
        Ok(())
    }
}

struct Deserializer<'de> {
    input: &'de [u8],
    depth: u32,
}

impl<'de> Deserializer<'de> {
    fn take(&mut self, n: usize) -> Result<&'de [u8], Error> {
        let (head, rest) = self.input.split_at_checked(n).ok_or(Error::UnexpectedEof)?;
        self.input = rest;
        Ok(head)
    }

    fn array<const N: usize>(&mut self) -> Result<[u8; N], Error> {
        let (head, rest) = self.input.split_first_chunk().ok_or(Error::UnexpectedEof)?;
        self.input = rest;
        Ok(*head)
    }

    /// Like C++, takes padded varints and drops the bits of a fifth byte that do not fit. Past
    /// five bytes the C++ shift is undefined behaviour, so that is an error here.
    fn varint(&mut self) -> Result<u32, Error> {
        let mut value = 0u32;
        for shift in [0, 7, 14, 21, 28] {
            let [byte] = self.array()?;
            value |= u32::from(byte & 0x7f) << shift;
            if byte & 0x80 == 0 {
                return Ok(value);
            }
        }
        Err(Error::BadVarint)
    }

    /// An element count. Every element takes at least one byte, so a larger count is a lie.
    fn length(&mut self) -> Result<usize, Error> {
        let len = self.varint()? as usize;
        if len > self.input.len() { Err(Error::LengthTooLarge) } else { Ok(len) }
    }

    fn flag(&mut self) -> Result<bool, Error> {
        match self.array()? {
            [0] => Ok(false),
            [1] => Ok(true),
            _ => Err(Error::BadBool),
        }
    }

    fn nested<T>(&mut self, read: impl FnOnce(&mut Self) -> Result<T, Error>) -> Result<T, Error> {
        if self.depth == MAX_DEPTH {
            return Err(Error::DepthExceeded);
        }
        self.depth += 1;
        let value = read(self)?;
        self.depth -= 1;
        Ok(value)
    }

    fn elements<V: Visitor<'de>>(&mut self, left: usize, visitor: V) -> Result<V::Value, Error> {
        self.nested(|de| visitor.visit_seq(Elements { de, left }))
    }
}

impl<'de> de::Deserializer<'de> for &mut Deserializer<'de> {
    type Error = Error;

    fn is_human_readable(&self) -> bool {
        false
    }

    fn deserialize_any<V: Visitor<'de>>(self, _: V) -> Result<V::Value, Error> {
        Err(Error::Unsupported("any"))
    }
    fn deserialize_bool<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Error> {
        visitor.visit_bool(self.flag()?)
    }
    fn deserialize_i8<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Error> {
        visitor.visit_i8(i8::from_le_bytes(self.array()?))
    }
    fn deserialize_i16<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Error> {
        visitor.visit_i16(i16::from_le_bytes(self.array()?))
    }
    fn deserialize_i32<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Error> {
        visitor.visit_i32(i32::from_le_bytes(self.array()?))
    }
    fn deserialize_i64<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Error> {
        visitor.visit_i64(i64::from_le_bytes(self.array()?))
    }
    fn deserialize_u8<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Error> {
        visitor.visit_u8(u8::from_le_bytes(self.array()?))
    }
    fn deserialize_u16<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Error> {
        visitor.visit_u16(u16::from_le_bytes(self.array()?))
    }
    fn deserialize_u32<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Error> {
        visitor.visit_u32(u32::from_le_bytes(self.array()?))
    }
    fn deserialize_u64<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Error> {
        visitor.visit_u64(u64::from_le_bytes(self.array()?))
    }
    fn deserialize_f32<V: Visitor<'de>>(self, _: V) -> Result<V::Value, Error> {
        Err(Error::Unsupported("f32"))
    }
    fn deserialize_f64<V: Visitor<'de>>(self, _: V) -> Result<V::Value, Error> {
        Err(Error::Unsupported("f64"))
    }
    fn deserialize_char<V: Visitor<'de>>(self, _: V) -> Result<V::Value, Error> {
        Err(Error::Unsupported("char"))
    }
    fn deserialize_str<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Error> {
        let len = self.length()?;
        visitor.visit_borrowed_str(str::from_utf8(self.take(len)?).map_err(|_| Error::BadUtf8)?)
    }
    fn deserialize_string<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Error> {
        self.deserialize_str(visitor)
    }
    fn deserialize_bytes<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Error> {
        let len = self.length()?;
        visitor.visit_borrowed_bytes(self.take(len)?)
    }
    fn deserialize_byte_buf<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Error> {
        self.deserialize_bytes(visitor)
    }
    fn deserialize_option<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Error> {
        if self.flag()? { self.nested(|de| visitor.visit_some(de)) } else { visitor.visit_none() }
    }
    fn deserialize_unit<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Error> {
        visitor.visit_unit()
    }
    fn deserialize_unit_struct<V: Visitor<'de>>(
        self,
        _: &'static str,
        visitor: V,
    ) -> Result<V::Value, Error> {
        visitor.visit_unit()
    }
    fn deserialize_newtype_struct<V: Visitor<'de>>(
        self,
        _: &'static str,
        visitor: V,
    ) -> Result<V::Value, Error> {
        self.nested(|de| visitor.visit_newtype_struct(de))
    }
    fn deserialize_seq<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Error> {
        let len = self.length()?;
        self.elements(len, visitor)
    }
    fn deserialize_tuple<V: Visitor<'de>>(self, len: usize, visitor: V) -> Result<V::Value, Error> {
        self.elements(len, visitor)
    }
    fn deserialize_tuple_struct<V: Visitor<'de>>(
        self,
        _: &'static str,
        len: usize,
        visitor: V,
    ) -> Result<V::Value, Error> {
        self.elements(len, visitor)
    }
    fn deserialize_map<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Error> {
        let left = self.length()?;
        self.nested(|de| visitor.visit_map(Elements { de, left }))
    }
    fn deserialize_struct<V: Visitor<'de>>(
        self,
        _: &'static str,
        fields: &'static [&'static str],
        visitor: V,
    ) -> Result<V::Value, Error> {
        self.elements(fields.len(), visitor)
    }
    fn deserialize_enum<V: Visitor<'de>>(
        self,
        _: &'static str,
        _: &'static [&'static str],
        visitor: V,
    ) -> Result<V::Value, Error> {
        self.nested(|de| visitor.visit_enum(Variant(de)))
    }
    fn deserialize_identifier<V: Visitor<'de>>(self, _: V) -> Result<V::Value, Error> {
        Err(Error::Unsupported("identifier"))
    }
    fn deserialize_ignored_any<V: Visitor<'de>>(self, _: V) -> Result<V::Value, Error> {
        Err(Error::Unsupported("ignored value"))
    }
}

struct Elements<'a, 'de> {
    de: &'a mut Deserializer<'de>,
    left: usize,
}

impl<'de> de::SeqAccess<'de> for Elements<'_, 'de> {
    type Error = Error;
    fn next_element_seed<T: DeserializeSeed<'de>>(&mut self, seed: T) -> Result<Option<T::Value>, Error> {
        if self.left == 0 {
            return Ok(None);
        }
        self.left -= 1;
        seed.deserialize(&mut *self.de).map(Some)
    }
    fn size_hint(&self) -> Option<usize> {
        Some(self.left)
    }
}

impl<'de> de::MapAccess<'de> for Elements<'_, 'de> {
    type Error = Error;
    fn next_key_seed<T: DeserializeSeed<'de>>(&mut self, seed: T) -> Result<Option<T::Value>, Error> {
        de::SeqAccess::next_element_seed(self, seed)
    }
    fn next_value_seed<T: DeserializeSeed<'de>>(&mut self, seed: T) -> Result<T::Value, Error> {
        seed.deserialize(&mut *self.de)
    }
}

struct Variant<'a, 'de>(&'a mut Deserializer<'de>);

impl<'de> de::EnumAccess<'de> for Variant<'_, 'de> {
    type Error = Error;
    type Variant = Self;
    fn variant_seed<T: DeserializeSeed<'de>>(self, seed: T) -> Result<(T::Value, Self), Error> {
        let index = self.0.varint()?;
        Ok((seed.deserialize(IntoDeserializer::<Error>::into_deserializer(index))?, self))
    }
}

impl<'de> de::VariantAccess<'de> for Variant<'_, 'de> {
    type Error = Error;
    fn unit_variant(self) -> Result<(), Error> {
        Ok(())
    }
    fn newtype_variant_seed<T: DeserializeSeed<'de>>(self, seed: T) -> Result<T::Value, Error> {
        seed.deserialize(self.0)
    }
    fn tuple_variant<V: Visitor<'de>>(self, len: usize, visitor: V) -> Result<V::Value, Error> {
        self.0.elements(len, visitor)
    }
    fn struct_variant<V: Visitor<'de>>(
        self,
        fields: &'static [&'static str],
        visitor: V,
    ) -> Result<V::Value, Error> {
        self.0.elements(fields.len(), visitor)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde::{Deserialize, Serialize};
    use std::collections::BTreeMap;
    use std::fmt::Debug;

    fn h(hex: &str) -> Vec<u8> {
        hex::decode(hex).unwrap()
    }

    /// Encodes to `hex` and decodes back to the same value.
    fn check<T: Serialize + DeserializeOwned + PartialEq + Debug>(value: T, hex: &str) {
        assert_eq!(hex::encode(to_bytes(&value)), hex);
        assert_eq!(from_bytes::<T>(&h(hex)).unwrap(), value);
    }

    #[derive(Serialize, Deserialize, PartialEq, Debug)]
    struct Pair {
        a: u8,
        b: String,
    }

    #[derive(Serialize, Deserialize, PartialEq, Debug)]
    enum Choice {
        A,
        B(u16),
    }

    #[derive(Serialize, Deserialize, PartialEq, Debug)]
    struct Nested(Vec<Nested>);

    #[test]
    fn ints_are_little_endian() {
        check(1u32, "01000000");
        check(-1i64, "ffffffffffffffff");
        check(0x0102u16, "0201");
        check(-2i8, "fe");
    }

    #[test]
    fn lengths_are_varints() {
        check("abc".to_string(), "03616263");
        assert_eq!(to_bytes(&vec![0u8; 300])[..2], h("ac02"));
        check(vec![1u16, 2], "0201000200");
    }

    #[test]
    fn option_is_a_flag_byte() {
        check(None::<u8>, "00");
        check(Some(5u8), "0105");
        assert!(matches!(from_bytes::<Option<u8>>(&h("0205")), Err(Error::BadBool)));
    }

    #[test]
    fn bool_is_zero_or_one() {
        check(true, "01");
        assert!(matches!(from_bytes::<bool>(&h("02")), Err(Error::BadBool)));
    }

    #[test]
    fn structs_enums_and_maps() {
        check(Pair { a: 1, b: "x".into() }, "010178");
        check(Choice::A, "00");
        check(Choice::B(7), "010700");
        check(BTreeMap::from([("a".to_string(), 1u8), ("b".to_string(), 2)]), "02016101016202");
        check((1u8, 2u16), "010200");
        check([1u8, 2, 3], "010203");
    }

    #[test]
    fn unknown_enum_index_is_error() {
        assert!(from_bytes::<Choice>(&h("02")).is_err());
    }

    #[test]
    fn huge_length_is_error_without_alloc() {
        assert!(matches!(from_bytes::<Vec<u64>>(&h("ffffffff0f")), Err(Error::LengthTooLarge)));
        assert!(matches!(from_bytes::<String>(&h("ffffffff0f")), Err(Error::LengthTooLarge)));
    }

    #[test]
    fn trailing_and_missing_bytes_are_errors() {
        assert!(matches!(from_bytes::<u8>(&h("0102")), Err(Error::TrailingBytes)));
        assert!(matches!(from_bytes::<u32>(&h("0102")), Err(Error::UnexpectedEof)));
        assert!(matches!(from_bytes::<String>(&[]), Err(Error::UnexpectedEof)));
    }

    /// C++ accepts padded varints, and drops bits above 32 in the fifth byte.
    #[test]
    fn varint_limits() {
        assert_eq!(from_bytes::<String>(&h("81800061")).unwrap(), "a");
        assert_eq!(from_bytes::<String>(&h("818080807061")).unwrap(), "a");
        assert!(matches!(from_bytes::<String>(&h("ffffffffffffffffffff01")), Err(Error::BadVarint)));
    }

    #[test]
    fn bad_utf8_is_error() {
        assert!(matches!(from_bytes::<String>(&h("01ff")), Err(Error::BadUtf8)));
    }

    #[test]
    fn floats_are_unsupported() {
        assert!(matches!(try_to_bytes(&1.0f64), Err(Error::Unsupported("f64"))));
        assert!(matches!(from_bytes::<f64>(&[0; 8]), Err(Error::Unsupported(_))));
    }

    #[test]
    fn deep_nesting_is_error() {
        let bytes = |depth| [vec![1u8; depth], vec![0]].concat();
        assert!(from_bytes::<Nested>(&bytes(20)).is_ok());
        assert!(matches!(from_bytes::<Nested>(&bytes(60_000)), Err(Error::DepthExceeded)));
    }
}
