//! Repository implementations for domain repository interfaces.
//!
//! This module contains concrete implementations of domain repository traits,
//! providing data access and persistence for domain entities.
//!
//! # Examples
//!
//! ```ignore
//! use workspace_tools::infrastructure::repositories::WorkspaceRepositoryImpl;
//! use workspace_tools::domain::repositories::WorkspaceRepository;
//!
//! let repo = WorkspaceRepositoryImpl::new();
//! let workspace = Workspace::new("ws-1", "My Workspace")?;
//! repo.save(&workspace)?;
//! let found = repo.find_by_id("ws-1")?;
//! ```

pub mod project_repository_impl;
pub mod template_repository_impl;
pub mod workspace_repository_impl;

#[cfg(test)]
mod property_tests;

pub use project_repository_impl::ProjectRepositoryImpl;
pub use template_repository_impl::TemplateRepositoryImpl;
pub use workspace_repository_impl::WorkspaceRepositoryImpl;

/// Prelude module for convenient imports
pub mod prelude {
    pub use super::project_repository_impl::ProjectRepositoryImpl;
    pub use super::template_repository_impl::TemplateRepositoryImpl;
    pub use super::workspace_repository_impl::WorkspaceRepositoryImpl;
}
