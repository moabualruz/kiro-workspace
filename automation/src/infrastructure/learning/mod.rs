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

pub use boundary_enforcer::{LearningBoundaryEnforcer, ProjectType};
pub use error::{LearningError, LearningResult};
pub use pattern_analyzer::{Pattern, PatternType};
// Note: WorkspaceType is re-exported from crate::core to ensure type consistency
pub use data_filter::{DataFilter, FilteredDataResult};

// Note: ApprovalRequest and ApprovalStatus are defined in workflow module, not here
// The learning module uses LearningApprovalRequest and LearningApprovalStatus to avoid conflicts

/// Re-export commonly used types
pub mod prelude {}
