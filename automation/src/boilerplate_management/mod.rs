//! Boilerplate Management Module
//!
//! This module provides functionality for managing enterprise boilerplates,
//! including registry management, feature configuration, and project generation.

pub mod models;
pub mod service;
pub mod registry;
pub mod feature_config;
pub mod error;
pub mod test_fixtures;
pub mod standards_applier;
pub mod documentation_generator;
pub mod document_integration;
pub mod cache;
pub mod performance;
pub mod optimized_service;
pub mod architectural_pattern_enforcer;

#[cfg(test)]
pub mod mock_storage;

#[cfg(test)]
pub mod property_tests;

#[cfg(test)]
pub mod standards_applier_property_tests;

#[cfg(test)]
pub mod documentation_generator_property_tests;

pub use models::*;
pub use service::BoilerplateManagementService;
pub use registry::BoilerplateRegistry;
pub use feature_config::FeatureConfigurator;
pub use standards_applier::StandardsApplier;
pub use documentation_generator::DocumentationGenerator;
pub use document_integration::{DocumentIntegrationService, DocumentIntegrationConfig, DocumentIntegrationResult};
pub use error::{BoilerplateError, BoilerplateResult};
pub use cache::{BoilerplateCache, BoilerplateCacheConfig};
pub use performance::{GenerationMetrics, BoilerplatePerformanceTracker, GenerationTimer};
pub use optimized_service::OptimizedBoilerplateManagementService;
pub use architectural_pattern_enforcer::{
    ArchitecturalPatternEnforcer, ArchitecturalPatternDefinition, LayerDefinition,
    DependencyConstraint, DependencyViolation, create_layered_pattern, create_hexagonal_pattern,
};
