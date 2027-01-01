//! `fc::static_variant`: a tagged union. Binary is a varint index, then the body. JSON is
//! `[tag, body]`, where the tag is the index, or the name for operations.

use serde::de::{DeserializeSeed, EnumAccess, Error, SeqAccess, VariantAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::fmt;
use std::marker::PhantomData;
use std::ops::Deref;

pub trait StaticVariant {
    /// JSON tags by index. Empty where the JSON tag is the index itself.
    const NAMES: &'static [&'static str];
    /// Index of the current alternative.
    fn which(&self) -> u32;
}

/// Defines an enum with the C++ index order. `Variant(Type) = "name"` gives the JSON tag a name.
macro_rules! static_variant {
    ($(#[$meta:meta])* $name:ident { $($variant:ident($body:ty) $(= $tag:literal)?,)+ }) => {
        $(#[$meta])*
        #[derive(Clone, Debug, PartialEq, Eq)]
        pub enum $name { $($variant($body),)+ }

        const _: () = {
            enum Index { $($variant,)+ }
            const NAMES: &[&str] = &[$(concat!($($tag)?),)+];

            impl $name {
                pub const COUNT: usize = NAMES.len();
            }

            impl $crate::variant::StaticVariant for $name {
                const NAMES: &'static [&'static str] = NAMES;

                fn which(&self) -> u32 {
                    match self { $(Self::$variant(_) => Index::$variant as u32,)+ }
                }
            }

            impl serde::Serialize for $name {
                fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                    use serde::ser::SerializeTuple;
                    let index = $crate::variant::StaticVariant::which(self);
                    let mut pair = serializer.serialize_tuple(2)?;
                    pair.serialize_element(&$crate::variant::Tag { index, name: NAMES[index as usize] })?;
                    match self { $(Self::$variant(body) => pair.serialize_element(body)?,)+ }
                    pair.end()
                }
            }

            impl<'de> serde::Deserialize<'de> for $name {
                fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
                    struct PairVisitor;
                    impl<'de> serde::de::Visitor<'de> for PairVisitor {
                        type Value = $name;
                        fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
                            f.write_str(concat!("a [tag, ", stringify!($name), "] pair"))
                        }
                        fn visit_seq<A: serde::de::SeqAccess<'de>>(self, mut seq: A) -> Result<$name, A::Error> {
                            use serde::de::Error;
                            let missing = |n| A::Error::invalid_length(n, &"a [tag, body] pair");
                            let index = seq.next_element_seed($crate::variant::TagSeed(NAMES))?;
                            let index = index.ok_or_else(|| missing(0))?;
                            $(if index == Index::$variant as u32 {
                                return Ok($name::$variant($crate::variant::body(&mut seq)?));
                            })+
                            Err(A::Error::custom(format_args!("unknown {} index {index}", stringify!($name))))
                        }
                    }
                    deserializer.deserialize_tuple(2, PairVisitor)
                }
            }
        };
    };
}
pub(crate) use static_variant;

pub(crate) fn body<'de, T: Deserialize<'de>, A: SeqAccess<'de>>(seq: &mut A) -> Result<T, A::Error> {
    seq.next_element()?.ok_or_else(|| A::Error::invalid_length(1, &"a [tag, body] pair"))
}

pub(crate) struct Tag {
    pub index: u32,
    pub name: &'static str,
}

impl Serialize for Tag {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        if !serializer.is_human_readable() {
            serializer.serialize_unit_variant("", self.index, self.name)
        } else if self.name.is_empty() {
            serializer.serialize_u32(self.index)
        } else {
            serializer.serialize_str(self.name)
        }
    }
}

/// Reads a tag into an index. Holds the names the JSON form may use.
pub(crate) struct TagSeed(pub &'static [&'static str]);

impl<'de> DeserializeSeed<'de> for TagSeed {
    type Value = u32;
    fn deserialize<D: Deserializer<'de>>(self, deserializer: D) -> Result<u32, D::Error> {
        if deserializer.is_human_readable() {
            deserializer.deserialize_any(self)
        } else {
            deserializer.deserialize_enum("", &[], self)
        }
    }
}

impl<'de> Visitor<'de> for TagSeed {
    type Value = u32;
    fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str("a variant name or index")
    }
    fn visit_u64<E: Error>(self, index: u64) -> Result<u32, E> {
        u32::try_from(index).map_err(E::custom)
    }
    fn visit_str<E: Error>(self, name: &str) -> Result<u32, E> {
        let name = crate::operations::resolve_name(name);
        let index = self.0.iter().position(|known| *known == name && !name.is_empty());
        index.map(|i| i as u32).ok_or_else(|| E::custom(format_args!("unknown variant name {name:?}")))
    }
    fn visit_enum<A: EnumAccess<'de>>(self, data: A) -> Result<u32, A::Error> {
        let (index, rest) = data.variant::<u32>()?;
        rest.unit_variant()?;
        Ok(index)
    }
}

/// `flat_set<static_variant<...>>`. C++ compares such values by index alone, so the set holds at
/// most one of each alternative, in index order, and a second one is dropped.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VariantSet<T>(Vec<T>);

impl<T: StaticVariant> VariantSet<T> {
    /// Returns false, changing nothing, if that alternative is already present.
    pub fn insert(&mut self, item: T) -> bool {
        match self.0.binary_search_by_key(&item.which(), T::which) {
            Ok(_) => false,
            Err(position) => {
                self.0.insert(position, item);
                true
            }
        }
    }
}

impl<T> Default for VariantSet<T> {
    fn default() -> Self {
        VariantSet(Vec::new())
    }
}

impl<T> Deref for VariantSet<T> {
    type Target = [T];
    fn deref(&self) -> &[T] {
        &self.0
    }
}

impl<T: StaticVariant> FromIterator<T> for VariantSet<T> {
    fn from_iter<I: IntoIterator<Item = T>>(items: I) -> Self {
        let mut set = VariantSet::default();
        for item in items {
            set.insert(item);
        }
        set
    }
}

impl<T: Serialize> Serialize for VariantSet<T> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        self.0.serialize(serializer)
    }
}

impl<'de, T: StaticVariant + Deserialize<'de>> Deserialize<'de> for VariantSet<T> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct SetVisitor<T>(PhantomData<T>);
        impl<'de, T: StaticVariant + Deserialize<'de>> Visitor<'de> for SetVisitor<T> {
            type Value = VariantSet<T>;
            fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
                f.write_str("a sequence of variants")
            }
            fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<VariantSet<T>, A::Error> {
                let mut set = VariantSet::default();
                while let Some(item) = seq.next_element()? {
                    set.insert(item);
                }
                Ok(set)
            }
        }
        deserializer.deserialize_seq(SetVisitor(PhantomData))
    }
}
