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

// Re-export data types
pub use data_filter::{DataFilter, FilteredDataResult};

// Re-export improvement types

// Re-export state management types

// Re-export integration types

/// Prelude module for convenient imports
///
/// # Example
///
/// ```ignore
/// use workspace_tools::learning::prelude::*;
/// ```
pub mod prelude {
    // Empty prelude - types are accessed directly from submodules
}
