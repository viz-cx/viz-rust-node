//! The chain state: one plain struct per C++ chain object, kept in tables ordered by id.
//! No I/O, no floats, no clock, no randomness.

pub mod json;
pub mod objects;
pub mod table;

pub use table::{One, Row, Table};
