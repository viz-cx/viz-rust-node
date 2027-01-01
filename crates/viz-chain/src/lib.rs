//! The chain state: one plain struct per C++ chain object, kept in tables ordered by id.
//! No I/O, no floats, no clock, no randomness.

pub mod json;
pub mod objects;
pub mod state;
pub mod table;

pub use state::State;
pub use table::{One, Row, Table};
