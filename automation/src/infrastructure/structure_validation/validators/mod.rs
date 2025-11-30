//! Validators for structure validation

use async_trait::async_trait;
use std::path::Path;

use crate::infrastructure::structure_validation::error::StructureValidationResult;
use crate::infrastructure::structure_validation::report::ValidationResult;

/// Trait for structure validators
#[async_trait]
pub trait Validator: Send + Sync {
    /// Validate a project at the given path
    async fn validate(&self, project_path: &Path) -> StructureValidationResult<ValidationResult>;
}

/// Test file location validator module
pub mod test_files;

/// Workspace structure validator module
pub mod workspace;

/// Documentation validator module
pub mod documentation;

/// Import validator module
pub mod imports;

pub mod prelude {
    pub use super::documentation::DocumentationValidator;
    pub use super::imports::ImportValidator;
    pub use super::test_files::TestFileValidator;
    pub use super::workspace::WorkspaceValidator;
    pub use super::Validator;
}
