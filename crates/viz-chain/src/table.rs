//! Rows ordered by id, and the single-row objects.

use serde::de::{Error, SeqAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::collections::BTreeMap;
use std::fmt;
use std::marker::PhantomData;

pub trait Row {
    fn id(&self) -> i64;
}

macro_rules! row {
    ($($object:ident),* $(,)?) => {
        $(impl crate::table::Row for $object {
            fn id(&self) -> i64 {
                self.id
            }
        })*
    };
}
pub(crate) use row;

/// All objects of one type. JSON is the list of rows, ids strictly ascending.
#[derive(Debug)]
pub struct Table<T> {
    rows: BTreeMap<i64, T>,
    next_id: i64,
}

impl<T> Table<T> {
    pub fn len(&self) -> usize {
        self.rows.len()
    }

    pub fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }

    pub fn get(&self, id: i64) -> Option<&T> {
        self.rows.get(&id)
    }

    /// By ascending id.
    pub fn iter(&self) -> impl Iterator<Item = &T> {
        self.rows.values()
    }

    /// By ascending id.
    pub fn iter_mut(&mut self) -> impl Iterator<Item = &mut T> {
        self.rows.values_mut()
    }

    /// The id the next new row gets.
    pub fn next_id(&self) -> i64 {
        self.next_id
    }
}

impl<T: Serialize> Serialize for Table<T> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_seq(self.iter())
    }
}

impl<'de, T: Row + Deserialize<'de>> Deserialize<'de> for Table<T> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct RowsVisitor<T>(PhantomData<T>);
        impl<'de, T: Row + Deserialize<'de>> Visitor<'de> for RowsVisitor<T> {
            type Value = Table<T>;
            fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
                f.write_str("a list of objects")
            }
            fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Table<T>, A::Error> {
                let mut table = Table { rows: BTreeMap::new(), next_id: 0 };
                while let Some(row) = seq.next_element::<T>()? {
                    let id = row.id();
                    if id < table.next_id {
                        return Err(A::Error::custom(format_args!("id {id} is out of order")));
                    }
                    table.next_id = id.checked_add(1).ok_or_else(|| A::Error::custom("id is too large"))?;
                    table.rows.insert(id, row);
                }
                Ok(table)
            }
        }
        deserializer.deserialize_seq(RowsVisitor(PhantomData))
    }
}

/// The only object of its type. JSON is a list of one.
#[derive(Debug)]
pub struct One<T>(pub T);

impl<T: Serialize> Serialize for One<T> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        [&self.0].serialize(serializer)
    }
}

impl<'de, T: Deserialize<'de>> Deserialize<'de> for One<T> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        <[T; 1]>::deserialize(deserializer).map(|[one]| One(one))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{from_str, to_string};

    #[derive(Debug, Serialize, Deserialize)]
    struct R {
        id: i64,
    }

    impl Row for R {
        fn id(&self) -> i64 {
            self.id
        }
    }

    #[test]
    fn table_needs_ascending_ids() {
        let table: Table<R> = from_str(r#"[{"id":3},{"id":7}]"#).unwrap();
        assert_eq!((table.len(), table.next_id(), table.get(7).is_some()), (2, 8, true));
        assert_eq!(to_string(&table).unwrap(), r#"[{"id":3},{"id":7}]"#);
        assert!(from_str::<Table<R>>(r#"[{"id":7},{"id":3}]"#).is_err());
        assert!(from_str::<Table<R>>(r#"[{"id":3},{"id":3}]"#).is_err());
        // The id after the last one must exist.
        assert!(from_str::<Table<R>>(r#"[{"id":9223372036854775807}]"#).is_err());
        assert_eq!(from_str::<Table<R>>("[]").unwrap().next_id(), 0);
        assert!(from_str::<One<R>>("[]").is_err());
        assert!(from_str::<One<R>>(r#"[{"id":0},{"id":1}]"#).is_err());
        assert_eq!(to_string(&from_str::<One<R>>(r#"[{"id":0}]"#).unwrap()).unwrap(), r#"[{"id":0}]"#);
    }
}
