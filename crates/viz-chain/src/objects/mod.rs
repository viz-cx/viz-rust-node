//! The chain objects, one file per C++ header. Fields are in `FC_REFLECT` order, which is their JSON
//! order, and keep their C++ names.

pub mod account;
pub mod chain;
pub mod global;
pub mod validator;

pub use account::*;
pub use chain::*;
pub use global::*;
pub use validator::*;

/// C++ `CHAIN_MAX_VALIDATORS`: how many validators one round has.
pub const MAX_VALIDATORS: usize = 21;
