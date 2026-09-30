//! Domain repository interfaces - Trait definitions for data access.
//!
//! This module contains repository trait definitions that define contracts for
//! data access. Concrete implementations are provided by the infrastructure layer.
//!
//! # Principles
//!
//! - Repository traits define CRUD operations
//! - Repository traits are implemented by infrastructure layer
//! - Repository traits use domain types, not database types
//! - Repository traits define error types for failures
//!
//! # Examples
//!
//! ```
//! use workspace_tools::domain::repositories::WorkspaceRepository;
//! use workspace_tools::domain::Workspace;
//!
//! // Trait is implemented by infrastructure layer
//! // let repo: Arc<dyn WorkspaceRepository> = ...;
//! // let workspace = repo.find_by_id(&id)?;
//! ```

pub mod error;
pub mod project_repository;
pub mod template_repository;
pub mod workspace_repository;

pub use error::RepositoryError;
pub use project_repository::ProjectRepository;
pub use template_repository::TemplateRepository;
pub use workspace_repository::WorkspaceRepository;
