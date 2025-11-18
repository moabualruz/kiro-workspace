//! Workflow Engine Module
//!
//! Implements the multi-stage development workflow orchestration system.
//! Manages the 7-phase workflow: Request → Analysis → Clarification → Refinement → Generation → Validation → Business Logic
//!
//! Implements Requirements:
//! - Requirement 3: Multi-Stage Development Workflow
//! - Requirement 20: Multi-Step AI-Automation Collaboration
//! - Requirement 56: Workflow Reproducibility and Consistency
//! - Requirement 70: Extensibility and Customization

pub mod error;
pub mod phase;
pub mod state;
pub mod engine;
pub mod persistence;
pub mod collaboration;
pub mod message_protocol;
pub mod approval;
pub mod approval_expiration;
pub mod recovery;
pub mod transaction_log;
pub mod automatic_rollback;
pub mod manual_rollback;
pub mod integrity;
pub mod validation;
pub mod validation_engine;
pub mod correction_propagation;
pub mod issue_tracking;
pub mod source_identification;
pub mod analysis_phase;
pub mod clarification_phase;
pub mod refinement_phase;
pub mod validation_phase;
pub mod disagreement_resolution;
pub mod context;
pub mod context_loader;
pub mod context_validator;
pub mod context_applier;
pub mod health_check;
pub mod connectivity_monitor;
pub mod fallback_manager;
pub mod operation_queue;
pub mod sync_engine;
pub mod mode_indicator;
pub mod domain_discovery;
pub mod domain_discovery_session;
pub mod glossary_extractor;
pub mod entity_proposal_generator;
pub mod event_proposal_generator;
pub mod regeneration;
pub mod conflict_detector;
pub mod conflict_resolver;
pub mod safe_regeneration;
pub mod snapshot_storage;
pub mod snapshot_validation;
pub mod snapshot_rollback;
pub mod hybrid_mode;
pub mod migration_orchestrator;
pub mod migration_dashboard;
pub mod migration_rollback;
pub mod metadata_consistency_monitor;
pub mod template_integrity_monitor;
pub mod rule_conflict_detector;
pub mod alerting_system;
pub mod health_dashboard;

pub use error::{WorkflowError, WorkflowResult};
pub use phase::{WorkflowPhase, PhaseHandler, PhaseOutput, PhaseContext};
pub use state::{WorkflowState, WorkflowStatus, PhaseTransition};
pub use engine::WorkflowEngine;
pub use persistence::{WorkflowPersistence, WorkflowSnapshot, InMemoryPersistence};
pub use collaboration::{CollaborationMessage, MessageType, ApprovalGate};
pub use message_protocol::{
    ProtocolMessage, MessageType as ProtocolMessageType, MessageMetadata, AIPayload,
    AutomationPayload, MessageConstraints, MessageValidator, MessageRouter, MessageValidationError,
    MESSAGE_PROTOCOL_VERSION,
};
pub use approval::{
    ApprovalPipeline, ApprovalRequest, ApprovalDecision, ApprovalStatus, Checkpoint,
    CheckpointType, CheckpointTrigger, ApproverRequirement, ApprovalAuditEntry,
};
pub use approval_expiration::{
    ApprovalExpirationEngine, ApprovalExpirationEvent, ExpirationNotification,
};
pub use recovery::{
    ErrorRecoveryManager, ErrorCategory, RecoveryStrategy, Snapshot, Transaction,
    OperationType as RecoveryOperationType, TransactionStatus, RollbackScope as RecoveryRollbackScope, RollbackReason, RollbackResult as RecoveryRollbackResult,
    IntegrityCheck, Change, ChangeType,
};
pub use transaction_log::{
    TransactionLogManager, TransactionLogEntry, TransactionLogIndex, TransactionLogStatistics,
};
pub use automatic_rollback::{
    RollbackTriggerDetector, AutomaticRollbackExecutor, RollbackTrigger, RollbackExecutionRecord as AutomaticRollbackExecutionRecord,
    RollbackStatistics as AutomaticRollbackStatistics,
};
pub use manual_rollback::{
    ManualRollbackRequest, ManualRollbackExecutor, RollbackPreview as ManualRollbackPreview, FileRestoreInfo as ManualFileRestoreInfo,
    MetadataChangeInfo as ManualMetadataChangeInfo, ConfigurationChangeInfo as ManualConfigurationChangeInfo, ManualRollbackRecord, ManualRollbackStatistics,
};
pub use integrity::{
    WorkspaceIntegrityChecker, IntegrityViolation, ViolationType, SeverityLevel, AtomicOperation,
    OperationStatus as IntegrityOperationStatus, OperationChange, ChangeType as IntegrityChangeType, AuditTrailEntry,
    AuditEventType, AuditResult, IntegrityStatistics,
};
pub use validation::{
    ValidationRuleId, ValidationCategory, Severity, Location, SuggestionCategory,
    CorrectionSuggestion, ValidationError, ValidationWarning, ValidationStatus,
    ValidationMetadata, ValidationResult, ValidationRule as ValidationPhaseRule, ValidationRuleRegistry,
};
pub use validation_engine::{
    Validator, ValidationContext, ValidationEngine, SyntaxValidator, SchemaValidator,
    QualityValidator,
};
pub use correction_propagation::{
    CorrectionSourceType, CorrectionSource, Correction, PropagationTarget, PropagationResult,
    CorrectionPropagationManager, CorrectionStatistics,
};
pub use issue_tracking::{
    IssueCategory, IssueSeverity, ResolutionStatus, PropagationStatus, Issue, IssueStatistics,
    IssueTracker,
};
pub use source_identification::{
    SourceType, SourceIdentification, IdentificationMethod, IdentificationCandidate,
    SourceIdentificationEngine, TemplateInfo, BoilerplateInfo, SourceIdentificationStatistics,
};
pub use analysis_phase::{
    AnalysisPhaseHandler, AnalysisResult, DomainLogic, DomainEntity, EntityAttribute,
    DomainEvent, DomainOperation, OperationParameter, EntityRelationship, Assumption,
    IntentExtractor, DomainLogicExtractor, AssumptionIdentifier, ConfidenceScorer,
};
pub use clarification_phase::{
    ClarificationPhaseHandler, ClarificationQuestion, ClarificationAnswer, ClarificationRound,
    QuestionType, QuestionGenerator, AnswerValidator,
};
pub use refinement_phase::{
    RefinementPhaseHandler, RefinementResult, ValidationResults, DomainConflict, ConflictType as RefinementConflictType,
    TransparencyInfo, Inference,
};
pub use validation_phase::{
    ValidationPhaseHandler, ValidationPhaseResult, ValidationIssue as ValidationPhaseIssue, ValidationMetrics,
};
pub use disagreement_resolution::{
    Disagreement, DisagreementType, Authority, DisagreementDetector, DisagreementResolver,
    DisagreementApprovalRequest, DisagreementApprovalDecision, DisagreementLogger,
};
pub use context::{
    ContextType, ContextMetadata, ContextItem, ContextValidationResult, WorkflowContext as ContextWorkflowContext,
    ContextLoader, ContextValidator, ContextApplier, ContextRegistry,
};
pub use context_loader::FileSystemContextLoader;
pub use context_validator::DefaultContextValidator;
pub use context_applier::DefaultContextApplier;
pub use health_check::{
    HealthCheckEngine, HealthCheckResult, HealthReport, HealthStatus, HealthSeverity,
    HealthSummary, MetadataCompletenessValidator, FileStructureValidator, ConsistencyValidator,
};
pub use connectivity_monitor::{
    ConnectivityMonitor, ConnectivityStatus, OperationalMode, ServiceStatus, ServiceChecker,
    NetworkChecker, MetadataServiceChecker, LLMServiceChecker, TemplateServiceChecker,
};
pub use fallback_manager::{
    FallbackManager, GenerationFallbackLevel, ServiceFallbackStatus, CachedTemplateManager,
    TemplateMetadata, LocalValidationEngine, ValidationRule as FallbackValidationRule, ValidationIssue as FallbackValidationIssue,
};
pub use operation_queue::{
    OperationQueue, QueuedOperation, OperationType as QueueOperationType, OperationStatus as QueueOperationStatus, QueueStatistics,
};
pub use sync_engine::{
    SynchronizationEngine, SyncConflict, SyncResult, SyncStatistics, ConflictType as SyncConflictType,
    ResolutionStrategy,
};
pub use mode_indicator::{
    ModeIndicator, ServiceIndicator, DashboardDisplay, QueuedOperationsDisplay,
    SyncStatusDisplay,
};
pub use domain_discovery::{
    DomainDiscoveryError, DomainDiscoveryResult, GlossaryTerm, 
    EntityAttribute as DiscoveryEntityAttribute, RelationshipType,
    EntityRelationship as DiscoveryEntityRelationship, ProposedEntity, EventPayloadField, ProposedEvent, 
    DomainDiscoverySession, SessionStatus, SessionSummary, DiscoveryQuestion, 
    QuestionType as DiscoveryQuestionType,
};
pub use domain_discovery_session::{
    DomainDiscoverySessionHandler, DiscoveryPhase, SessionEvent, SessionEventType,
};
pub use glossary_extractor::{
    GlossaryExtractor, ExtractionStatistics, ValidationIssue as GlossaryValidationIssue, 
    ValidationIssueType as GlossaryValidationIssueType,
};
pub use entity_proposal_generator::{
    EntityProposalGenerator, EntityRelationshipProposal, GenerationStatistics as EntityGenerationStatistics,
    RelationshipValidationIssue, RelationshipIssueType, EntityGenerationSummary,
};
pub use event_proposal_generator::{
    EventProposalGenerator, EventDependency, DependencyType, EventGenerationStatistics as EventGenStats,
    EventValidationIssue, EventIssueType, EventGenerationSummary as EventSummary,
};
pub use regeneration::{
    RegenerationMode, RegenerationRequest, ConflictResolutionStrategy, RegenerationConflict,
    RegenerationResult,
};
pub use conflict_detector::ConflictDetector;
pub use conflict_resolver::{ConflictResolver, ConflictResolution, ResolutionDecision};
pub use safe_regeneration::SafeRegenerationEngine;
pub use snapshot_storage::{
    SnapshotStorageManager, SnapshotMetadata, SnapshotIndex, RetentionPolicy,
    SnapshotStorageStatistics, ProjectSnapshotStats,
};
pub use snapshot_validation::{
    SnapshotValidator, SnapshotValidationResult, SnapshotComparison,
};
pub use snapshot_rollback::{
    SnapshotRollbackExecutor, RollbackOperation, RollbackScope as SnapshotRollbackScope, RollbackStatus as SnapshotRollbackStatus, RollbackPreview as SnapshotRollbackPreview,
    FileRestoreInfo as SnapshotFileRestoreInfo, RestoreAction, MetadataChangeInfo as SnapshotMetadataChangeInfo, ConfigurationChangeInfo as SnapshotConfigurationChangeInfo, ImpactAssessment,
    RiskLevel as SnapshotRiskLevel, RollbackResult as SnapshotRollbackResult,
};
pub use hybrid_mode::{
    MigrationLevel, ProjectType, FeatureOptIn, HybridModeManager, AdoptionStats,
};
pub use migration_orchestrator::{
    MigrationStep, MigrationAction, MigrationStatus, MigrationRecord, MigrationOrchestrator,
    MigrationStatistics,
};
pub use migration_dashboard::{
    MigrationDashboard, ProjectMigrationStatus, MigrationRecommendation, RiskLevel as MigrationRiskLevel,
    MigrationDashboardBuilder, MigrationDashboardManager,
};
pub use migration_rollback::{
    RollbackSnapshot, RollbackExecutionRecord as MigrationRollbackExecutionRecord, RollbackStatus as MigrationRollbackStatus, ProjectRollbackSystem,
    RollbackStatistics as MigrationRollbackStatistics,
};
pub use metadata_consistency_monitor::{
    MetadataConsistencyMonitor, ConsistencyCheckResult, ConsistencyIssue, ConsistencyIssueType,
    IssueSeverity as ConsistencyIssueSeverity, OrphanedReferenceDetector, CircularDependencyDetector,
    SchemaViolationDetector, ReferenceIntegrityValidator,
};
pub use template_integrity_monitor::{
    TemplateIntegrityMonitor, IntegrityCheckResult, IntegrityIssue, IntegrityIssueType,
    IntegritySeverity, TemplateSyntaxValidator, TemplateCompletenessChecker,
    TemplateCorruptionDetector, TemplateDependencyValidator,
};
pub use rule_conflict_detector::{
    RuleConflictDetector, ConflictDetectionResult, RuleConflict, ConflictType as RuleConflictType,
    ConflictSeverity, GovernanceRuleConflictDetector, ValidationRuleConflictDetector,
    NamingConventionConflictDetector, PolicyConflictDetector,
};
pub use alerting_system::{
    AlertManager, Alert, AlertSeverity, AlertChannel, AlertStatus, ChannelConfig,
    ThrottlingConfig, MutingConfig, AlertDeliveryRecord, DeliveryStatus,
};
pub use health_dashboard::{
    HealthDashboard, HealthScore, HealthStatus as DashboardHealthStatus, ComponentHealth, HealthTrend,
    TrendDirection, ActiveAlertSummary, DashboardFormatter,
};

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Unique identifier for a workflow instance
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct WorkflowId(String);

impl WorkflowId {
    /// Create a new workflow ID
    pub fn new(id: String) -> Self {
        WorkflowId(id)
    }

    /// Generate a new unique workflow ID
    pub fn generate() -> Self {
        WorkflowId(uuid::Uuid::new_v4().to_string())
    }
}

impl std::fmt::Display for WorkflowId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// Workflow context containing all information needed for workflow execution
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkflowContext {
    /// Unique workflow identifier
    pub workflow_id: WorkflowId,

    /// Project name
    pub project_name: String,

    /// Developer input or request
    pub developer_input: String,

    /// Business documents and context
    pub business_documents: HashMap<String, String>,

    /// Current workflow phase
    pub current_phase: WorkflowPhase,

    /// Phase history
    pub phase_history: Vec<PhaseTransition>,

    /// Workflow metadata
    pub metadata: HashMap<String, serde_json::Value>,

    /// Timestamp when workflow was created
    pub created_at: DateTime<Utc>,

    /// Timestamp when workflow was last updated
    pub updated_at: DateTime<Utc>,

    /// Developer who initiated the workflow
    pub initiated_by: String,
}

impl WorkflowContext {
    /// Create a new workflow context
    pub fn new(
        project_name: String,
        developer_input: String,
        initiated_by: String,
    ) -> Self {
        let now = Utc::now();
        WorkflowContext {
            workflow_id: WorkflowId::generate(),
            project_name,
            developer_input,
            business_documents: HashMap::new(),
            current_phase: WorkflowPhase::Request,
            phase_history: Vec::new(),
            metadata: HashMap::new(),
            created_at: now,
            updated_at: now,
            initiated_by,
        }
    }

    /// Add a business document to the context
    pub fn add_document(&mut self, name: String, content: String) {
        self.business_documents.insert(name, content);
    }

    /// Set metadata value
    pub fn set_metadata(&mut self, key: String, value: serde_json::Value) {
        self.metadata.insert(key, value);
    }

    /// Get metadata value
    pub fn get_metadata(&self, key: &str) -> Option<&serde_json::Value> {
        self.metadata.get(key)
    }

    /// Update timestamp
    pub fn update_timestamp(&mut self) {
        self.updated_at = Utc::now();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_workflow_id_generation() {
        let id1 = WorkflowId::generate();
        let id2 = WorkflowId::generate();
        assert_ne!(id1, id2);
    }

    #[test]
    fn test_workflow_context_creation() {
        let ctx = WorkflowContext::new(
            "test-project".to_string(),
            "Add User entity".to_string(),
            "developer@example.com".to_string(),
        );

        assert_eq!(ctx.project_name, "test-project");
        assert_eq!(ctx.developer_input, "Add User entity");
        assert_eq!(ctx.current_phase, WorkflowPhase::Request);
        assert_eq!(ctx.phase_history.len(), 0);
    }

    #[test]
    fn test_workflow_context_documents() {
        let mut ctx = WorkflowContext::new(
            "test-project".to_string(),
            "Add User entity".to_string(),
            "developer@example.com".to_string(),
        );

        ctx.add_document("requirements.md".to_string(), "User requirements".to_string());
        assert_eq!(ctx.business_documents.len(), 1);
        assert_eq!(
            ctx.business_documents.get("requirements.md"),
            Some(&"User requirements".to_string())
        );
    }

    #[test]
    fn test_workflow_context_metadata() {
        let mut ctx = WorkflowContext::new(
            "test-project".to_string(),
            "Add User entity".to_string(),
            "developer@example.com".to_string(),
        );

        ctx.set_metadata("key1".to_string(), serde_json::json!("value1"));
        assert_eq!(ctx.get_metadata("key1"), Some(&serde_json::json!("value1")));
    }
}
