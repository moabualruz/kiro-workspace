//! Boilerplate Management Module
//!
//! This module provides functionality for managing enterprise boilerplates,
//! including registry management, feature configuration, and project generation.

pub mod architectural_pattern_enforcer;
pub mod cache;
pub mod document_integration;
pub mod documentation_generator;
pub mod error;
pub mod feature_config;
pub mod models;
pub mod optimized_service;
pub mod performance;
pub mod registry;
pub mod service;
pub mod standards_applier;
pub mod test_fixtures;

// Re-export architectural pattern types
pub use architectural_pattern_enforcer::{
    ArchitecturalPatternDefinition, ArchitecturalPatternEnforcer,
};

// Re-export cache types
pub use cache::{BoilerplateCache, BoilerplateCacheConfig};

// Re-export error types
pub use error::{BoilerplateError, BoilerplateResult};

// Re-export feature configuration types
pub use feature_config::FeatureConfigurator;

// Re-export model types
pub use models::{
    BoilerplateGenerationConfig, BoilerplateMetadata, ComplianceStatus, ConfigurationFile,
    DocumentationFile, EnterpriseFeature, GeneratedProject, ProjectStructure,
    TechnologyStack, ValidationResult,
};

// Re-export performance types
pub use performance::{BoilerplatePerformanceTracker, GenerationTimer};

// Re-export registry types
pub use registry::BoilerplateRegistry;

// Re-export service types (if they exist)
// pub use service::BoilerplateService;
// pub use optimized_service::OptimizedBoilerplateService;

// Re-export documentation types

// Re-export standards applier types

// Re-export document integration types
// pub use document_integration::DocumentIntegration; // Not available

/// Prelude module for convenient imports
///
/// # Example
///
/// ```ignore
/// use workspace_tools::boilerplate_management::prelude::*;
/// ```
pub mod prelude {
    // Empty prelude - types are accessed directly from submodules
}
