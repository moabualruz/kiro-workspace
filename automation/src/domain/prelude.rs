//! Prelude module for convenient imports of commonly-used domain types.
//!
//! This module re-exports the most commonly used types from the domain layer,
//! allowing for convenient wildcard imports:
//!
//! ```
//! use crate::domain::prelude::*;
//! ```

pub use super::{
    entities::*, value_objects::*, aggregates::*, events::*, services::*, repositories::*,
};
