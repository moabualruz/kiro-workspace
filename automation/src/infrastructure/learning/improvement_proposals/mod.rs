//! Improvement Proposals module
//!
//! This module provides the Improvement Proposals feature, which enables workspace
//! administrators to review, approve, and apply improvements to boilerplates, templates,
//! and standards based on extracted patterns.
//!
//! The feature implements a human-in-the-loop workflow with complete audit trails and
//! validation to ensure workspace standards continuously improve without degradation.

pub mod error;
pub mod models;
pub mod validation;
pub mod pattern_analysis;
pub mod proposal_generator;
pub mod approval_workflow;
pub mod approval_workflow_metrics;
pub mod audit_logging;
pub mod improvement_applicator;
pub mod improvement_applicator_metrics;
pub mod status_manager;
pub mod pattern_extraction_integration;
pub mod pattern_consumption;
pub mod proposal_generation_trigger;
pub mod storage_integration;
pub mod resource_loader;
pub mod resource_updater;
pub mod metrics;
pub mod alerting;

pub use error::{ImprovementProposalError, ImprovementProposalResult};
pub use models::{
    ApprovalDecision, ApprovalRecord, AuditEventType, AuditLogEntry, ImprovementProposal,
    ProposalStatus, ResourceType,
};
pub use validation::{ApprovalRecordValidator, AuditLogValidator, ProposalValidator, StatusConsistencyValidator};
pub use pattern_analysis::{PatternAnalyzer, DefaultPatternAnalyzer};
pub use proposal_generator::{ProposalGenerator, DefaultProposalGenerator};
pub use approval_workflow::{ApprovalWorkflow, DefaultApprovalWorkflow, ProposalPresentation};
pub use approval_workflow_metrics::MetricsAwareApprovalWorkflow;
pub use audit_logging::{AuditLogger, DefaultAuditLogger};
pub use improvement_applicator::{
    ImprovementApplicator, DefaultImprovementApplicator, ApplicationResult, ValidationResult,
};
pub use improvement_applicator_metrics::MetricsAwareImprovementApplicator;
pub use status_manager::{StatusManager, DefaultStatusManager, StatusTransition};
pub use pattern_extraction_integration::{
    PatternExtractionIntegration, DefaultPatternExtractionIntegration,
};
pub use pattern_consumption::{
    PatternConsumer, DefaultPatternConsumer, ConsumptionStatistics,
};
pub use proposal_generation_trigger::{
    ProposalGenerationTrigger, DefaultProposalGenerationTrigger, TriggerEvent, TriggerStatistics,
};
pub use storage_integration::{
    StorageIntegration, DefaultStorageIntegration, ResourceMetadata, StorageError, StorageResult,
};
pub use resource_loader::{
    ResourceLoader, DefaultResourceLoader, LoadedResource,
};
pub use resource_updater::{
    ResourceUpdater, DefaultResourceUpdater, UpdateResult,
};
pub use metrics::{ImprovementProposalsMetrics, OperationTimer};
pub use alerting::{Alert, AlertManager, AlertSeverity, AlertType};

/// Re-export commonly used types
pub mod prelude {
    pub use crate::infrastructure::learning::improvement_proposals::{
        Alert, AlertManager, AlertSeverity, AlertType, ApprovalDecision, ApprovalRecord,
        ApprovalRecordValidator, ApprovalWorkflow, ApplicationResult, AuditEventType, AuditLogEntry,
        AuditLogger, AuditLogValidator, ConsumptionStatistics, DefaultApprovalWorkflow, DefaultAuditLogger,
        DefaultImprovementApplicator, DefaultPatternAnalyzer, DefaultPatternConsumer, DefaultProposalGenerator,
        DefaultStatusManager, DefaultPatternExtractionIntegration, DefaultProposalGenerationTrigger,
        DefaultStorageIntegration, DefaultResourceLoader, DefaultResourceUpdater, ImprovementApplicator,
        ImprovementProposal, ImprovementProposalError, ImprovementProposalResult, ImprovementProposalsMetrics,
        LoadedResource, MetricsAwareApprovalWorkflow, MetricsAwareImprovementApplicator, OperationTimer,
        PatternAnalyzer, PatternConsumer, PatternExtractionIntegration, ProposalGenerator,
        ProposalGenerationTrigger, ProposalPresentation, ProposalStatus, ProposalValidator, ResourceLoader,
        ResourceMetadata, ResourceType, ResourceUpdater, StorageError, StorageIntegration, StorageResult,
        StatusConsistencyValidator, StatusManager, StatusTransition, TriggerEvent, TriggerStatistics,
        UpdateResult, ValidationResult,
    };
}

