//! Improvement Proposals module
//!
//! This module provides the Improvement Proposals feature, which enables workspace
//! administrators to review, approve, and apply improvements to boilerplates, templates,
//! and standards based on extracted patterns.
//!
//! The feature implements a human-in-the-loop workflow with complete audit trails and
//! validation to ensure workspace standards continuously improve without degradation.

pub mod alerting;
pub mod approval_workflow;
pub mod approval_workflow_metrics;
pub mod audit_logging;
pub mod error;
pub mod improvement_applicator;
pub mod improvement_applicator_metrics;
pub mod metrics;
pub mod models;
pub mod pattern_analysis;
pub mod pattern_consumption;
pub mod pattern_extraction_integration;
pub mod proposal_generation_trigger;
pub mod proposal_generator;
pub mod resource_loader;
pub mod resource_updater;
pub mod status_manager;
pub mod storage_integration;
pub mod validation;

pub use approval_workflow::{ApprovalWorkflow, ProposalPresentation};
pub use audit_logging::AuditLogger;
pub use error::{ImprovementProposalError, ImprovementProposalResult};
pub use improvement_applicator::{ApplicationResult, ImprovementApplicator, ValidationResult};
pub use metrics::ImprovementProposalsMetrics;
pub use models::{
    ApprovalDecision, ApprovalRecord, AuditEventType, AuditLogEntry, ImprovementProposal,
    ProposalStatus, ResourceType,
};
pub use pattern_analysis::PatternAnalyzer;
pub use proposal_generator::ProposalGenerator;
pub use storage_integration::StorageIntegration;
pub use validation::ProposalValidator;

/// Re-export commonly used types
pub mod prelude {}
