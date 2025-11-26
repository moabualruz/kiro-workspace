//! Domain layer - Core business logic and domain models.
//!
//! This module contains the core business logic and domain knowledge of the automation system.
//! It includes entities, value objects, aggregates, domain events, services, and repository
//! trait definitions. The domain layer has no external dependencies and represents pure
//! business logic.
//!
//! # Architecture
//!
//! The domain layer is organized into the following submodules:
//!
//! - `entities`: Domain entities with identity and lifecycle
//! - `value_objects`: Immutable objects representing domain concepts
//! - `aggregates`: Clusters of entities and value objects
//! - `events`: Domain events representing significant business occurrences
//! - `services`: Stateless services encapsulating business logic
//! - `repositories`: Trait definitions for data access (implementations in infrastructure layer)
//!
//! # Principles
//!
//! - No external dependencies (no database, HTTP, file system)
//! - Pure business logic with no framework coupling
//! - Comprehensive validation of domain invariants
//! - Clear, expressive types that make invalid states unrepresentable

pub mod entities;
pub mod value_objects;
pub mod aggregates;
pub mod events;
pub mod services;
pub mod repositories;

// Re-export commonly used types for convenience
pub use entities::*;
pub use value_objects::*;
#[allow(unused_imports)]
pub use aggregates::*;
pub use events::*;
#[allow(unused_imports)]
pub use services::*;
#[allow(unused_imports)]
pub use repositories::*;

/// Prelude module for convenient imports of commonly-used domain types.
///
/// # Examples
///
/// ```
/// use crate::domain::prelude::*;
/// ```
pub mod prelude {
    #[allow(unused_imports)]
    pub use super::{
        entities::*, value_objects::*, aggregates::*, events::*, services::*, repositories::*,
    };
}
