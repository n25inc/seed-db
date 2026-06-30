//! Seed DB core: types, trait interfaces, and orchestration.

pub mod adapter;
pub mod codec;
pub mod collection;
pub mod command;
pub mod db;
pub mod error;
pub mod executor;
pub mod kernel;
pub mod plan;
pub mod planner;
pub mod traits;
pub mod types;

pub use collection::Collection;
pub use db::{Db, DbBuilder, DbComponents};
pub use error::{Error, Result};
pub use types::*;
