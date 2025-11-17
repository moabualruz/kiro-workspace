//! Core abstractions and traits for AutoHelper
//!
//! This module defines the fundamental traits and types that form the foundation
//! of the AutoHelper system. All major components (Workspace, Project, Entity, etc.)
//! are defined as traits to enable extensibility and multiple implementations.

pub mod error;
pub mod workspace;
pub mod project;
pub mod entity;
pub mod identity;
pub mod namespace;
pub mod initialization;
pub mod versioning;

#[cfg(test)]
mod tests;

pub use error::{CoreError, CoreResult};
pub use workspace::{
    Workspace, WorkspaceIdentity, WorkspaceType, WorkspaceBehavior,
    ProjectPurpose, IpClassification, WorkspaceRole, NamespaceStrategy,
    LicensingEnforcement, AccessControlManager, NamespaceRegistry,
};
pub use project::{Project, ProjectMetadata};
pub use entity::{Entity, EntityField, EntityRelationship};
pub use namespace::{
    NamespaceGenerator, NamespaceValidator, NamespaceMetadata, NamespaceStatus,
    EnhancedNamespaceRegistry, NamespacePropagationEngine, NamespaceChange,
    ChangeType, PropagationStatus,
};
pub use initialization::{
    InitializationConfig, InitializationResult, WorkspaceInitializer,
};
pub use versioning::{
    SemanticVersion, CompatibilityStatus, CompatibilityEntry, CompatibilityMatrix,
    VersionConstraint, WorkspaceVersion,
};

/// Re-export commonly used types
pub mod prelude {
    pub use crate::core::{
        CoreError, CoreResult,
        Workspace, WorkspaceIdentity, WorkspaceType, WorkspaceBehavior,
        ProjectPurpose, IpClassification, WorkspaceRole, NamespaceStrategy,
        LicensingEnforcement, AccessControlManager, NamespaceRegistry,
        Project, ProjectMetadata,
        Entity, EntityField, EntityRelationship,
        identity::{IdentityValidator, IpBoundaryEnforcer, ProjectIdentity},
        namespace::{
            NamespaceGenerator, NamespaceValidator, EnhancedNamespaceRegistry,
            NamespacePropagationEngine, ChangeType, PropagationStatus,
        },
        initialization::{InitializationConfig, InitializationResult, WorkspaceInitializer},
        versioning::{
            SemanticVersion, CompatibilityStatus, CompatibilityEntry, CompatibilityMatrix,
            VersionConstraint, WorkspaceVersion,
        },
    };
}
