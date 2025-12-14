//! Domain entities - Objects with identity representing core business concepts.
//!
//! This module contains domain entities that have identity and lifecycle.
//! Entities are mutable objects that represent core business concepts like
//! Workspace, Project, and Template.
//!
//! # Principles
//!
//! - Entities have unique identity
//! - Entities encapsulate business logic and validation
//! - Entities maintain invariants across their lifecycle
//! - Entities are mutable and can change state

pub mod entity;
pub mod project;
pub mod release_error;
pub mod release_tag;
pub mod template;
pub mod workspace;

pub use entity::AggregateRoot;
pub use project::Project;
pub use release_error::{ReleaseError, ReleaseResult};
pub use release_tag::ReleaseTag;
pub use template::Template;
pub use workspace::Workspace;
