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
pub mod workspace;
pub mod project;
pub mod template;

pub use entity::AggregateRoot;
pub use workspace::Workspace;
pub use project::Project;
pub use template::Template;
