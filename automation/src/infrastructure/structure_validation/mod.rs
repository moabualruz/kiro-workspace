//! Structure Validation Module
//!
//! Provides comprehensive validation of workspace structure, test file locations,
//! documentation completeness, and import dependencies.
//!
//! # Architecture
//!
//! The structure validation system follows a modular architecture with four independent
//! validators that can be composed together:
//!
//! - **Workspace Structure Validator**: Verifies required directories exist
//! - **Test File Location Validator**: Verifies test files follow naming conventions
//! - **Documentation Validator**: Verifies required documentation files exist
//! - **Import Validator**: Detects circular imports and invalid references
//!
//! # Example
//!
//! ```ignore
//! use workspace_tools::infrastructure::structure_validation::prelude::*;
//!
//! let config = StructureValidationConfig::default();
//! let orchestrator = DefaultStructureValidationOrchestrator::new(config);
//! let results = orchestrator.validate("/path/to/project").await?;
//! ```

pub mod config;
pub mod error;
pub mod orchestrator;
pub mod report;
pub mod report_generator;
pub mod validators;

#[cfg(test)]
mod tests;

// Re-export commonly used types
pub mod prelude {
    pub use crate::infrastructure::structure_validation::config::{
        DocumentationConfig, ImportConfig, Language, StructureValidationConfig, TestConfig,
        WorkspaceConfig,
    };
    pub use crate::infrastructure::structure_validation::error::{
        StructureValidationError, StructureValidationResult,
    };
    pub use crate::infrastructure::structure_validation::orchestrator::{
        DefaultStructureValidationOrchestrator, StructureValidationOrchestrator,
    };
    pub use crate::infrastructure::structure_validation::report::{
        ValidationReport, ValidationResult, ValidationStatus, Violation, ViolationSeverity,
    };
    pub use crate::infrastructure::structure_validation::report_generator::{
        ReportFormat, ReportGenerator,
    };
    pub use crate::infrastructure::structure_validation::validators::Validator;
}

pub use config::StructureValidationConfig;
pub use error::{StructureValidationError, StructureValidationResult};
pub use orchestrator::StructureValidationOrchestrator;
pub use report::{ValidationReport, Violation, ViolationSeverity};
pub use report_generator::{ReportFormat, ReportGenerator};
pub use validators::Validator;
