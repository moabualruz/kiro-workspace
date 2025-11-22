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

pub use alerting::{Alert, AlertManager, AlertSeverity, AlertType};
pub use approval_workflow::{ApprovalWorkflow, DefaultApprovalWorkflow, ProposalPresentation};
pub use approval_workflow_metrics::MetricsAwareApprovalWorkflow;
pub use audit_logging::{AuditLogger, DefaultAuditLogger};
pub use error::{ImprovementProposalError, ImprovementProposalResult};
pub use improvement_applicator::{
    ApplicationResult, DefaultImprovementApplicator, ImprovementApplicator, ValidationResult,
};
pub use improvement_applicator_metrics::MetricsAwareImprovementApplicator;
pub use metrics::{ImprovementProposalsMetrics, OperationTimer};
pub use models::{
    ApprovalDecision, ApprovalRecord, AuditEventType, AuditLogEntry, ImprovementProposal,
    ProposalStatus, ResourceType,
};
pub use pattern_analysis::{DefaultPatternAnalyzer, PatternAnalyzer};
pub use pattern_consumption::{ConsumptionStatistics, DefaultPatternConsumer, PatternConsumer};
pub use pattern_extraction_integration::{
    DefaultPatternExtractionIntegration, PatternExtractionIntegration,
};
pub use proposal_generation_trigger::{
    DefaultProposalGenerationTrigger, ProposalGenerationTrigger, TriggerEvent, TriggerStatistics,
};
pub use proposal_generator::{DefaultProposalGenerator, ProposalGenerator};
pub use resource_loader::{DefaultResourceLoader, LoadedResource, ResourceLoader};
pub use resource_updater::{DefaultResourceUpdater, ResourceUpdater, UpdateResult};
pub use status_manager::{DefaultStatusManager, StatusManager, StatusTransition};
pub use storage_integration::{
    DefaultStorageIntegration, ResourceMetadata, StorageError, StorageIntegration, StorageResult,
};
pub use validation::{
    ApprovalRecordValidator, AuditLogValidator, ProposalValidator, StatusConsistencyValidator,
};

/// Re-export commonly used types
pub mod prelude {
    pub use crate::infrastructure::learning::improvement_proposals::{
        Alert, AlertManager, AlertSeverity, AlertType, ApplicationResult, ApprovalDecision,
        ApprovalRecord, ApprovalRecordValidator, ApprovalWorkflow, AuditEventType, AuditLogEntry,
        AuditLogValidator, AuditLogger, ConsumptionStatistics, DefaultApprovalWorkflow,
        DefaultAuditLogger, DefaultImprovementApplicator, DefaultPatternAnalyzer,
        DefaultPatternConsumer, DefaultPatternExtractionIntegration,
        DefaultProposalGenerationTrigger, DefaultProposalGenerator, DefaultResourceLoader,
        DefaultResourceUpdater, DefaultStatusManager, DefaultStorageIntegration,
        ImprovementApplicator, ImprovementProposal, ImprovementProposalError,
        ImprovementProposalResult, ImprovementProposalsMetrics, LoadedResource,
        MetricsAwareApprovalWorkflow, MetricsAwareImprovementApplicator, OperationTimer,
        PatternAnalyzer, PatternConsumer, PatternExtractionIntegration, ProposalGenerationTrigger,
        ProposalGenerator, ProposalPresentation, ProposalStatus, ProposalValidator, ResourceLoader,
        ResourceMetadata, ResourceType, ResourceUpdater, StatusConsistencyValidator, StatusManager,
        StatusTransition, StorageError, StorageIntegration, StorageResult, TriggerEvent,
        TriggerStatistics, UpdateResult, ValidationResult,
    };
}
