//! Seed DB umbrella crate.

pub use seed_core::*;

#[cfg(feature = "memory")]
mod memory;

#[cfg(feature = "memory")]
pub use memory::{Db, DbBuilder};
