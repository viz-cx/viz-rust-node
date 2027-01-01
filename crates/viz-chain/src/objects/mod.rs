//! The chain objects, one file per C++ header. Fields are in `FC_REFLECT` order, which is their JSON
//! order, and keep their C++ names.

pub mod account;
pub mod agent;
pub mod chain;
pub mod committee;
pub mod content;
pub mod global;
pub mod invite;
pub mod paid_subscription;
pub mod pm;
pub mod proposal;
pub mod validator;

pub use account::*;
pub use agent::*;
pub use chain::*;
pub use committee::*;
pub use content::*;
pub use global::*;
pub use invite::*;
pub use paid_subscription::*;
pub use pm::*;
pub use proposal::*;
pub use validator::*;

/// C++ `CHAIN_MAX_VALIDATORS`: how many validators one round has.
pub const MAX_VALIDATORS: usize = 21;
