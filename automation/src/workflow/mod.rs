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

pub mod alerting_system;
pub mod analysis_phase;
pub mod approval;
pub mod approval_expiration;
pub mod automatic_rollback;
pub mod clarification_phase;
pub mod collaboration;
pub mod conflict_detector;
pub mod conflict_resolver;
pub mod connectivity_monitor;
pub mod context;
pub mod context_applier;
pub mod context_loader;
pub mod context_validator;
pub mod correction_propagation;
pub mod disagreement_resolution;
pub mod domain_discovery;
pub mod domain_discovery_session;
pub mod engine;
pub mod entity_proposal_generator;
pub mod error;
pub mod event_proposal_generator;
pub mod fallback_manager;
pub mod glossary_extractor;
pub mod health_check;
pub mod health_dashboard;
pub mod hybrid_mode;
pub mod integrity;
pub mod issue_tracking;
pub mod manual_rollback;
pub mod message_protocol;
pub mod metadata_consistency_monitor;
pub mod migration_dashboard;
pub mod migration_orchestrator;
pub mod migration_rollback;
pub mod mode_indicator;
pub mod operation_queue;
pub mod persistence;
pub mod phase;
pub mod recovery;
pub mod refinement_phase;
pub mod regeneration;
pub mod rule_conflict_detector;
pub mod safe_regeneration;
pub mod snapshot_rollback;
pub mod snapshot_storage;
pub mod snapshot_validation;
pub mod source_identification;
pub mod state;
pub mod sync_engine;
pub mod template_integrity_monitor;
pub mod transaction_log;
pub mod validation;
pub mod validation_engine;
pub mod validation_phase;

pub use alerting_system::{
    Alert, AlertChannel, AlertDeliveryRecord, AlertManager, AlertSeverity, AlertStatus,
    ChannelConfig, DeliveryStatus, MutingConfig, ThrottlingConfig,
};
pub use analysis_phase::{
    AnalysisPhaseHandler, AnalysisResult, Assumption, AssumptionIdentifier, ConfidenceScorer,
    DomainEntity, DomainEvent, DomainLogic, DomainLogicExtractor, DomainOperation, EntityAttribute,
    EntityRelationship, IntentExtractor, OperationParameter,
};
pub use approval::{
    ApprovalAuditEntry, ApprovalDecision, ApprovalPipeline, ApprovalRequest, ApprovalStatus,
    ApproverRequirement, Checkpoint, CheckpointTrigger, CheckpointType,
};
pub use approval_expiration::{
    ApprovalExpirationEngine, ApprovalExpirationEvent, ExpirationNotification,
};
pub use automatic_rollback::{
    AutomaticRollbackExecutor, RollbackExecutionRecord as AutomaticRollbackExecutionRecord,
    RollbackStatistics as AutomaticRollbackStatistics, RollbackTrigger, RollbackTriggerDetector,
};
pub use clarification_phase::{
    AnswerValidator, ClarificationAnswer, ClarificationPhaseHandler, ClarificationQuestion,
    ClarificationRound, QuestionGenerator, QuestionType,
};
pub use collaboration::{ApprovalGate, CollaborationMessage, MessageType};
pub use conflict_detector::ConflictDetector;
pub use conflict_resolver::{ConflictResolution, ConflictResolver, ResolutionDecision};
pub use connectivity_monitor::{
    ConnectivityMonitor, ConnectivityStatus, LLMServiceChecker, MetadataServiceChecker,
    NetworkChecker, OperationalMode, ServiceChecker, ServiceStatus, TemplateServiceChecker,
};
pub use context::{
    ContextApplier, ContextItem, ContextLoader, ContextMetadata, ContextRegistry, ContextType,
    ContextValidationResult, ContextValidator, WorkflowContext as ContextWorkflowContext,
};
pub use context_applier::DefaultContextApplier;
pub use context_loader::FileSystemContextLoader;
pub use context_validator::DefaultContextValidator;
pub use correction_propagation::{
    Correction, CorrectionPropagationManager, CorrectionSource, CorrectionSourceType,
    CorrectionStatistics, PropagationResult, PropagationTarget,
};
pub use disagreement_resolution::{
    Authority, Disagreement, DisagreementApprovalDecision, DisagreementApprovalRequest,
    DisagreementDetector, DisagreementLogger, DisagreementResolver, DisagreementType,
};
pub use domain_discovery::{
    DiscoveryQuestion, DomainDiscoveryError, DomainDiscoveryResult, DomainDiscoverySession,
    EntityAttribute as DiscoveryEntityAttribute, EntityRelationship as DiscoveryEntityRelationship,
    EventPayloadField, GlossaryTerm, ProposedEntity, ProposedEvent,
    QuestionType as DiscoveryQuestionType, RelationshipType, SessionStatus, SessionSummary,
};
pub use domain_discovery_session::{
    DiscoveryPhase, DomainDiscoverySessionHandler, SessionEvent, SessionEventType,
};
pub use engine::WorkflowEngine;
pub use entity_proposal_generator::{
    EntityGenerationSummary, EntityProposalGenerator, EntityRelationshipProposal,
    GenerationStatistics as EntityGenerationStatistics, RelationshipIssueType,
    RelationshipValidationIssue,
};
pub use error::{WorkflowError, WorkflowResult};
pub use event_proposal_generator::{
    DependencyType, EventDependency, EventGenerationStatistics as EventGenStats,
    EventGenerationSummary as EventSummary, EventIssueType, EventProposalGenerator,
    EventValidationIssue,
};
pub use fallback_manager::{
    CachedTemplateManager, FallbackManager, GenerationFallbackLevel, LocalValidationEngine,
    ServiceFallbackStatus, TemplateMetadata, ValidationIssue as FallbackValidationIssue,
    ValidationRule as FallbackValidationRule,
};
pub use glossary_extractor::{
    ExtractionStatistics, GlossaryExtractor, ValidationIssue as GlossaryValidationIssue,
    ValidationIssueType as GlossaryValidationIssueType,
};
pub use health_check::{
    ConsistencyValidator, FileStructureValidator, HealthCheckEngine, HealthCheckResult,
    HealthReport, HealthSeverity, HealthStatus, HealthSummary, MetadataCompletenessValidator,
};
pub use health_dashboard::{
    ActiveAlertSummary, ComponentHealth, DashboardFormatter, HealthDashboard, HealthScore,
    HealthStatus as DashboardHealthStatus, HealthTrend, TrendDirection,
};
pub use hybrid_mode::{
    AdoptionStats, FeatureOptIn, HybridModeManager, MigrationLevel, ProjectType,
};
pub use integrity::{
    AtomicOperation, AuditEventType, AuditResult, AuditTrailEntry,
    ChangeType as IntegrityChangeType, IntegrityStatistics, IntegrityViolation, OperationChange,
    OperationStatus as IntegrityOperationStatus, SeverityLevel, ViolationType,
    WorkspaceIntegrityChecker,
};
pub use issue_tracking::{
    Issue, IssueCategory, IssueSeverity, IssueStatistics, IssueTracker, PropagationStatus,
    ResolutionStatus,
};
pub use manual_rollback::{
    ConfigurationChangeInfo as ManualConfigurationChangeInfo,
    FileRestoreInfo as ManualFileRestoreInfo, ManualRollbackExecutor, ManualRollbackRecord,
    ManualRollbackRequest, ManualRollbackStatistics,
    MetadataChangeInfo as ManualMetadataChangeInfo, RollbackPreview as ManualRollbackPreview,
};
pub use message_protocol::{
    AIPayload, AutomationPayload, MessageConstraints, MessageMetadata, MessageRouter,
    MessageType as ProtocolMessageType, MessageValidationError, MessageValidator, ProtocolMessage,
    MESSAGE_PROTOCOL_VERSION,
};
pub use metadata_consistency_monitor::{
    CircularDependencyDetector, ConsistencyCheckResult, ConsistencyIssue, ConsistencyIssueType,
    IssueSeverity as ConsistencyIssueSeverity, MetadataConsistencyMonitor,
    OrphanedReferenceDetector, ReferenceIntegrityValidator, SchemaViolationDetector,
};
pub use migration_dashboard::{
    MigrationDashboard, MigrationDashboardBuilder, MigrationDashboardManager,
    MigrationRecommendation, ProjectMigrationStatus, RiskLevel as MigrationRiskLevel,
};
pub use migration_orchestrator::{
    MigrationAction, MigrationOrchestrator, MigrationRecord, MigrationStatistics, MigrationStatus,
    MigrationStep,
};
pub use migration_rollback::{
    ProjectRollbackSystem, RollbackExecutionRecord as MigrationRollbackExecutionRecord,
    RollbackSnapshot, RollbackStatistics as MigrationRollbackStatistics,
    RollbackStatus as MigrationRollbackStatus,
};
pub use mode_indicator::{
    DashboardDisplay, ModeIndicator, QueuedOperationsDisplay, ServiceIndicator, SyncStatusDisplay,
};
pub use operation_queue::{
    OperationQueue, OperationStatus as QueueOperationStatus, OperationType as QueueOperationType,
    QueueStatistics, QueuedOperation,
};
pub use persistence::{InMemoryPersistence, WorkflowPersistence, WorkflowSnapshot};
pub use phase::{PhaseContext, PhaseHandler, PhaseOutput, WorkflowPhase};
pub use recovery::{
    Change, ChangeType, ErrorCategory, ErrorRecoveryManager, IntegrityCheck,
    OperationType as RecoveryOperationType, RecoveryStrategy, RollbackReason,
    RollbackResult as RecoveryRollbackResult, RollbackScope as RecoveryRollbackScope, Snapshot,
    Transaction, TransactionStatus,
};
pub use refinement_phase::{
    ConflictType as RefinementConflictType, DomainConflict, Inference, RefinementPhaseHandler,
    RefinementResult, TransparencyInfo, ValidationResults,
};
pub use regeneration::{
    ConflictResolutionStrategy, RegenerationConflict, RegenerationMode, RegenerationRequest,
    RegenerationResult,
};
pub use rule_conflict_detector::{
    ConflictDetectionResult, ConflictSeverity, ConflictType as RuleConflictType,
    GovernanceRuleConflictDetector, NamingConventionConflictDetector, PolicyConflictDetector,
    RuleConflict, RuleConflictDetector, ValidationRuleConflictDetector,
};
pub use safe_regeneration::SafeRegenerationEngine;
pub use snapshot_rollback::{
    ConfigurationChangeInfo as SnapshotConfigurationChangeInfo,
    FileRestoreInfo as SnapshotFileRestoreInfo, ImpactAssessment,
    MetadataChangeInfo as SnapshotMetadataChangeInfo, RestoreAction,
    RiskLevel as SnapshotRiskLevel, RollbackOperation, RollbackPreview as SnapshotRollbackPreview,
    RollbackResult as SnapshotRollbackResult, RollbackScope as SnapshotRollbackScope,
    RollbackStatus as SnapshotRollbackStatus, SnapshotRollbackExecutor,
};
pub use snapshot_storage::{
    ProjectSnapshotStats, RetentionPolicy, SnapshotIndex, SnapshotMetadata, SnapshotStorageManager,
    SnapshotStorageStatistics,
};
pub use snapshot_validation::{SnapshotComparison, SnapshotValidationResult, SnapshotValidator};
pub use source_identification::{
    BoilerplateInfo, IdentificationCandidate, IdentificationMethod, SourceIdentification,
    SourceIdentificationEngine, SourceIdentificationStatistics, SourceType, TemplateInfo,
};
pub use state::{PhaseTransition, WorkflowState, WorkflowStatus};
pub use sync_engine::{
    ConflictType as SyncConflictType, ResolutionStrategy, SyncConflict, SyncResult, SyncStatistics,
    SynchronizationEngine,
};
pub use template_integrity_monitor::{
    IntegrityCheckResult, IntegrityIssue, IntegrityIssueType, IntegritySeverity,
    TemplateCompletenessChecker, TemplateCorruptionDetector, TemplateDependencyValidator,
    TemplateIntegrityMonitor, TemplateSyntaxValidator,
};
pub use transaction_log::{
    TransactionLogEntry, TransactionLogIndex, TransactionLogManager, TransactionLogStatistics,
};
pub use validation::{
    CorrectionSuggestion, Location, Severity, SuggestionCategory, ValidationCategory,
    ValidationError, ValidationMetadata, ValidationResult, ValidationRule as ValidationPhaseRule,
    ValidationRuleId, ValidationRuleRegistry, ValidationStatus, ValidationWarning,
};
pub use validation_engine::{
    QualityValidator, SchemaValidator, SyntaxValidator, ValidationContext, ValidationEngine,
    Validator,
};
pub use validation_phase::{
    ValidationIssue as ValidationPhaseIssue, ValidationMetrics, ValidationPhaseHandler,
    ValidationPhaseResult,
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
    pub fn new(project_name: String, developer_input: String, initiated_by: String) -> Self {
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

        ctx.add_document(
            "requirements.md".to_string(),
            "User requirements".to_string(),
        );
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
