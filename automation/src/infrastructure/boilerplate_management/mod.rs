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

#[cfg(test)]
pub mod documentation_generator_property_tests;
#[cfg(test)]
pub mod mock_storage;
#[cfg(test)]
pub mod property_tests;
#[cfg(test)]
pub mod standards_applier_property_tests;

// Re-export commonly used types
pub use architectural_pattern_enforcer::{
    ArchitecturalPatternDefinition, ArchitecturalPatternEnforcer,
};
pub use cache::{BoilerplateCache, BoilerplateCacheConfig};
pub use error::{BoilerplateError, BoilerplateResult};
pub use feature_config::FeatureConfigurator;
pub use models::{
    BoilerplateGenerationConfig, BoilerplateMetadata, ComplianceStatus, ConfigurationFile,
    DocumentationFile, EnterpriseFeature, GeneratedProject, ProjectStructure, TechnologyStack,
    ValidationResult,
};
pub use performance::{BoilerplatePerformanceTracker, GenerationTimer};
pub use registry::BoilerplateRegistry;
