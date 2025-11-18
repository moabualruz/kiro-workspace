//! Core abstractions and traits for AutoHelper
//!
//! This module defines the fundamental traits and types that form the foundation
//! of the AutoHelper system. All major components (Workspace, Project, Entity, etc.)
//! are defined as traits to enable extensibility and multiple implementations.

pub mod entity;
pub mod error;
pub mod identity;
pub mod initialization;
pub mod namespace;
pub mod project;
pub mod versioning;
pub mod workspace;

#[cfg(test)]
mod tests;

pub use entity::{Entity, EntityField, EntityRelationship};
pub use error::{CoreError, CoreResult};
pub use project::{Project, ProjectMetadata};
pub use workspace::{
    AccessControlManager, IpClassification, LicensingEnforcement, NamespaceRegistry,
    NamespaceStrategy, ProjectPurpose, Workspace, WorkspaceBehavior, WorkspaceIdentity,
    WorkspaceRole, WorkspaceType,
};

/// Re-export commonly used types
pub mod prelude {}
