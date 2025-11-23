//! Learning and evolution system
//!
//! This module provides abstractions for workspace learning, pattern extraction,
//! and continuous improvement. The learning system analyzes projects to extract
//! patterns and propose improvements to templates, boilerplates, and workspace rules.

pub mod approval_manager;
pub mod boilerplate_improver;
pub mod boundary_enforcer;
pub mod bulk_learning_coordinator;
pub mod code_generation_integration;
pub mod data_filter;
pub mod error;
pub mod evolution_result_documenter;
pub mod evolution_state_manager;
pub mod improvement_proposals;
pub mod ip_boundary_enforcer;
pub mod learning_system_api;
pub mod learning_system_config;
pub mod pattern_analyzer;
pub mod pattern_extraction;
pub mod resource_storage_integration;
pub mod rule_learner;
pub mod template_optimizer;

// Re-export boundary types
pub use boundary_enforcer::{LearningBoundaryEnforcer, ProjectType};

// Re-export error types
pub use error::{LearningError, LearningResult};

// Re-export pattern types
pub use pattern_analyzer::{Pattern, PatternType};
pub use pattern_extraction::models::ArchitecturalPatternType;
pub use pattern_extraction::extractors::architectural_extractor::DefaultArchitecturalPatternExtractor;

// Re-export data types
pub use data_filter::{DataFilter, FilteredDataResult};

// Re-export improvement types
pub use improvement_proposals::ImprovementProposal;
pub use boilerplate_improver::BoilerplateImprover;
pub use template_optimizer::TemplateOptimizer;
pub use rule_learner::RuleLearner;

// Re-export state management types
pub use evolution_state_manager::EvolutionStateManager;
pub use evolution_result_documenter::EvolutionResultDocumenter;

// Re-export integration types
pub use code_generation_integration::CodeGenerationIntegration;
pub use resource_storage_integration::ResourceStorageIntegration;
pub use bulk_learning_coordinator::BulkLearningCoordinator;

/// Prelude module for convenient imports
///
/// # Example
///
/// ```ignore
/// use workspace_tools::learning::prelude::*;
/// ```
pub mod prelude {
    pub use super::{
        // Boundary types
        LearningBoundaryEnforcer, ProjectType,
        // Error types
        LearningError, LearningResult,
        // Pattern types
        Pattern, PatternType, ArchitecturalPatternType, DefaultArchitecturalPatternExtractor,
        // Data types
        DataFilter, FilteredDataResult,
        // Improvement types
        ImprovementProposal, BoilerplateImprover, TemplateOptimizer, RuleLearner,
        // State management types
        EvolutionStateManager, EvolutionResultDocumenter,
        // Integration types
        CodeGenerationIntegration, ResourceStorageIntegration, BulkLearningCoordinator,
    };
}
