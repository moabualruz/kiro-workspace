//! # Core Abstractions and Traits
//!
//! This module defines the fundamental traits and types that form the foundation
//! of the workspace-tools system. All major components (Workspace, Project, Entity, etc.)
//! are defined as traits to enable extensibility and multiple implementations.
//!
//! ## Core Concepts
//!
//! ### Workspace
//!
//! Represents a development workspace containing multiple projects:
//! - Workspace initialization and configuration
//! - Project management within workspace
//! - Workspace-level settings and metadata
//! - Workspace persistence
//!
//! Example:
//! ```ignore
//! use workspace_tools::core::workspace::Workspace;
//!
//! let workspace = Workspace::new("my-workspace")?;
//! let project = workspace.create_project("my-project")?;
//! ```
//!
//! ### Project
//!
//! Represents a project within a workspace:
//! - Project configuration and metadata
//! - Entity management within project
//! - Project-level settings
//! - Project persistence
//!
//! Example:
//! ```ignore
//! use workspace_tools::core::project::Project;
//!
//! let project = workspace.get_project("my-project")?;
//! let entity = project.create_entity("User")?;
//! ```
//!
//! ### Entity
//!
//! Represents domain entities within a project:
//! - Entity definition and properties
//! - Entity relationships
//! - Entity validation
//! - Entity persistence
//!
//! Example:
//! ```ignore
//! use workspace_tools::core::entity::Entity;
//!
//! let entity = project.get_entity("User")?;
//! let properties = entity.get_properties();
//! ```
//!
//! ### Identity Management
//!
//! Manages unique identifiers for workspace components:
//! - ID generation and validation
//! - ID uniqueness guarantees
//! - ID persistence
//! - ID resolution
//!
//! Example:
//! ```ignore
//! use workspace_tools::core::identity::Identity;
//!
//! let id = Identity::generate();
//! let workspace = workspace_store.get_by_id(&id)?;
//! ```
//!
//! ### Namespace Management
//!
//! Manages namespaces for organizing components:
//! - Namespace definition and hierarchy
//! - Namespace resolution
//! - Namespace validation
//! - Namespace persistence
//!
//! Example:
//! ```ignore
//! use workspace_tools::core::namespace::Namespace;
//!
//! let namespace = Namespace::new("com.example.myapp")?;
//! let entity = project.create_entity_in_namespace("User", &namespace)?;
//! ```
//!
//! ### Versioning
//!
//! Manages version information for components:
//! - Version tracking and history
//! - Version comparison and validation
//! - Semantic versioning support
//! - Version persistence
//!
//! Example:
//! ```ignore
//! use workspace_tools::core::versioning::Version;
//!
//! let version = Version::parse("1.2.3")?;
//! let project = workspace.get_project_version("my-project", &version)?;
//! ```
//!
//! ### Initialization
//!
//! Handles initialization of workspace components:
//! - Workspace initialization
//! - Project initialization
//! - Configuration initialization
//! - Default setup
//!
//! Example:
//! ```ignore
//! use workspace_tools::core::initialization::Initializer;
//!
//! let initializer = Initializer::new();
//! initializer.initialize_workspace("my-workspace")?;
//! ```
//!
//! ### Error Handling
//!
//! Defines error types for core operations:
//! - Core error types
//! - Error context and details
//! - Error recovery strategies
//! - Error reporting
//!
//! Example:
//! ```ignore
//! use workspace_tools::core::error::CoreError;
//!
//! match workspace.create_project("duplicate") {
//!     Err(CoreError::ProjectAlreadyExists(name)) => {
//!         eprintln!("Project {} already exists", name);
//!     }
//!     _ => {}
//! }
//! ```
//!
//! ## Architecture
//!
//! The core module follows a trait-based architecture:
//!
//! ```text
//! Core Abstractions
//! ├── Workspace Trait
//! │   ├── Project Management
//! │   ├── Configuration
//! │   └── Persistence
//! ├── Project Trait
//! │   ├── Entity Management
//! │   ├── Configuration
//! │   └── Persistence
//! ├── Entity Trait
//! │   ├── Properties
//! │   ├── Relationships
//! │   └── Persistence
//! ├── Identity System
//! │   ├── ID Generation
//! │   ├── ID Validation
//! │   └── ID Resolution
//! ├── Namespace System
//! │   ├── Namespace Definition
//! │   ├── Namespace Resolution
//! │   └── Namespace Validation
//! ├── Versioning System
//! │   ├── Version Tracking
//! │   ├── Version Comparison
//! │   └── Version Persistence
//! ├── Initialization System
//! │   ├── Component Initialization
//! │   ├── Configuration Setup
//! │   └── Default Values
//! └── Error Handling
//!     ├── Error Types
//!     ├── Error Context
//!     └── Error Recovery
//! ```
//!
//! ## Submodules
//!
//! - `entity` - Entity definitions and traits
//! - `error` - Error types and handling
//! - `identity` - Identity and ID management
//! - `initialization` - Component initialization
//! - `namespace` - Namespace management
//! - `project` - Project definitions and traits
//! - `versioning` - Version management
//! - `workspace` - Workspace definitions and traits
//! - `tests` - Core module tests (test-only)

pub mod entity;
pub mod error;
pub mod identity;
pub mod initialization;
pub mod namespace;
pub mod project;
pub mod versioning;
pub mod workspace;

// Re-export commonly used types from entity module
pub use entity::{Entity, EntityField, FieldType};

// Re-export error types
pub use error::{CoreError, CoreResult};

// Re-export identity types
pub use identity::ProjectIdentity;

// Re-export initialization types
pub use initialization::WorkspaceInitializer;

// Re-export namespace types
pub use namespace::NamespaceMetadata;

// Re-export versioning types
pub use versioning::SemanticVersion;

// Re-export workspace types
pub use workspace::{Project, Workspace, WorkspaceIdentity, WorkspaceType};

/// Prelude module for convenient imports
///
/// # Example
///
/// ```ignore
/// use workspace_tools::core::prelude::*;
/// ```
pub mod prelude {
    pub use super::{
        // Entity types
        Entity, EntityField, FieldType,
        // Error types
        CoreError, CoreResult,
        // Identity types
        ProjectIdentity,
        // Initialization types
        WorkspaceInitializer,
        // Namespace types
        NamespaceMetadata,
        // Versioning types
        SemanticVersion,
        // Workspace types
        Project, Workspace, WorkspaceIdentity, WorkspaceType,
    };
}
