//! C++ structs that inherit from another: in binary the base comes first, then the added fields;
//! in JSON all of them share one flat object.

use serde::ser::SerializeTuple;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::ops::{Deref, DerefMut};

#[derive(Serialize, Deserialize)]
struct Flat<B, O> {
    #[serde(flatten)]
    base: B,
    #[serde(flatten)]
    own: O,
}

pub(crate) fn serialize<S: Serializer>(
    base: &impl Serialize,
    own: &impl Serialize,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    if serializer.is_human_readable() {
        return Flat { base, own }.serialize(serializer);
    }
    let mut pair = serializer.serialize_tuple(2)?;
    pair.serialize_element(base)?;
    pair.serialize_element(own)?;
    pair.end()
}

pub(crate) fn deserialize<'de, B, O, D>(deserializer: D) -> Result<(B, O), D::Error>
where
    B: Deserialize<'de>,
    O: Deserialize<'de>,
    D: Deserializer<'de>,
{
    if deserializer.is_human_readable() {
        Flat::deserialize(deserializer).map(|flat| (flat.base, flat.own))
    } else {
        Deserialize::deserialize(deserializer)
    }
}

/// `base` with more fields. The base's fields can be read straight from it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Extended<B, O> {
    pub base: B,
    pub own: O,
}

impl<B, O> Deref for Extended<B, O> {
    type Target = B;
    fn deref(&self) -> &B {
        &self.base
    }
}

impl<B, O> DerefMut for Extended<B, O> {
    fn deref_mut(&mut self) -> &mut B {
        &mut self.base
    }
}

impl<B: Serialize, O: Serialize> Serialize for Extended<B, O> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serialize(&self.base, &self.own, serializer)
    }
}

impl<'de, B: Deserialize<'de>, O: Deserialize<'de>> Deserialize<'de> for Extended<B, O> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserialize(deserializer).map(|(base, own)| Extended { base, own })
    }
}
