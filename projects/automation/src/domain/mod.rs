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
//!
//! # Examples
//!
//! Creating a workspace entity:
//!
//! ```ignore
//! use crate::domain::entities::Workspace;
//!
//! // Create a new workspace
//! let workspace = Workspace::new(
//!     "ws-001".to_string(),
//!     "My Workspace".to_string(),
//! )?;
//!
//! // Access workspace properties
//! assert_eq!(workspace.name(), "My Workspace");
//! ```
//!
//! Working with value objects:
//!
//! ```ignore
//! use crate::domain::value_objects::Identity;
//!
//! // Create an identity value object
//! let id = Identity::new("entity-123".to_string())?;
//!
//! // Value objects are compared by value
//! let id2 = Identity::new("entity-123".to_string())?;
//! assert_eq!(id, id2);
//! ```
//!
//! Publishing domain events:
//!
//! ```ignore
//! use crate::domain::events::DomainEvent;
//!
//! // Domain events represent significant business occurrences
//! // They are published by aggregates and handled by the application layer
//! ```

pub mod aggregates;
pub mod entities;
pub mod events;
pub mod repositories;
pub mod services;
pub mod value_objects;

// Re-export commonly used types for convenience
#[allow(unused_imports)]
pub use aggregates::*;
pub use entities::*;
pub use events::*;
#[allow(unused_imports)]
pub use repositories::*;
#[allow(unused_imports)]
pub use services::*;
pub use value_objects::*;

/// Prelude module for convenient imports of commonly-used domain types.
///
/// # Examples
///
/// ```
/// use workspace_tools::domain::prelude::*;
/// ```
pub mod prelude {
    #[allow(unused_imports)]
    pub use super::{
        aggregates::*, entities::*, events::*, repositories::*, services::*, value_objects::*,
    };
}
